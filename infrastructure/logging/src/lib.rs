//! `dataforge-logging` — structured, privacy-safe, non-blocking logging.
//!
//! Implements `docs/02_ARCHITECTURE.md` §23 (Logging System):
//!
//! - **Structured, not free text.** Records are field-value pairs, rendered
//!   as JSON (`tracing_subscriber`'s `json()` formatter), so they are
//!   machine-parseable rather than grep-only prose.
//! - **Standard level hierarchy**, default `INFO` in a release build,
//!   `DEBUG` in a debug build (`docs/02_ARCHITECTURE.md` §23: "уровень по
//!   умолчанию в production-сборке — info").
//! - **Never blocks the caller, never runs on the async runtime.** Writing
//!   a record hands a formatted buffer to a bounded channel
//!   ([`writer::AsyncWriterHandle`]) read by one dedicated background
//!   `std::thread` — deliberately not Tokio, so logging keeps working
//!   before the runtime starts and during panic unwinding. Overflow drops
//!   the record and counts it ([`LoggingHandle::dropped_record_count`]),
//!   never blocks.
//! - **Rotates by size and by retained count** ([`rotation::SizeRotatingFile`]
//!   — hand-rolled because `tracing-appender`, the ecosystem-standard
//!   non-blocking-writer crate, only rotates by time; see
//!   `DECISION_LOG.md` DECISION-012).
//! - **Privacy.** [`redact_path`] renders a path relative to the workspace
//!   root (or a placeholder if it is outside it) — full user filesystem
//!   paths MUST NOT reach the log. A helper for redacting `DataSlice`
//!   content is deferred until a concrete `DataSlice` byte-container type
//!   exists in the workspace to design it against (Operation Engine,
//!   Milestone 7) — there is nothing to redact yet.
//!
//! # What this crate deliberately does not decide
//!
//! Rotation thresholds and the log directory are [`LoggingConfig`] fields,
//! not values this crate reads from `dataforge-settings` directly:
//! `docs/02_ARCHITECTURE.md` PRINCIPLE-008 keeps Infrastructure components
//! from depending on each other (each depends on Core Layer at most, per
//! `docs/02_ARCHITECTURE.md` §5), so translating a live Settings value into
//! a `LoggingConfig` is the Application Kernel's job (Milestone 6), not
//! this crate's.

#![deny(dead_code)]
#![warn(missing_docs)]
#![warn(unused_imports)]

mod rotation;
mod writer;

pub use rotation::redact_path;
pub use writer::LoggingHandle;

use dataforge_data_model::error::{BugId, StorageError};
use dataforge_data_model::CoreError;
use rotation::SizeRotatingFile;
use std::path::PathBuf;
use tracing::Level;
use uuid::Uuid;

/// Configuration for [`build`]/[`init`]. Construct with [`LoggingConfig::new`]
/// and adjust with the `with_*` builder methods; every field has a
/// documented default so callers only need to override what they care
/// about.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct LoggingConfig {
    /// Directory the log file (and its rotated generations) live in. The
    /// caller resolves the actual OS-appropriate system application
    /// directory (`docs/02_ARCHITECTURE.md` §23: "Workspace-independent
    /// system directory of the application") — this crate does not
    /// hard-code a platform path.
    pub log_dir: PathBuf,
    /// Base file name, without extension (e.g. `"dataforge"` produces
    /// `dataforge.log`, `dataforge.log.1`, ...).
    pub file_stem: String,
    /// The most verbose level that will be recorded. Default: [`Level::DEBUG`]
    /// in a debug build, [`Level::INFO`] in a release build.
    pub max_level: Level,
    /// Rotate once the active file would exceed this many bytes. Default: 10 MiB.
    pub max_file_bytes: u64,
    /// How many rotated backup generations to retain, in addition to the
    /// active file (`.1` is the newest backup, `.<max_files>` the oldest).
    /// Default: 5.
    pub max_files: usize,
    /// Capacity of the bounded channel between the calling thread and the
    /// background writer thread. Default: 1024.
    pub channel_capacity: usize,
}

