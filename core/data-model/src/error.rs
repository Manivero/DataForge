//! The Core Layer error hierarchy.
//!
//! `docs/05_CORE_ENGINE.md` §6 defines the shape:
//!
//! ```text
//! CoreError
//! ├── ValidationError       # schema/type/size/precondition
//! ├── IntegrityError        # digest, signature, parent chain or corruption
//! ├── CompatibilityError    # unsupported schema or missing dependency
//! ├── StorageError          # typed I/O failure, no raw path/secret leakage
//! ├── ConflictError         # expected parent/current state differs
//! ├── Cancelled
//! └── InternalError         # stable bug id; no user payload
//! ```
//!
//! Every variant is `#[non_exhaustive]`-friendly at the [`CoreError`] level
//! (the enum itself is `#[non_exhaustive]`) so that adding a variant later
//! is a MINOR, not a MAJOR, change (`docs/17_CODE_STANDARDS.md` §C.12.4).
//!
//! # Redaction
//! Per `docs/05_CORE_ENGINE.md` §6 and `docs/14_SECURITY.md` SEC-LAW-024:
//! error messages, logs, and telemetry must never contain raw `DataSlice`
//! bytes, secret values, or full user paths. Every `message`/`reason` field
//! on the nested types below is a place a future implementer MUST redact
//! before populating — this module cannot enforce that at the type level
//! (a `String` can't prove it's redacted), so it is called out here
//! explicitly at the one place every such field is defined.

use uuid::Uuid;

/// A stable, opaque identifier for an internal (non-user-actionable) bug.
///
/// Per CORE-LAW-009 ("typed errors with stable machine-readable codes"),
/// this is what a user is told to include in a bug report — never a raw
/// panic message or stack trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BugId(pub Uuid);

impl std::fmt::Display for BugId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, f)
    }
}

/// Schema, type, size, or precondition violation.
#[derive(Debug, Clone, thiserror::Error)]
#[error("validation failed: {message}")]
#[non_exhaustive]
pub struct ValidationError {
    /// Human-readable, redacted description of what failed.
    pub message: String,
    /// The specific field or path that failed, if applicable.
    pub field: Option<String>,
    /// What was expected, if expressible without leaking user content.
    pub expected: Option<String>,
    /// What was found, if expressible without leaking user content.
    pub actual: Option<String>,
}

/// Digest, signature, or parent-chain mismatch; corruption.
#[derive(Debug, Clone, thiserror::Error)]
#[error("integrity violation: {message}")]
#[non_exhaustive]
pub struct IntegrityViolation {
    /// Human-readable, redacted description.
    pub message: String,
    /// Which entity (by id, not by raw path) failed verification.
    pub entity: Option<String>,
    /// The digest that was expected, if applicable.
    pub expected_digest: Option<String>,
    /// The digest that was actually found, if applicable.
    pub actual_digest: Option<String>,
}

/// Unsupported schema version or a missing dependency
/// (`docs/08_PLATFORM_GOVERNANCE.md` §2.2 `NotReproducible`).
#[derive(Debug, Clone, thiserror::Error)]
#[error("compatibility error: {message}")]
#[non_exhaustive]
pub struct CompatibilityIssue {
    /// Human-readable, redacted description.
    pub message: String,
    /// Schema version required by the caller/reader.
    pub required_schema_version: Option<u32>,
    /// Schema version actually found.
    pub found_schema_version: Option<u32>,
}

/// A typed I/O failure. Never carries a raw OS path or a `std::io::Error`
/// directly (`docs/05_CORE_ENGINE.md` §6: "no raw path/secret leakage") —
/// the Storage Layer (Milestone 3) is responsible for converting an
/// underlying `std::io::Error` into one of these redacted variants at its
/// boundary, not for propagating it as-is.
#[derive(Debug, Clone, thiserror::Error)]
#[non_exhaustive]
pub enum StorageError {
    /// The requested resource does not exist.
    #[error("not found: {resource}")]
    NotFound {
        /// A redacted, stable resource identifier (not a raw filesystem path).
        resource: String,
    },
    /// The caller lacks permission for the requested access.
    #[error("permission denied")]
    PermissionDenied,
    /// The resource exists but failed integrity/schema checks on read.
    #[error("corrupt: {reason}")]
    Corrupt {
        /// Redacted description of what was wrong.
        reason: String,
    },
    /// Any other typed I/O failure not covered above.
    #[error("storage I/O failure: {reason}")]
    Io {
        /// Redacted description — MUST NOT embed a raw OS path or
        /// the platform's raw error text if that text could contain one.
        reason: String,
    },
}

