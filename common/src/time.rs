//! UTC-only timestamps.

use std::fmt;

use chrono::{DateTime, SecondsFormat, Utc};

/// A UTC timestamp.
///
/// Per `docs/12_PROJECT_SYSTEM.md` PRJ-LAW-042 ("All timestamps — UTC
/// (ISO-8601)") and `docs/06_OPERATION_ENGINE.md` OP-LAW-021 (an Operation
/// MUST NOT depend on locale/timezone/environment unless passed explicitly
/// via Context), this type deliberately has **no** local-timezone
/// constructor. If a caller needs "now" for anything that affects a
/// deterministic computation (an Operation, a digest, a cache key), that is
/// almost always a bug — wall-clock time belongs in audit/log timestamps,
/// not in inputs to anything that must be reproducible
/// (`docs/17_CODE_STANDARDS.md` CODE-ANTI-029 / `docs/06_OPERATION_ENGINE.md`
/// Anti-Pattern #29).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
pub struct UtcTimestamp(DateTime<Utc>);

impl UtcTimestamp {
    /// Returns the current wall-clock time.
    ///
    /// Callers implementing deterministic computation (Operations, digests,
    /// cache keys) MUST NOT call this directly — take a `UtcTimestamp` as an
    /// explicit parameter instead, per OP-LAW-021.
    #[must_use]
    pub fn now() -> Self {
        Self(Utc::now())
    }

    /// Wraps an existing UTC `DateTime`.
    #[must_use]
    pub const fn from_datetime(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }

    /// Returns the underlying `chrono::DateTime<Utc>`.
    #[must_use]
    pub const fn as_datetime(&self) -> DateTime<Utc> {
        self.0
    }

    /// Renders as RFC 3339 / ISO 8601 with millisecond precision and a `Z`
    /// suffix (e.g. `2026-07-19T12:00:00.000Z`).
    #[must_use]
    pub fn to_rfc3339(&self) -> String {
        self.0.to_rfc3339_opts(SecondsFormat::Millis, true)
    }
}

impl fmt::Display for UtcTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_rfc3339())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn now_is_monotonic_enough_for_ordering() {
        let a = UtcTimestamp::now();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let b = UtcTimestamp::now();
        assert!(a <= b);
    }

    #[test]
    fn rfc3339_round_trips_via_chrono() {
        let ts = UtcTimestamp::now();
        let s = ts.to_rfc3339();
        let parsed = DateTime::parse_from_rfc3339(&s)
            .expect("invariant: our own to_rfc3339 output always parses")
            .with_timezone(&Utc);
        // Millisecond precision means we compare at millisecond resolution.
        assert_eq!(
            ts.as_datetime().timestamp_millis(),
            parsed.timestamp_millis()
        );
    }

    #[test]
    fn serde_round_trips() {
        let ts = UtcTimestamp::now();
        let json =
            serde_json::to_string(&ts).expect("invariant: serializing a timestamp never fails");
        let back: UtcTimestamp = serde_json::from_str(&json)
            .expect("invariant: round-tripping our own output never fails");
        assert_eq!(ts, back);
    }
}
