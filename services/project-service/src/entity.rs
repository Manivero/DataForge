//! Entity identity and the self-describing Document envelope.
//!
//! A Project is a set of Documents committed atomically as one Snapshot
//! (`docs/05_CORE_ENGINE.md` CORE-INVARIANT-024). Every Document in a
//! Project Snapshot wraps its owner-defined payload in an [`EntityEnvelope`]
//! naming the *logical* entity it represents — a `kind` (e.g. `"workflow"`)
//! and an `entity_id`. That is what lets a Project answer "which Document is
//! workflow X right now?" even though a Document's own
//! [`DocumentId`](dataforge_data_model::DocumentId) changes every time the
//! entity is re-committed.
//!
//! The Snapshot's membership list is the *only* record of which entities
//! exist; the Project derives its index from the envelopes. See
//! `DECISION_LOG.md` DECISION-018 for why there is no separate entity list.

use std::fmt;

use dataforge_data_model::error::ValidationError;
use dataforge_data_model::CoreError;
use serde::{Deserialize, Serialize};

use crate::manifest::{MANIFEST_ENTITY_ID, MANIFEST_KIND};

/// Longest accepted `kind` or `entity_id`, in bytes.
pub const MAX_KEY_COMPONENT_LEN: usize = 128;

/// The logical identity of one entity in a Project: what *kind* of thing it
/// is, and which one.
///
/// Both components are restricted to a conservative, path-safe, log-safe
/// charset (see [`EntityKey::new`]) because they appear in diagnostics.
/// There is deliberately no `Deserialize`: an unvalidated key must never be
/// constructible from external bytes — go through [`EntityKey::new`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityKey {
    kind: String,
    id: String,
}

impl EntityKey {
    /// Validates and constructs a key.
    ///
    /// Each component must be 1–[`MAX_KEY_COMPONENT_LEN`] bytes, start with
    /// an ASCII letter or digit, and otherwise contain only ASCII letters,
    /// digits, `.`, `_`, `:` or `-`.
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] naming the offending component.
    pub fn new(kind: impl Into<String>, id: impl Into<String>) -> Result<Self, CoreError> {
        let kind = kind.into();
        let id = id.into();
        validate_component("kind", &kind)?;
        validate_component("entity id", &id)?;
        Ok(Self { kind, id })
    }

    /// The reserved key of the Project manifest.
    ///
    /// Built here, inside the module that owns the invariant, rather than by
    /// outside code reaching into the private fields. A test pins that the
    /// reserved constants always satisfy [`EntityKey::new`].
    pub(crate) fn manifest() -> Self {
        Self {
            kind: MANIFEST_KIND.to_owned(),
            id: MANIFEST_ENTITY_ID.to_owned(),
        }
    }

    /// The entity's kind (e.g. `"workflow"`).
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The entity's id within its kind.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}

impl fmt::Display for EntityKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.kind, self.id)
    }
}

fn validate_component(field: &str, value: &str) -> Result<(), CoreError> {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return Err(ValidationError::new(format!("{field} must not be empty")).into());
    };
    if value.len() > MAX_KEY_COMPONENT_LEN {
        return Err(
            ValidationError::new(format!("{field} exceeds {MAX_KEY_COMPONENT_LEN} bytes")).into(),
        );
    }
    if !first.is_ascii_alphanumeric() {
        return Err(ValidationError::new(format!(
            "{field} must start with an ASCII letter or digit"
        ))
        .into());
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '-')) {
        return Err(ValidationError::new(format!(
            "{field} may only contain ASCII letters, digits, '.', '_', ':' and '-'"
        ))
        .into());
    }
    Ok(())
}

/// One requested change to a Project's entities, applied atomically with the
/// rest of its [`Project::save`](crate::Project::save) batch.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum EntityChange {
    /// Creates the entity, or replaces its current content.
    Put {
        /// Which entity.
        key: EntityKey,
        /// The owning subsystem's schema version for `data`.
        schema_version: u32,
        /// The owner-defined content. Opaque to the Project System.
        data: serde_json::Value,
    },
    /// Removes the entity. The Documents it occupied remain in earlier
    /// Snapshots (history is never rewritten, CORE-INVARIANT-015).
    Remove(EntityKey),
}