/// The expected parent/current state differs from what the caller assumed.
#[derive(Debug, Clone, thiserror::Error)]
#[error("conflict: expected parent {expected_parent:?}, found {actual_parent:?}")]
#[non_exhaustive]
pub struct Conflict {
    /// The parent Snapshot/digest the caller expected.
    pub expected_parent: Option<String>,
    /// The parent Snapshot/digest actually current.
    pub actual_parent: Option<String>,
}

/// The Core Layer's root error type.
///
/// See the module-level docs for the normative shape
/// (`docs/05_CORE_ENGINE.md` §6). Marked `#[non_exhaustive]` so that adding
/// a variant is a MINOR, not a MAJOR, change
/// (`docs/17_CODE_STANDARDS.md` §C.12.4).
#[derive(Debug, Clone, thiserror::Error)]
#[non_exhaustive]
pub enum CoreError {
    /// See [`ValidationError`].
    #[error(transparent)]
    Validation(#[from] ValidationError),
    /// See [`IntegrityViolation`].
    #[error(transparent)]
    Integrity(#[from] IntegrityViolation),
    /// See [`CompatibilityIssue`].
    #[error(transparent)]
    Compatibility(#[from] CompatibilityIssue),
    /// See [`StorageError`].
    #[error(transparent)]
    Storage(#[from] StorageError),
    /// See [`Conflict`].
    #[error(transparent)]
    Conflict(#[from] Conflict),
    /// The operation was cancelled cooperatively
    /// (`docs/05_CORE_ENGINE.md` CORE-INVARIANT-017: cancellation never
    /// publishes partial output as complete).
    #[error("cancelled")]
    Cancelled,
    /// An internal invariant was violated. Carries only a [`BugId`] — no
    /// user payload, per CORE-LAW-009 / `docs/05_CORE_ENGINE.md` §6.
    #[error("internal error (bug {bug_id})")]
    Internal {
        /// Stable, reportable identifier. Not derived from any user content.
        bug_id: BugId,
    },
}

// Compile-time proof that CoreError satisfies the error-type contract
// required everywhere in this workspace (docs/17_CODE_STANDARDS.md
// CODE-INV-009: "Every error type implements
// std::error::Error + Send + Sync + 'static").
#[allow(dead_code)]
fn _assert_core_error_is_a_conforming_error_type() {
    fn assert_impl<T: std::error::Error + Send + Sync + 'static>() {}
    assert_impl::<CoreError>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_error_is_send_sync_static() {
        fn assert_impl<T: Send + Sync + 'static>() {}
        assert_impl::<CoreError>();
    }

    #[test]
    fn nested_errors_convert_via_from() {
        let err: CoreError = ValidationError {
            message: "bad size".into(),
            field: Some("len".into()),
            expected: Some("<= 1024".into()),
            actual: Some("2048".into()),
        }
        .into();
        assert!(matches!(err, CoreError::Validation(_)));
    }

    #[test]
    fn display_never_panics_and_is_non_empty() {
        let cases: Vec<CoreError> = vec![
            ValidationError {
                message: "m".into(),
                field: None,
                expected: None,
                actual: None,
            }
            .into(),
            IntegrityViolation {
                message: "m".into(),
                entity: None,
                expected_digest: None,
                actual_digest: None,
            }
            .into(),
            CompatibilityIssue {
                message: "m".into(),
                required_schema_version: Some(2),
                found_schema_version: Some(1),
            }
            .into(),
            StorageError::NotFound {
                resource: "doc-1".into(),
            }
            .into(),
            Conflict {
                expected_parent: Some("a".into()),
                actual_parent: Some("b".into()),
            }
            .into(),
            CoreError::Cancelled,
            CoreError::Internal {
                bug_id: BugId(Uuid::nil()),
            },
        ];
        for case in cases {
            assert!(!case.to_string().is_empty());
        }
    }
}
