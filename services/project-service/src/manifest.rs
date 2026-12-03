//! The Project manifest: the one entity every Project Snapshot must contain,
//! carrying the Project's identity and Portability Class.
//!
//! Per `docs/12_PROJECT_SYSTEM.md` §0/§3.2 the manifest is the Bundle's root
//! Document: `id` (UUID v7), `schema_version`, portability class. It is
//! stored as an ordinary entity of reserved kind [`MANIFEST_KIND`] and
//! carried over unchanged by every later Snapshot, so a Project's identity
//! is stable for its whole life (PRJ-LAW-022).
//!
//! It does **not** list the Project's other entities. The Snapshot's own
//! membership list already is that list; duplicating it here would create a
//! second owner of one fact (Vision Law 17) and — structurally — a manifest
//! cannot name `DocumentId`s minted by the very commit that contains it.
//! See `DECISION_LOG.md` DECISION-018.

use dataforge_common::UtcTimestamp;
use serde::{Deserialize, Serialize};

dataforge_common::define_instance_id!(
    /// Identifies a Project (`docs/12_PROJECT_SYSTEM.md` PRJ-LAW-022).
    ///
    /// Owned by the Project System (`docs/02_ARCHITECTURE.md` §42), not by
    /// the Core Layer — which is why it lives here and not in
    /// `dataforge-data-model`.
    ProjectId
);

/// The reserved entity kind of the manifest. Callers may not `Put` or
/// `Remove` entities of this kind.
pub const MANIFEST_KIND: &str = "project-manifest";

/// The manifest's fixed entity id (there is exactly one per Snapshot).
pub const MANIFEST_ENTITY_ID: &str = "root";

/// The `format` string identifying a DataForge Project manifest.
pub const PROJECT_FORMAT: &str = "dataforge-project";

/// The schema version of the manifest this build writes and understands.
/// A manifest with a *newer* version is refused with an explainable
/// [`CompatibilityIssue`](dataforge_data_model::error::CompatibilityIssue)
/// rather than being misread (PRJ-LAW-029).
pub const MANIFEST_SCHEMA_VERSION: u32 = 1;

/// How self-sufficient a Project Bundle is (`docs/08_PLATFORM_GOVERNANCE.md`
/// §3.1). Only [`PortabilityClass::SelfContained`] may be called
/// "portable" (GOV-INVARIANT-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum PortabilityClass {
    /// Refers to external data by relative URI + digest; opens only after
    /// those dependencies resolve and verify.
    Reference,
    /// Contains every required DataSlice, Workflow, Snapshot and lockfile;
    /// verifiable offline.
    SelfContained,
    /// Full structure with placeholders instead of sensitive bytes; for
    /// review/templates, not claimed reproducible.
    Redacted,
}

/// The manifest's content.
///
/// `deny_unknown_fields`: a field added in a later build must come with a
/// [`MANIFEST_SCHEMA_VERSION`] bump, so older builds refuse (explainably)
/// instead of silently dropping data they don't understand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manifest {
    pub(crate) format: String,
    pub(crate) project_id: ProjectId,
    pub(crate) portability_class: PortabilityClass,
    pub(crate) created_at: UtcTimestamp,
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn manifest_round_trips() {
        let m = Manifest {
            format: PROJECT_FORMAT.to_owned(),
            project_id: ProjectId::new(),
            portability_class: PortabilityClass::SelfContained,
            created_at: UtcTimestamp::now(),
        };
        let v = serde_json::to_value(&m).unwrap();
        assert_eq!(v["portability_class"], "self-contained");
        let back: Manifest = serde_json::from_value(v).unwrap();
        assert_eq!(back, m);
    }

    #[test]
    fn unknown_manifest_fields_are_refused_not_dropped() {
        let m = Manifest {
            format: PROJECT_FORMAT.to_owned(),
            project_id: ProjectId::new(),
            portability_class: PortabilityClass::Reference,
            created_at: UtcTimestamp::now(),
        };
        let mut v = serde_json::to_value(&m).unwrap();
        v["from_the_future"] = serde_json::json!(true);
        assert!(serde_json::from_value::<Manifest>(v).is_err());
    }

    #[test]
    fn unknown_portability_class_is_refused() {
        let v = serde_json::json!({
            "format": PROJECT_FORMAT,
            "project_id": ProjectId::new(),
            "portability_class": "portable-ish",
            "created_at": UtcTimestamp::now(),
        });
        assert!(serde_json::from_value::<Manifest>(v).is_err());
    }
}