/// A committed entity read back from a Project.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EntityRecord {
    /// Which entity.
    pub key: EntityKey,
    /// The schema version the owner committed it with.
    pub schema_version: u32,
    /// The owner-defined content.
    pub data: serde_json::Value,
}

/// The payload every Project Document carries.
///
/// `deny_unknown_fields` keeps the envelope strict: anything else in a
/// Document's payload means it is not a Project entity (or is hostile).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EntityEnvelope {
    pub(crate) kind: String,
    pub(crate) entity_id: String,
    pub(crate) data: serde_json::Value,
}

impl EntityEnvelope {
    pub(crate) fn wrap(key: &EntityKey, data: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "kind": key.kind(),
            "entity_id": key.id(),
            "data": data,
        })
    }

    /// Parses and validates a Document payload. The `Err` is a redacted,
    /// human-readable reason suitable for an integrity report.
    pub(crate) fn unwrap(
        payload: serde_json::Value,
    ) -> Result<(EntityKey, serde_json::Value), String> {
        let envelope: Self = serde_json::from_value(payload)
            .map_err(|e| format!("payload is not a Project entity envelope: {e}"))?;
        let key = EntityKey::new(envelope.kind, envelope.entity_id)
            .map_err(|e| format!("entity key is invalid: {e}"))?;
        Ok((key, envelope.data))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn valid_keys_are_accepted_and_displayed() {
        let key = EntityKey::new("workflow", "0193a8b4-7c1e.v2:final_1").unwrap();
        assert_eq!(key.kind(), "workflow");
        assert_eq!(key.id(), "0193a8b4-7c1e.v2:final_1");
        assert_eq!(key.to_string(), "workflow/0193a8b4-7c1e.v2:final_1");
    }

    #[test]
    fn reserved_manifest_key_satisfies_the_validation_rules() {
        // If someone edits the reserved constants into something `new`
        // would reject, manifest keys would stop round-tripping.
        let validated = EntityKey::new(MANIFEST_KIND, MANIFEST_ENTITY_ID).unwrap();
        assert_eq!(validated, EntityKey::manifest());
    }

    #[test]
    fn invalid_key_components_are_rejected() {
        let too_long = "a".repeat(MAX_KEY_COMPONENT_LEN + 1);
        let at_limit = "a".repeat(MAX_KEY_COMPONENT_LEN);
        for bad in [
            "",
            "-leading-dash",
            ".hidden",
            "has space",
            "has/slash",
            "has\\backslash",
            "nul\0byte",
            "tab\t",
            "новый",
            too_long.as_str(),
        ] {
            assert!(EntityKey::new(bad, "ok").is_err(), "kind {bad:?} accepted");
            assert!(EntityKey::new("ok", bad).is_err(), "id {bad:?} accepted");
        }
        assert!(EntityKey::new(at_limit.as_str(), "ok").is_ok());
    }

    #[test]
    fn envelope_round_trips_and_rejects_foreign_payloads() {
        let key = EntityKey::new("workflow", "w1").unwrap();
        let wrapped = EntityEnvelope::wrap(&key, serde_json::json!({"nodes": 3}));
        let (back_key, data) = EntityEnvelope::unwrap(wrapped).unwrap();
        assert_eq!(back_key, key);
        assert_eq!(data, serde_json::json!({"nodes": 3}));

        // Not an envelope at all.
        assert!(EntityEnvelope::unwrap(serde_json::json!({"n": 1})).is_err());
        // Extra field => not a Project entity.
        assert!(EntityEnvelope::unwrap(
            serde_json::json!({"kind": "a", "entity_id": "b", "data": 1, "extra": 2})
        )
        .is_err());
        // Well-formed shape but invalid key.
        assert!(EntityEnvelope::unwrap(
            serde_json::json!({"kind": "../x", "entity_id": "b", "data": 1})
        )
        .is_err());
    }
}
