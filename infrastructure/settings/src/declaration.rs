//! Declaring what a setting *is*, before any value for it is read or written.

use std::fmt;
use std::sync::Arc;

/// Which scopes a declared setting may be overridden at.
///
/// `docs/01_PRODUCT_BIBLE.md` FR-027 requires that "a setting MUST have a
/// clearly defined scope ... and must not implicitly apply at another
/// level." Most settings make sense to override at either level
/// ([`AllowedScopes::Both`]), but some are inherently global (e.g. a
/// telemetry opt-in flag should not have per-Workspace exceptions) or
/// inherently workspace-local — this type makes that restriction
/// enforceable rather than only documented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllowedScopes {
    /// May only be overridden in the Global layer.
    GlobalOnly,
    /// May only be overridden in the active Workspace's layer.
    WorkspaceOnly,
    /// May be overridden at either layer (the common case).
    Both,
}

impl AllowedScopes {
    pub(crate) const fn allows_global(self) -> bool {
        matches!(self, Self::GlobalOnly | Self::Both)
    }

    pub(crate) const fn allows_workspace(self) -> bool {
        matches!(self, Self::WorkspaceOnly | Self::Both)
    }
}

/// A validator function: given a candidate value, says whether it is
/// acceptable for the setting it is declared against.
pub type Validator = Arc<dyn Fn(&serde_json::Value) -> bool + Send + Sync>;

/// One declared setting: its key, its hard-coded Default value, the scopes
/// it may be overridden at, and a validator that decides whether a
/// candidate override is acceptable.
///
/// Defaults live in code, not in a persisted `Document`
/// (`docs/02_ARCHITECTURE.md` §22: "Defaults: зашиты в код Infrastructure,
/// не хранятся как Document" — persisting the Default would need its own
/// Default, an infinite regress).
#[derive(Clone)]
pub struct SettingDeclaration {
    pub(crate) key: String,
    pub(crate) default: serde_json::Value,
    pub(crate) allowed_scopes: AllowedScopes,
    pub(crate) validate: Validator,
}

impl fmt::Debug for SettingDeclaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SettingDeclaration")
            .field("key", &self.key)
            .field("default", &self.default)
            .field("allowed_scopes", &self.allowed_scopes)
            .finish_non_exhaustive()
    }
}

impl SettingDeclaration {
    /// Declares `key` with `default` and `validate`, overridable at both
    /// scopes (the common case — use [`Self::with_allowed_scopes`] to
    /// narrow it).
    ///
    /// `default` itself is never passed through `validate` — the code that
    /// wrote it is trusted; `validate` gates values arriving from a
    /// persisted layer.
    #[must_use]
    pub fn new(
        key: impl Into<String>,
        default: serde_json::Value,
        validate: impl Fn(&serde_json::Value) -> bool + Send + Sync + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            default,
            allowed_scopes: AllowedScopes::Both,
            validate: Arc::new(validate),
        }
    }

    /// Narrows which scopes this setting may be overridden at (builder-style).
    #[must_use]
    pub const fn with_allowed_scopes(mut self, allowed_scopes: AllowedScopes) -> Self {
        self.allowed_scopes = allowed_scopes;
        self
    }

    /// The declared key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The hard-coded Default value.
    #[must_use]
    pub fn default_value(&self) -> &serde_json::Value {
        &self.default
    }
}
