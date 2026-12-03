//! # DataForge Project Service
//!
//! Project lifecycle over the Core Document/Snapshot primitives
//! (`docs/02_ARCHITECTURE.md` §8/§19, `docs/12_PROJECT_SYSTEM.md`): create,
//! open (with integrity verification), atomic multi-entity save, history.
//!
//! This crate is the *mechanism*: it knows that a Project holds entities
//! identified by an [`EntityKey`] and that saves are atomic Snapshots. It
//! does not know what a Workflow or an Annotation *is* — their owners
//! (Workflow Engine, ...) define the payloads.
//!
//! Start with [`ProjectService`]; see the [`project`] module docs for the
//! Bundle layout and model.
//!
//! Deliberately not yet here (tracked in `DECISION_LOG.md`): export/import
//! of Bundles, cross-process writer exclusion, resolution of `reference`-class
//! external dependencies.

mod entity;
mod integrity;
mod manifest;
mod project;

pub use entity::{EntityChange, EntityKey, EntityRecord, MAX_KEY_COMPONENT_LEN};
pub use integrity::{IntegrityIssue, IntegrityReport};
pub use manifest::{
    PortabilityClass, ProjectId, MANIFEST_ENTITY_ID, MANIFEST_KIND, MANIFEST_SCHEMA_VERSION,
    PROJECT_FORMAT,
};
pub use project::{Project, ProjectService, SnapshotSummary};

// Application-layer crates may depend on Services and Infrastructure, not on the
// Core Layer directly (`docs/02_ARCHITECTURE.md` §5), yet every operation here
// returns the Core's error type. Re-exporting it gives them a sanctioned way to
// *name* it. Retire this once services have their own error types (TECH-DEBT-014).
pub use dataforge_data_model::CoreError;
