//! Redacted crash reports.
//!
//! `docs/02_ARCHITECTURE.md` §24 requires that a crash dump "excludes
//! `DataSlice` content — only the call stack and metadata" — the same
//! privacy boundary `dataforge-logging` draws for log records: code-authored
//! diagnostic text (a panic message, a source location, a backtrace of
//! function names) is fine; raw user/`DataSlice` bytes are not. Nothing in
//! this module can violate that boundary by construction, because nothing
//! here ever sees a `DataSlice` — it only reads what
//! [`std::panic::PanicHookInfo`] already exposes.
//!
//! Installing the process-wide panic hook is the caller's decision, not an
//! automatic side effect of depending on this crate — the same "explicit
//! opt-in, no surprise global state" stance `dataforge-logging::init` takes
//! for installing the global tracing subscriber.

use dataforge_common::UtcTimestamp;

/// A redacted snapshot of a panic, safe to persist or display.
#[derive(Debug, Clone)]
pub struct CrashReport {
    /// When the panic occurred.
    pub occurred_at: UtcTimestamp,
    /// The panicking thread's name, if it had one.
    pub thread_name: Option<String>,
    /// The panic's own message.
    pub message: String,
    /// `file:line:column` of the panic site, if available.
    pub location: Option<String>,
    /// A captured backtrace (function names and source locations only —
    /// never Data Slice content, since a backtrace cannot contain it).
    /// `None` if backtraces are unsupported on this platform.
    pub backtrace: Option<String>,
}

impl CrashReport {
    /// Builds a report from a real panic hook callback's info.
    #[must_use]
    pub fn from_panic_info(info: &std::panic::PanicHookInfo<'_>) -> Self {
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "<non-string panic payload>".to_string());

        Self {
            occurred_at: UtcTimestamp::now(),
            thread_name: std::thread::current().name().map(str::to_string),
            message,
            location: info.location().map(std::string::ToString::to_string),
            backtrace: Some(std::backtrace::Backtrace::force_capture().to_string()),
        }
    }
}

/// Installs `on_crash` as the process-wide panic hook, replacing whatever
/// hook was previously installed (Rust's default hook prints to stderr;
/// callers wanting that behavior preserved alongside their own should print
/// it themselves before or after calling `on_crash`).
///
/// This is process-global state (`std::panic::set_hook`); call it once, at
/// real application startup — exactly like `dataforge_logging::init`.
pub fn install_panic_hook(on_crash: impl Fn(CrashReport) + Send + Sync + 'static) {
    std::panic::set_hook(Box::new(move |info| {
        on_crash(CrashReport::from_panic_info(info));
    }));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// The only test in this crate that touches the process-wide panic
    /// hook. `std::panic::set_hook`/`take_hook` are global state with no
    /// per-thread scoping, so this single test function exercises every
    /// panic-hook scenario sequentially (string payload, then non-string
    /// payload) and restores the previous hook before returning — no other
    /// test in this crate installs a hook, so there is nothing to race
    /// with, and folding both scenarios into one function keeps it that way
    /// even under cargo's default parallel test execution.
    #[test]
    fn crash_report_captures_panics_via_a_real_installed_hook() {
        let previous_hook = std::panic::take_hook();
        let captured: Arc<Mutex<Option<CrashReport>>> = Arc::new(Mutex::new(None));
        let captured_for_hook = captured.clone();

        std::panic::set_hook(Box::new(move |info| {
            *captured_for_hook
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some(CrashReport::from_panic_info(info));
        }));

        // Scenario 1: a `&str` panic payload.
        let result = std::panic::catch_unwind(|| {
            panic!("deliberate test panic");
        });
        assert!(
            result.is_err(),
            "the panic should have been caught, not propagated"
        );
        let report = captured
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
            .expect("the hook must have run and captured a report");
        assert_eq!(report.message, "deliberate test panic");
        assert!(report.location.is_some());

        // Scenario 2: a non-string panic payload — must not panic while
        // building the report itself.
        let result = std::panic::catch_unwind(|| {
            std::panic::panic_any(42_i32);
        });
        assert!(result.is_err());
        let report = captured
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
            .expect("the hook must have run again");
        assert_eq!(report.message, "<non-string panic payload>");

        std::panic::set_hook(previous_hook);
    }
}
