//! Non-blocking delivery from the calling thread to a background writer.
//!
//! `docs/02_ARCHITECTURE.md` §23 requires that writing a log record "never
//! executes on the UI Thread" and that, under a bounded queue, "overflow is
//! a drop with a counter of lost records, not blocking the calling code."
//! `std::sync::mpsc::SyncSender::try_send` gives exactly that: a bounded
//! channel whose non-blocking send either succeeds or reports `Full`
//! immediately, with no `.await` and no dependency on any async runtime
//! being present (logging must work before Tokio starts and during panic
//! unwinding, so it is deliberately built on `std::thread`/`std::sync::mpsc`,
//! not Tokio).

use crate::rotation::SizeRotatingFile;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, RecvTimeoutError, SyncSender, TrySendError};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// How often the writer thread wakes up (when otherwise idle) to check
/// whether shutdown has been requested. Shutdown latency is bounded by this
/// value, not unbounded — see [`LoggingHandle`]'s doc comment for why this
/// is a poll rather than relying on the channel disconnecting on its own.
const SHUTDOWN_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// A cheap-to-clone handle that hands a formatted record off to the
/// background writer thread without blocking. Implements [`std::io::Write`]
/// (so `tracing_subscriber`'s formatter can write directly into it) and
/// [`tracing_subscriber::fmt::MakeWriter`].
#[derive(Clone)]
pub(crate) struct AsyncWriterHandle {
    sender: SyncSender<Vec<u8>>,
    dropped: Arc<AtomicU64>,
}

