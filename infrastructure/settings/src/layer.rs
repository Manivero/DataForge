//! One scope's persisted set of overrides.

use dataforge_data_model::error::ValidationError;
use dataforge_data_model::CoreError;
use std::collections::BTreeMap;

/// The raw override values for one scope (Global, or one Workspace).
///
/// This type is deliberately storage-mechanism-agnostic: it knows how to
/// (de)serialize itself as bytes ([`Self::to_bytes`]/[`Self::from_bytes`]),
/// but not how those bytes reach disk. `docs/02_ARCHITECTURE.md` §22 says
/// overrides are stored the same way as any other `Document`
/// (`dataforge_storage::DocumentStore`) — reusing that mechanism is real,
/// but it is the *caller's* wiring (the Application Kernel, Milestone 6)
/// that connects `to_bytes()`/`from_bytes()` to an actual `Document`, the
/// same pattern `dataforge-command-bus` already uses for its `CommandLog`
/// (see `DECISION_LOG.md` DECISION-011).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettingsLayer {
    overrides: BTreeMap<String, serde_json::Value>,
}

impl SettingsLayer {
    /// A layer with no overrides.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// The raw override for `key`, if this layer has one — regardless of
    /// whether it is currently valid against any declaration (validation
    /// happens in `SettingsResolver`, which has the declarations; this
    /// type just holds bytes-shaped values).
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        self.overrides.get(key)
    }

    /// Sets (or replaces) the raw override for `key`.
    pub fn set(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.overrides.insert(key.into(), value);
    }

    /// Removes the override for `key`, if any, returning it.
    pub fn remove(&mut self, key: &str) -> Option<serde_json::Value> {
        self.overrides.remove(key)
    }

    /// All keys currently overridden in this layer.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.overrides.keys().map(String::as_str)
    }

    /// Serializes this layer as canonical JSON bytes, suitable for handing
    /// to `DocumentStore::stage`/`commit`. Key order is deterministic
    /// (`BTreeMap` iteration order), matching `docs/08_PLATFORM_GOVERNANCE.md`
    /// §2.3's canonical-serialization requirement (stable digest/diff
    /// across machines) for the parts of it this crate controls — full
    /// Unicode-NFC normalization of string values remains TECH-DEBT-001.
    ///
    /// # Errors
    /// [`CoreError::Validation`] in the (practically unreachable, since
    /// `serde_json::Value` trees are always representable) case that
    /// serialization fails.
    pub fn to_bytes(&self) -> Result<Vec<u8>, CoreError> {
        serde_json::to_vec(&self.overrides).map_err(|err| {
            CoreError::Validation(ValidationError::new(format!(
                "serializing settings layer: {err}"
            )))
        })
    }

    /// Deserializes a layer previously produced by [`Self::to_bytes`].
    ///
    /// # Errors
    /// [`CoreError::Validation`] if `bytes` is not a JSON object of
    /// key→value overrides.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CoreError> {
        let overrides = serde_json::from_slice(bytes).map_err(|err| {
            CoreError::Validation(ValidationError::new(format!(
                "parsing settings layer: {err}"
            )))
        })?;
        Ok(Self { overrides })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn set_and_get_round_trip() {
        let mut layer = SettingsLayer::empty();
        layer.set("theme.accent", serde_json::json!("teal"));
        assert_eq!(layer.get("theme.accent"), Some(&serde_json::json!("teal")));
        assert_eq!(layer.get("missing"), None);
    }

    #[test]
    fn remove_returns_the_previous_value() {
        let mut layer = SettingsLayer::empty();
        layer.set("k", serde_json::json!(1));
        assert_eq!(layer.remove("k"), Some(serde_json::json!(1)));
        assert_eq!(layer.get("k"), None);
        assert_eq!(layer.remove("k"), None);
    }

    #[test]
    fn to_bytes_and_from_bytes_round_trip() {
        let mut layer = SettingsLayer::empty();
        layer.set("a", serde_json::json!(1));
        layer.set("b", serde_json::json!({"nested": true}));

        let bytes = layer.to_bytes().unwrap();
        let restored = SettingsLayer::from_bytes(&bytes).unwrap();
        assert_eq!(layer, restored);
    }

    #[test]
    fn serialization_key_order_is_deterministic() {
        let mut a = SettingsLayer::empty();
        a.set("zebra", serde_json::json!(1));
        a.set("apple", serde_json::json!(2));

        let mut b = SettingsLayer::empty();
        b.set("apple", serde_json::json!(2));
        b.set("zebra", serde_json::json!(1));

        // Insertion order differs; serialized bytes must not.
        assert_eq!(a.to_bytes().unwrap(), b.to_bytes().unwrap());
    }

    #[test]
    fn from_bytes_rejects_non_object_json() {
        let result = SettingsLayer::from_bytes(b"[1, 2, 3]");
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[test]
    fn from_bytes_rejects_malformed_json() {
        let result = SettingsLayer::from_bytes(b"not json at all");
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[test]
    fn keys_lists_every_override() {
        let mut layer = SettingsLayer::empty();
        layer.set("a", serde_json::json!(1));
        layer.set("b", serde_json::json!(2));
        let mut keys: Vec<&str> = layer.keys().collect();
        keys.sort_unstable();
        assert_eq!(keys, vec!["a", "b"]);
    }
}