impl LoggingConfig {
    /// A config with every documented default, logging into `log_dir`.
    #[must_use]
    pub fn new(log_dir: impl Into<PathBuf>) -> Self {
        Self {
            log_dir: log_dir.into(),
            file_stem: "dataforge".to_string(),
            max_level: if cfg!(debug_assertions) {
                Level::DEBUG
            } else {
                Level::INFO
            },
            max_file_bytes: 10 * 1024 * 1024,
            max_files: 5,
            channel_capacity: 1024,
        }
    }

    /// Overrides the base file name (builder-style).
    #[must_use]
    pub fn with_file_stem(mut self, file_stem: impl Into<String>) -> Self {
        self.file_stem = file_stem.into();
        self
    }

    /// Overrides the most verbose recorded level (builder-style).
    #[must_use]
    pub const fn with_max_level(mut self, max_level: Level) -> Self {
        self.max_level = max_level;
        self
    }

    /// Overrides the per-file rotation threshold, in bytes (builder-style).
    #[must_use]
    pub const fn with_max_file_bytes(mut self, max_file_bytes: u64) -> Self {
        self.max_file_bytes = max_file_bytes;
        self
    }

    /// Overrides how many generations are retained (builder-style).
    #[must_use]
    pub const fn with_max_files(mut self, max_files: usize) -> Self {
        self.max_files = max_files;
        self
    }

    /// Overrides the bounded-channel capacity (builder-style).
    #[must_use]
    pub const fn with_channel_capacity(mut self, channel_capacity: usize) -> Self {
        self.channel_capacity = channel_capacity;
        self
    }
}

/// Builds a `tracing` subscriber and its backing writer thread from
/// `config`, without installing the subscriber globally. Real application
/// startup should use [`init`] instead; this function exists so tests (and
/// any caller wanting more than one subscriber in the same process) can use
/// `tracing::subscriber::with_default` to scope it, rather than fighting
/// over the one-per-process global default.
///
/// # Errors
/// [`CoreError::Storage`] (as `StorageError::Io`) if the log directory or
/// file cannot be opened, or the writer thread cannot be spawned.
pub fn build(
    config: LoggingConfig,
) -> Result<(Box<dyn tracing::Subscriber + Send + Sync>, LoggingHandle), CoreError> {
    std::fs::create_dir_all(&config.log_dir)
        .map_err(|_| io_err("creating the log directory failed"))?;

    let base_path = config.log_dir.join(format!("{}.log", config.file_stem));
    let rotating = SizeRotatingFile::open(base_path, config.max_file_bytes, config.max_files)
        .map_err(|_| io_err("opening the log file failed"))?;

    let (handle, async_writer) = writer::spawn(rotating, config.channel_capacity)
        .map_err(|_| io_err("spawning the logging writer thread failed"))?;

    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_max_level(config.max_level)
        .with_writer(async_writer)
        .finish();

    Ok((Box::new(subscriber), handle))
}

/// Builds the subscriber via [`build`] and installs it as the process-wide
/// default. Call this once, at real application startup; the returned
/// [`LoggingHandle`] must be kept alive for as long as logging should keep
/// working (dropping it flushes and shuts down the writer thread).
///
/// # Errors
/// Everything [`build`] can return, plus [`CoreError::Internal`] if a
/// global default subscriber has already been installed in this process.
pub fn init(config: LoggingConfig) -> Result<LoggingHandle, CoreError> {
    let (subscriber, handle) = build(config)?;
    tracing::subscriber::set_global_default(subscriber).map_err(|_| CoreError::Internal {
        // Stable per call-site, not per-process-random: this exact
        // condition (global default already installed) always maps to the
        // same bug id, so occurrences are greppable/reportable
        // (`docs/05_CORE_ENGINE.md` §6: "stable bug id; no user payload").
        bug_id: BugId(Uuid::from_u128(0xd47a_f0c9_0001)),
    })?;
    Ok(handle)
}

