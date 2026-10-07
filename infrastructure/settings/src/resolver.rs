//! Resolving one effective value across the Default < Global < Workspace
//! hierarchy, and validating writes against declared settings.

use crate::declaration::SettingDeclaration;
use crate::layer::SettingsLayer;
use dataforge_data_model::error::ValidationError;
use dataforge_data_model::CoreError;
use std::collections::BTreeMap;

/// Which persisted layer a write targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetScope {
    /// The Global layer (applies to every Workspace).
    Global,
    /// The currently active Workspace's layer. Writing here with no active
    /// Workspace layer set is an error (see [`SettingsResolver::set`]).
    Workspace,
}

/// Why a persisted override was ignored in favor of falling back to a
/// lower-priority value (ultimately the Default, if nothing else applies).
/// `docs/02_ARCHITECTURE.md` §22 requires this rollback to be reported, not
/// silent (RULE-003) — [`SettingsResolver::resolve`] returns these as data;
/// routing them into the Logging System is the caller's job, since
/// Infrastructure components do not depend on each other
/// (`docs/02_ARCHITECTURE.md` PRINCIPLE-008).
#[derive(Debug, Clone, PartialEq)]
pub struct RolledBackOverride {
    /// The setting key whose override was rejected.
    pub key: String,
    /// Which layer held the rejected value.
    pub scope: TargetScope,
    /// The value that failed validation.
    pub invalid_value: serde_json::Value,
}

/// The outcome of resolving one setting: its effective value, and any
/// higher-priority overrides that were rejected and rolled back on the way
/// to it.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedSetting {
    /// The value that applies, after validation.
    pub value: serde_json::Value,
    /// Which layer `value` actually came from (`None` means the Default).
    pub source: Option<TargetScope>,
    /// Overrides that were found but rejected as invalid, highest-priority first.
    pub rolled_back: Vec<RolledBackOverride>,
}

/// Resolves settings across the Default < Global < Workspace hierarchy
/// (`docs/02_ARCHITECTURE.md` §22) and validates writes against declared
/// settings. Holds no I/O of its own — see [`SettingsLayer`]'s doc comment
/// for how persistence connects to this at the wiring layer.
#[derive(Default)]
pub struct SettingsResolver {
    declarations: BTreeMap<String, SettingDeclaration>,
    global: SettingsLayer,
    workspace: Option<SettingsLayer>,
}

impl SettingsResolver {
    /// A resolver with no declared settings and no persisted layers loaded
    /// (every `resolve()` would return the Default, once something is
    /// declared).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Declares a setting. Declaring the same key twice replaces the
    /// earlier declaration — callers own their own key-namespace
    /// discipline (there is no cross-process registry to conflict with;
    /// mirrors `dataforge_command_bus::CommandBus::register_handler`).
    pub fn declare(&mut self, declaration: SettingDeclaration) {
        self.declarations
            .insert(declaration.key.clone(), declaration);
    }

    /// Installs (replacing whatever was there) the Global layer, typically
    /// just loaded via [`SettingsLayer::from_bytes`] from its backing
    /// `Document`.
    pub fn load_global_layer(&mut self, layer: SettingsLayer) {
        self.global = layer;
    }

    /// Installs the active Workspace's layer. Call this when a Workspace
    /// is opened; call [`Self::clear_workspace_layer`] when it closes —
    /// this resolver has no notion of *which* Workspace it is (that
    /// identity lives wherever the caller loaded the layer's bytes from),
    /// only that "a Workspace layer is currently active or it is not."
    pub fn load_workspace_layer(&mut self, layer: SettingsLayer) {
        self.workspace = Some(layer);
    }

    /// Clears the active Workspace layer (e.g. the Workspace was closed).
    /// After this, [`Self::resolve`] falls back to Global/Default for
    /// every key, and [`Self::set`] with [`TargetScope::Workspace`] fails
    /// until a new layer is loaded.
    pub fn clear_workspace_layer(&mut self) {
        self.workspace = None;
    }