impl io::Write for AsyncWriterHandle {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self.sender.try_send(buf.to_vec()) {
            Ok(()) => Ok(buf.len()),
            // Bounded queue is full: drop this record and count it, rather
            // than block the caller (§23). `Write::write` returning `Ok`
            // here is intentional — from the caller's perspective the
            // record was "accepted for logging," matching how every other
            // lossy-by-design logging transport (including
            // `tracing-appender`'s own non-blocking writer) behaves.
            Err(TrySendError::Full(_)) => {
                self.dropped.fetch_add(1, Ordering::Relaxed);
                Ok(buf.len())
            }
            // The writer thread has already shut down (process exit in
            // progress). Nothing to deliver to; still not the caller's
            // problem to handle as an error.
            Err(TrySendError::Disconnected(_)) => Ok(buf.len()),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        // Real flushing happens on the writer thread, against the actual
        // file; there is nothing to flush on this side of the channel.
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for AsyncWriterHandle {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// Owns the background writer thread and signals it to stop on `Drop`.
///
/// Shutdown is an explicit `AtomicBool` flag polled by the writer thread,
/// **not** "the channel disconnects once every sender is dropped": every
/// clone of [`AsyncWriterHandle`] (one per `tracing_subscriber` formatter
/// call, via [`tracing_subscriber::fmt::MakeWriter::make_writer`]) holds its
/// own `SyncSender` clone, and those clones may outlive this handle by an
/// amount this crate cannot predict (e.g. `tracing`'s dispatcher may retain
/// the subscriber briefly after a scoped `with_default` block returns).
/// Relying on ref-counted disconnection would make `Drop` block forever
/// whenever such a clone survives — an explicit flag makes shutdown
/// unconditional instead.
pub struct LoggingHandle {
    dropped: Arc<AtomicU64>,
    shutdown: Arc<AtomicBool>,
    writer_thread: Option<JoinHandle<()>>,
}

impl LoggingHandle {
    /// How many records have been dropped so far because the bounded
    /// channel was full when they were submitted.
    #[must_use]
    pub fn dropped_record_count(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}

impl Drop for LoggingHandle {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Release);
        if let Some(thread) = self.writer_thread.take() {
            // Bounded by SHUTDOWN_POLL_INTERVAL, not unbounded: the writer
            // thread notices the flag on its next poll tick, drains
            // whatever was already queued, and exits.
            let _ = thread.join();
        }
    }
}

/// Spawns the background writer thread and returns `(handle, writer)`: the
/// [`LoggingHandle`] the caller must keep alive for the duration of
/// logging, and the [`AsyncWriterHandle`] to hand to `tracing_subscriber`.
pub(crate) fn spawn(
    mut rotating: SizeRotatingFile,
    channel_capacity: usize,
) -> io::Result<(LoggingHandle, AsyncWriterHandle)> {
    let (sender, receiver) = sync_channel::<Vec<u8>>(channel_capacity.max(1));
    let dropped = Arc::new(AtomicU64::new(0));
    let shutdown = Arc::new(AtomicBool::new(false));
    let thread_shutdown = shutdown.clone();

    let writer_thread = std::thread::Builder::new()
        .name("dataforge-logging-writer".to_string())
        .spawn(move || {
            loop {
                match receiver.recv_timeout(SHUTDOWN_POLL_INTERVAL) {
                    Ok(record) => {
                        // A single failed write must not stop the writer
                        // thread — one bad record (e.g. a transient disk
                        // error) should not silently end all future logging
                        // for the rest of the process's life.
                        let _ = rotating.write_record(&record);
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        if thread_shutdown.load(Ordering::Acquire) {
                            break;
                        }
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            // Drain anything already queued before this thread's own
            // `receiver` is dropped, so records accepted before shutdown
            // was requested are not silently lost.
            while let Ok(record) = receiver.try_recv() {
                let _ = rotating.write_record(&record);
            }
            let _ = rotating.flush();
        })?;

    let handle = LoggingHandle {
        dropped: dropped.clone(),
        shutdown,
        writer_thread: Some(writer_thread),
    };
    let writer = AsyncWriterHandle { sender, dropped };
    Ok((handle, writer))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::io::Write as _;
    use std::time::Instant;

    fn wait_until(mut condition: impl FnMut() -> bool, timeout: Duration) -> bool {
        let start = Instant::now();
        while start.elapsed() < timeout {
            if condition() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        condition()
    }

    #[test]
    fn a_written_record_reaches_the_file_on_the_background_thread() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let rotating = SizeRotatingFile::open(base.clone(), 1_000_000, 3).unwrap();
        let (handle, mut writer) = spawn(rotating, 16).unwrap();

        writer.write_all(b"line one\n").unwrap();
        drop(handle); // signals shutdown and joins, guaranteeing a flush

        assert_eq!(std::fs::read_to_string(&base).unwrap(), "line one\n");
    }

    #[test]
    fn write_never_blocks_even_when_the_channel_is_saturated() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let rotating = SizeRotatingFile::open(base, 1_000_000, 3).unwrap();
        // Capacity 1, and we never let the writer thread drain (no drop, no
        // sleep) before hammering it — some `write_all` calls below are
        // guaranteed to land on a full channel.
        let (handle, mut writer) = spawn(rotating, 1).unwrap();

        for i in 0..500u32 {
            writer.write_all(format!("{i}\n").as_bytes()).unwrap();
        }

        assert!(
            wait_until(|| handle.dropped_record_count() > 0, Duration::from_secs(2)),
            "expected at least one record to be dropped under saturation"
        );
    }

    #[test]
    fn dropping_the_handle_flushes_and_joins_before_returning() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let rotating = SizeRotatingFile::open(base.clone(), 1_000_000, 3).unwrap();
        let (handle, mut writer) = spawn(rotating, 64).unwrap();

        for i in 0..50u32 {
            writer.write_all(format!("{i}\n").as_bytes()).unwrap();
        }
        drop(handle);

        // No sleep, no polling: Drop's join() is the synchronization point.
        let contents = std::fs::read_to_string(&base).unwrap();
        assert_eq!(contents.lines().count(), 50);
    }

    #[test]
    fn writing_after_the_handle_is_dropped_does_not_error_or_panic() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let rotating = SizeRotatingFile::open(base, 1_000_000, 3).unwrap();
        let (handle, mut writer) = spawn(rotating, 4).unwrap();
        drop(handle);

        let result = writer.write_all(b"after shutdown\n");
        assert!(result.is_ok());
    }

    #[test]
    fn a_surviving_writer_clone_does_not_prevent_shutdown() {
        // Reproduces the exact scenario that matters in production: the
        // AsyncWriterHandle installed into a tracing subscriber can outlive
        // the LoggingHandle (e.g. the subscriber is torn down slightly
        // later than the handle). Drop must not hang waiting for every
        // clone to disappear.
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let rotating = SizeRotatingFile::open(base, 1_000_000, 3).unwrap();
        let (handle, writer) = spawn(rotating, 16).unwrap();

        let _surviving_clone = writer; // deliberately kept alive past `drop(handle)`
        drop(handle); // must return promptly regardless
    }
}