/// Wraps an I/O failure as a redacted [`CoreError::Storage`], per
/// `docs/14_SECURITY.md` SEC-LAW-024: the raw OS error text (which may
/// embed a full filesystem path) is never included, only the
/// caller-supplied, already-redacted `context` label — mirroring
/// `dataforge_storage`'s own `io_err` helper.
fn io_err(context: &str) -> CoreError {
    StorageError::Io {
        reason: context.to_string(),
    }
    .into()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn build_creates_the_log_directory_and_file() {
        let dir = tempfile::tempdir().unwrap();
        let log_dir = dir.path().join("logs");
        let config = LoggingConfig::new(&log_dir);
        let (subscriber, handle) = build(config).unwrap();

        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(field = "value", "a test record");
        });
        drop(handle);

        assert!(log_dir.join("dataforge.log").exists());
        let contents = std::fs::read_to_string(log_dir.join("dataforge.log")).unwrap();
        assert!(contents.contains("a test record"));
        assert!(contents.contains("\"field\":\"value\""));
    }

    #[test]
    fn events_below_max_level_are_not_recorded() {
        let dir = tempfile::tempdir().unwrap();
        let config = LoggingConfig::new(dir.path()).with_max_level(Level::WARN);
        let (subscriber, handle) = build(config).unwrap();

        tracing::subscriber::with_default(subscriber, || {
            tracing::info!("should be filtered out");
            tracing::warn!("should be recorded");
        });
        drop(handle);

        let contents = std::fs::read_to_string(dir.path().join("dataforge.log")).unwrap();
        assert!(!contents.contains("should be filtered out"));
        assert!(contents.contains("should be recorded"));
    }

    #[test]
    fn default_max_level_is_debug_in_a_debug_build() {
        let config = LoggingConfig::new("/irrelevant");
        // This crate (and the whole workspace, per Cargo.toml) is built
        // with debug_assertions on for `cargo test`.
        if cfg!(debug_assertions) {
            assert_eq!(config.max_level, Level::DEBUG);
        } else {
            assert_eq!(config.max_level, Level::INFO);
        }
    }

    #[test]
    fn dropped_record_count_starts_at_zero() {
        let dir = tempfile::tempdir().unwrap();
        let (_subscriber, handle) = build(LoggingConfig::new(dir.path())).unwrap();
        assert_eq!(handle.dropped_record_count(), 0);
    }

    #[test]
    fn rotation_settings_are_honored_end_to_end() {
        let dir = tempfile::tempdir().unwrap();
        let config = LoggingConfig::new(dir.path())
            .with_max_file_bytes(200)
            .with_max_files(2);
        let (subscriber, handle) = build(config).unwrap();

        tracing::subscriber::with_default(subscriber, || {
            for i in 0..50 {
                tracing::info!(
                    iteration = i,
                    "padding this record out so it rotates soon enough"
                );
            }
        });
        drop(handle);

        // max_files = 2 means at most two backup generations (.1 and .2);
        // enough records were written above to force well past that.
        assert!(dir.path().join("dataforge.log").exists());
        assert!(dir.path().join("dataforge.log.1").exists());
        assert!(!dir.path().join("dataforge.log.3").exists());
    }

    #[test]
    fn init_fails_the_second_time_it_is_called_in_the_same_process() {
        // set_global_default can only succeed once per process; the very
        // first call in the whole test binary "wins" (test execution order
        // is unspecified), so this test only asserts the *shape* of the
        // interaction, not which specific call succeeds: exactly one of
        // "this call" and "some earlier call in this process" must have
        // taken the slot, and a second attempt here must fail closed.
        let dir = tempfile::tempdir().unwrap();
        let first = init(LoggingConfig::new(dir.path()));
        let second = init(LoggingConfig::new(dir.path()));
        assert!(
            first.is_err() || second.is_err(),
            "set_global_default is one-shot per process; at least one of two calls must fail"
        );
    }
}