    /// Resolves `key`'s effective value: the highest-priority layer that
    /// has a *valid* override for it, or the declared Default if none do.
    /// Invalid overrides are skipped (not applied) and reported in
    /// [`ResolvedSetting::rolled_back`], per §22's "not a silent rollback."
    ///
    /// Returns `None` if `key` was never declared — resolving an unknown
    /// key is a caller error, not a value that happens to be absent.
    #[must_use]
    pub fn resolve(&self, key: &str) -> Option<ResolvedSetting> {
        let declaration = self.declarations.get(key)?;
        let mut rolled_back = Vec::new();

        for (scope, layer) in self.layers_highest_priority_first() {
            if let Some(candidate) = layer.get(key) {
                if (self.declaration_allows(declaration, scope))
                    && (declaration.validate)(candidate)
                {
                    return Some(ResolvedSetting {
                        value: candidate.clone(),
                        source: Some(scope),
                        rolled_back,
                    });
                }
                rolled_back.push(RolledBackOverride {
                    key: key.to_string(),
                    scope,
                    invalid_value: candidate.clone(),
                });
            }
        }

        Some(ResolvedSetting {
            value: declaration.default.clone(),
            source: None,
            rolled_back,
        })
    }

    /// Validates and applies `value` as an override for `key` at `scope`.
    ///
    /// # Errors
    /// - [`CoreError::Validation`] if `key` was never declared.
    /// - [`CoreError::Validation`] if `scope` is not among the setting's
    ///   [`AllowedScopes`] (FR-027: "must not implicitly apply at another
    ///   level").
    /// - [`CoreError::Validation`] if `scope` is [`TargetScope::Workspace`]
    ///   but no Workspace layer is currently loaded.
    /// - [`CoreError::Validation`] if `value` fails the setting's declared
    ///   validator.
    pub fn set(
        &mut self,
        scope: TargetScope,
        key: &str,
        value: serde_json::Value,
    ) -> Result<(), CoreError> {
        let declaration = self.declarations.get(key).ok_or_else(|| {
            CoreError::Validation(ValidationError::new(format!("unknown setting '{key}'")))
        })?;

        if !self.declaration_allows(declaration, scope) {
            return Err(CoreError::Validation(ValidationError::new(format!(
                "setting '{key}' does not allow the {scope:?} scope"
            ))));
        }
        if !(declaration.validate)(&value) {
            return Err(CoreError::Validation(ValidationError::new(format!(
                "value for setting '{key}' failed validation"
            ))));
        }

        match scope {
            TargetScope::Global => {
                self.global.set(key, value);
            }
            TargetScope::Workspace => {
                let layer = self.workspace.as_mut().ok_or_else(|| {
                    CoreError::Validation(ValidationError::new(format!(
                        "cannot set '{key}' at Workspace scope: no Workspace layer is loaded"
                    )))
                })?;
                layer.set(key, value);
            }
        }
        Ok(())
    }

    /// A read-only view of the Global layer, for persisting it back out.
    #[must_use]
    pub fn global_layer(&self) -> &SettingsLayer {
        &self.global
    }

    /// A read-only view of the active Workspace layer, if any, for
    /// persisting it back out.
    #[must_use]
    pub fn workspace_layer(&self) -> Option<&SettingsLayer> {
        self.workspace.as_ref()
    }

    fn declaration_allows(&self, declaration: &SettingDeclaration, scope: TargetScope) -> bool {
        match scope {
            TargetScope::Global => declaration.allowed_scopes.allows_global(),
            TargetScope::Workspace => declaration.allowed_scopes.allows_workspace(),
        }
    }

