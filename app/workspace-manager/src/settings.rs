//! The bridge between the Settings System's *Workspace layer* and the
//! Workspace's persisted settings document.
//!
//! The Settings System owns what a layer means; the Workspace owns where a
//! document lives. Neither knows the other, so the Application layer connects
//! them (`SettingsLayer` documents this hand-off).

use dataforge_settings::SettingsLayer;
use dataforge_workspace_service::SettingsDocument;

use crate::{WorkspaceHandle, WorkspaceManagerError};

/// The schema version this build writes, and the only one it reads, for the
/// persisted Workspace settings layer.
pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

impl WorkspaceHandle {
    /// Loads this Workspace's settings layer. A Workspace with no saved
    /// settings yields an empty layer, which is the normal state of a new one.
    ///
    /// The caller installs the result with
    /// `SettingsResolver::load_workspace_layer`. On error nothing has been
    /// changed and the stored document is left as found — a damaged layer is
    /// reported, never silently repaired or discarded.
    ///
    /// # Errors
    /// [`WorkspaceManagerError::SettingsSchemaUnsupported`] if the document was
    /// written by a different schema; [`WorkspaceManagerError::Workspace`] if it
    /// fails its integrity check, cannot be read, or is not a valid layer.
    pub async fn load_settings_layer(&self) -> Result<SettingsLayer, WorkspaceManagerError> {
        let workspace = self.read().await;
        match workspace.load_settings().await? {
            None => Ok(SettingsLayer::empty()),
            Some(document) => layer_from_document(&document),
        }
    }

    /// Persists `layer` as this Workspace's settings, atomically. A failed save
    /// leaves the previously saved settings intact.
    ///
    /// Pass `resolver.workspace_layer()` to persist what a resolver holds.
    ///
    /// # Errors
    /// [`WorkspaceManagerError::Workspace`] if the document cannot be written.
    pub async fn save_settings_layer(
        &self,
        layer: &SettingsLayer,
    ) -> Result<(), WorkspaceManagerError> {
        // Saving only reads the Workspace (the document is a file beside it),
        // so concurrent readers are not blocked.
        let workspace = self.read().await;
        workspace
            .save_settings(SETTINGS_SCHEMA_VERSION, layer_to_value(layer))
            .await?;
        Ok(())
    }
}

/// The layer as a JSON object of its overrides. Infallible: it reads the
/// layer's entries directly rather than round-tripping through bytes.
fn layer_to_value(layer: &SettingsLayer) -> serde_json::Value {
    serde_json::Value::Object(
        layer
            .keys()
            .filter_map(|key| layer.get(key).map(|value| (key.to_owned(), value.clone())))
            .collect(),
    )
}

fn layer_from_document(
    document: &SettingsDocument,
) -> Result<SettingsLayer, WorkspaceManagerError> {
    if document.schema_version != SETTINGS_SCHEMA_VERSION {
        return Err(WorkspaceManagerError::SettingsSchemaUnsupported {
            supported: SETTINGS_SCHEMA_VERSION,
            found: document.schema_version,
        });
    }
    // `from_bytes` owns the validation of a layer (shape, key rules). `Display`
    // on a `Value` cannot fail, unlike `to_vec`.
    Ok(SettingsLayer::from_bytes(
        document.value.to_string().as_bytes(),
    )?)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use dataforge_workspace_service::WorkspaceService;
    use serde_json::json;

    /// A real settings document, obtained the way production code does:
    /// saved through a Workspace and loaded back. (The type is
    /// `#[non_exhaustive]`, so it cannot be built by hand.)
    async fn document(schema_version: u32, value: serde_json::Value) -> SettingsDocument {
        let tmp = tempfile::tempdir().unwrap();
        let workspace = WorkspaceService::new()
            .create(tmp.path().join("ws"))
            .await
            .unwrap();
        workspace
            .save_settings(schema_version, value)
            .await
            .unwrap();
        workspace.load_settings().await.unwrap().unwrap()
    }

    #[tokio::test]
    async fn layer_value_round_trips() {
        let mut layer = SettingsLayer::empty();
        layer.set("editor.tab_size", json!(4));
        layer.set("ui.theme", json!("dark"));
        let doc = document(SETTINGS_SCHEMA_VERSION, layer_to_value(&layer)).await;
        assert_eq!(layer_from_document(&doc).unwrap(), layer);
    }

    #[test]
    fn empty_layer_is_an_empty_object() {
        assert_eq!(layer_to_value(&SettingsLayer::empty()), json!({}));
    }

    #[test]
    fn layer_value_carries_every_entry_under_its_own_key() {
        let mut layer = SettingsLayer::empty();
        layer.set("a.one", json!(1));
        layer.set("b.two", json!([2]));
        assert_eq!(layer_to_value(&layer), json!({"a.one": 1, "b.two": [2]}));
    }

    #[tokio::test]
    async fn other_schema_versions_are_refused_not_guessed_at() {
        for found in [0, SETTINGS_SCHEMA_VERSION + 1, u32::MAX] {
            let err = layer_from_document(&document(found, json!({})).await).unwrap_err();
            assert!(
                matches!(
                    err,
                    WorkspaceManagerError::SettingsSchemaUnsupported { supported, found: f }
                        if supported == SETTINGS_SCHEMA_VERSION && f == found
                ),
                "{err:?}"
            );
        }
    }

    #[tokio::test]
    async fn a_value_that_is_not_a_layer_is_a_workspace_error() {
        for bad in [json!([1, 2]), json!("text"), json!(7), json!(null)] {
            let doc = document(SETTINGS_SCHEMA_VERSION, bad).await;
            let err = layer_from_document(&doc).unwrap_err();
            assert!(
                matches!(err, WorkspaceManagerError::Workspace(_)),
                "{err:?}"
            );
        }
    }
}
