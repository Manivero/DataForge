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
//! The nested payload types are `#[non_exhaustive]` structs, so each
//! carries a `new(...)` constructor plus `with_*` builder methods —
//! `#[non_exhaustive]` blocks struct-literal construction from outside this
//! crate by design.
//!
//! # Redaction
//! Per `docs/14_SECURITY.md` SEC-LAW-024: error messages must never contain
//! raw `DataSlice` bytes, secret values, or full user paths.

use uuid::Uuid;

/// A stable, opaque identifier for an internal (non-user-actionable) bug.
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

impl ValidationError {
    /// Constructs a `ValidationError` with only the required `message`.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            field: None,
            expected: None,
            actual: None,
        }
    }

    /// Sets the failing field (builder-style).
    #[must_use]
    pub fn with_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }

    /// Sets the expected value description (builder-style).
    #[must_use]
    pub fn with_expected(mut self, expected: impl Into<String>) -> Self {
        self.expected = Some(expected.into());
        self
    }

    /// Sets the actual value description (builder-style).
    #[must_use]
    pub fn with_actual(mut self, actual: impl Into<String>) -> Self {
        self.actual = Some(actual.into());
        self
    }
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

impl IntegrityViolation {
    /// Constructs an `IntegrityViolation` with only the required `message`.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            entity: None,
            expected_digest: None,
            actual_digest: None,
        }
    }

    /// Sets the failing entity identifier (builder-style).
    #[must_use]
    pub fn with_entity(mut self, entity: impl Into<String>) -> Self {
        self.entity = Some(entity.into());
        self
    }

    /// Sets the expected digest (builder-style).
    #[must_use]
    pub fn with_expected_digest(mut self, digest: impl Into<String>) -> Self {
        self.expected_digest = Some(digest.into());
        self
    }

    /// Sets the actual digest found (builder-style).
    #[must_use]
    pub fn with_actual_digest(mut self, digest: impl Into<String>) -> Self {
        self.actual_digest = Some(digest.into());
        self
    }
}

/// Unsupported schema version or a missing dependency.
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

impl CompatibilityIssue {
    /// Constructs a `CompatibilityIssue` with only the required `message`.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            required_schema_version: None,
            found_schema_version: None,
        }
    }

    /// Sets the schema versions involved (builder-style).
    #[must_use]
    pub const fn with_versions(mut self, required: u32, found: u32) -> Self {
        self.required_schema_version = Some(required);
        self.found_schema_version = Some(found);
        self
    }
}

/// A typed I/O failure. Never carries a raw OS path or a `std::io::Error`
/// directly.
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
        /// Redacted description.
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

impl Conflict {
    /// Constructs a `Conflict` from the two parent references being compared.
    #[must_use]
    pub const fn new(expected_parent: Option<String>, actual_parent: Option<String>) -> Self {
        Self {
            expected_parent,
            actual_parent,
        }
    }
}

/// The Core Layer's root error type.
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
    /// The operation was cancelled cooperatively.
    #[error("cancelled")]
    Cancelled,
    /// An internal invariant was violated. Carries only a [`BugId`].
    #[error("internal error (bug {bug_id})")]
    Internal {
        /// Stable, reportable identifier. Not derived from any user content.
        bug_id: BugId,
    },
}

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
        let err: CoreError = ValidationError::new("bad size")
            .with_field("len")
            .with_expected("<= 1024")
            .with_actual("2048")
            .into();
        assert!(matches!(err, CoreError::Validation(_)));
    }

    #[test]
    fn display_never_panics_and_is_non_empty() {
        let cases: Vec<CoreError> = vec![
            ValidationError::new("m").into(),
            IntegrityViolation::new("m").into(),
            CompatibilityIssue::new("m").with_versions(2, 1).into(),
            StorageError::NotFound {
                resource: "doc-1".into(),
            }
            .into(),
            Conflict::new(Some("a".into()), Some("b".into())).into(),
            CoreError::Cancelled,
            CoreError::Internal {
                bug_id: BugId(Uuid::nil()),
            },
        ];
        for case in cases {
            assert!(!case.to_string().is_empty());
        }
    }

    #[test]
    fn constructors_produce_working_builders() {
        let v = ValidationError::new("x")
            .with_field("f")
            .with_expected("e")
            .with_actual("a");
        assert_eq!(v.field.as_deref(), Some("f"));
        let c = CompatibilityIssue::new("x").with_versions(3, 2);
        assert_eq!(c.required_schema_version, Some(3));
        assert_eq!(c.found_schema_version, Some(2));
    }
}