    /// Iterates the persisted layers from highest to lowest priority:
    /// Workspace (if active) before Global. The Default tier is not a
    /// [`SettingsLayer`] at all (it lives on the [`SettingDeclaration`]
    /// itself), so it is handled separately by [`Self::resolve`]'s
    /// fallthrough rather than appearing in this list.
    fn layers_highest_priority_first(&self) -> Vec<(TargetScope, &SettingsLayer)> {
        let mut layers = Vec::with_capacity(2);
        if let Some(workspace) = &self.workspace {
            layers.push((TargetScope::Workspace, workspace));
        }
        layers.push((TargetScope::Global, &self.global));
        layers
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::declaration::AllowedScopes;

    fn always_valid(_: &serde_json::Value) -> bool {
        true
    }

    fn is_string(value: &serde_json::Value) -> bool {
        value.is_string()
    }

    #[test]
    fn resolving_an_undeclared_key_returns_none() {
        let resolver = SettingsResolver::new();
        assert_eq!(resolver.resolve("nope"), None);
    }

    #[test]
    fn resolving_a_declared_key_with_no_overrides_returns_the_default() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "theme.accent",
            serde_json::json!("blue"),
            always_valid,
        ));

        let resolved = resolver.resolve("theme.accent").unwrap();
        assert_eq!(resolved.value, serde_json::json!("blue"));
        assert_eq!(resolved.source, None);
        assert!(resolved.rolled_back.is_empty());
    }

    #[test]
    fn a_global_override_takes_priority_over_the_default() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "theme.accent",
            serde_json::json!("blue"),
            always_valid,
        ));
        resolver
            .set(
                TargetScope::Global,
                "theme.accent",
                serde_json::json!("teal"),
            )
            .unwrap();

        let resolved = resolver.resolve("theme.accent").unwrap();
        assert_eq!(resolved.value, serde_json::json!("teal"));
        assert_eq!(resolved.source, Some(TargetScope::Global));
    }

    #[test]
    fn a_workspace_override_takes_priority_over_global_and_default() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "theme.accent",
            serde_json::json!("blue"),
            always_valid,
        ));
        resolver
            .set(
                TargetScope::Global,
                "theme.accent",
                serde_json::json!("teal"),
            )
            .unwrap();
        resolver.load_workspace_layer(SettingsLayer::empty());
        resolver
            .set(
                TargetScope::Workspace,
                "theme.accent",
                serde_json::json!("purple"),
            )
            .unwrap();

        let resolved = resolver.resolve("theme.accent").unwrap();
        assert_eq!(resolved.value, serde_json::json!("purple"));
        assert_eq!(resolved.source, Some(TargetScope::Workspace));
    }

    #[test]
    fn clearing_the_workspace_layer_falls_back_to_global() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "k",
            serde_json::json!(1),
            always_valid,
        ));
        resolver
            .set(TargetScope::Global, "k", serde_json::json!(2))
            .unwrap();
        resolver.load_workspace_layer(SettingsLayer::empty());
        resolver
            .set(TargetScope::Workspace, "k", serde_json::json!(3))
            .unwrap();
        assert_eq!(resolver.resolve("k").unwrap().value, serde_json::json!(3));

        resolver.clear_workspace_layer();
        assert_eq!(resolver.resolve("k").unwrap().value, serde_json::json!(2));
    }

    #[test]
    fn an_invalid_override_is_rolled_back_not_silently_applied() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "name",
            serde_json::json!("default"),
            is_string,
        ));
        // Bypass `set`'s own validation to simulate a value that was valid
        // when written but has since become invalid (e.g. a schema
        // tightened across an upgrade) — exactly the scenario §22 requires
        // a non-silent rollback for.
        let mut layer = SettingsLayer::empty();
        layer.set("name", serde_json::json!(12345));
        resolver.load_global_layer(layer);

        let resolved = resolver.resolve("name").unwrap();
        assert_eq!(resolved.value, serde_json::json!("default"));
        assert_eq!(resolved.source, None);
        assert_eq!(resolved.rolled_back.len(), 1);
        assert_eq!(resolved.rolled_back[0].scope, TargetScope::Global);
        assert_eq!(
            resolved.rolled_back[0].invalid_value,
            serde_json::json!(12345)
        );
    }

    #[test]
    fn an_invalid_workspace_override_falls_back_to_a_valid_global_one() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "name",
            serde_json::json!("default"),
            is_string,
        ));
        resolver
            .set(
                TargetScope::Global,
                "name",
                serde_json::json!("global-value"),
            )
            .unwrap();

        let mut workspace_layer = SettingsLayer::empty();
        workspace_layer.set("name", serde_json::json!(999)); // invalid: not a string
        resolver.load_workspace_layer(workspace_layer);

        let resolved = resolver.resolve("name").unwrap();
        assert_eq!(resolved.value, serde_json::json!("global-value"));
        assert_eq!(resolved.source, Some(TargetScope::Global));
        assert_eq!(resolved.rolled_back.len(), 1);
        assert_eq!(resolved.rolled_back[0].scope, TargetScope::Workspace);
    }

    #[test]
    fn set_rejects_an_undeclared_key() {
        let mut resolver = SettingsResolver::new();
        let result = resolver.set(TargetScope::Global, "nope", serde_json::json!(1));
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[test]
    fn set_rejects_a_value_that_fails_the_validator() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "name",
            serde_json::json!("default"),
            is_string,
        ));
        let result = resolver.set(TargetScope::Global, "name", serde_json::json!(42));
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[test]
    fn set_at_workspace_scope_fails_closed_with_no_active_workspace() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "k",
            serde_json::json!(1),
            always_valid,
        ));
        let result = resolver.set(TargetScope::Workspace, "k", serde_json::json!(2));
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[test]
    fn a_global_only_setting_rejects_a_workspace_write() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(
            SettingDeclaration::new("telemetry.enabled", serde_json::json!(false), always_valid)
                .with_allowed_scopes(AllowedScopes::GlobalOnly),
        );
        resolver.load_workspace_layer(SettingsLayer::empty());

        let result = resolver.set(
            TargetScope::Workspace,
            "telemetry.enabled",
            serde_json::json!(true),
        );
        assert!(matches!(result, Err(CoreError::Validation(_))));
        // The Global write must still be allowed.
        resolver
            .set(
                TargetScope::Global,
                "telemetry.enabled",
                serde_json::json!(true),
            )
            .unwrap();
    }

    #[test]
    fn a_workspace_only_setting_rejects_a_global_write() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(
            SettingDeclaration::new("panel.width", serde_json::json!(280), always_valid)
                .with_allowed_scopes(AllowedScopes::WorkspaceOnly),
        );

        let result = resolver.set(TargetScope::Global, "panel.width", serde_json::json!(320));
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[test]
    fn global_and_workspace_layers_are_readable_for_persistence() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "k",
            serde_json::json!(1),
            always_valid,
        ));
        resolver
            .set(TargetScope::Global, "k", serde_json::json!(2))
            .unwrap();
        resolver.load_workspace_layer(SettingsLayer::empty());
        resolver
            .set(TargetScope::Workspace, "k", serde_json::json!(3))
            .unwrap();

        assert_eq!(
            resolver.global_layer().get("k"),
            Some(&serde_json::json!(2))
        );
        assert_eq!(
            resolver.workspace_layer().unwrap().get("k"),
            Some(&serde_json::json!(3))
        );
    }

    #[test]
    fn a_value_in_a_disallowed_scope_is_rolled_back_even_if_it_would_otherwise_validate() {
        // Simulates a value reaching a layer despite `set()`'s own scope
        // check (e.g. a raw Document edit, or a schema whose
        // `allowed_scopes` narrowed after the value was written) — the
        // read path must not trust it just because it happens to be
        // present and would pass the validator.
        let mut resolver = SettingsResolver::new();
        resolver.declare(
            SettingDeclaration::new("telemetry.enabled", serde_json::json!(false), always_valid)
                .with_allowed_scopes(AllowedScopes::GlobalOnly),
        );
        let mut workspace_layer = SettingsLayer::empty();
        workspace_layer.set("telemetry.enabled", serde_json::json!(true)); // would pass `always_valid`
        resolver.load_workspace_layer(workspace_layer);

        let resolved = resolver.resolve("telemetry.enabled").unwrap();
        assert_eq!(
            resolved.value,
            serde_json::json!(false),
            "must fall back to Default"
        );
        assert_eq!(resolved.rolled_back.len(), 1);
        assert_eq!(resolved.rolled_back[0].scope, TargetScope::Workspace);
    }

    #[test]
    fn redeclaring_a_key_replaces_the_earlier_declaration() {
        let mut resolver = SettingsResolver::new();
        resolver.declare(SettingDeclaration::new(
            "k",
            serde_json::json!("old-default"),
            always_valid,
        ));
        resolver.declare(SettingDeclaration::new(
            "k",
            serde_json::json!("new-default"),
            always_valid,
        ));
        assert_eq!(
            resolver.resolve("k").unwrap().value,
            serde_json::json!("new-default")
        );
    }
}
