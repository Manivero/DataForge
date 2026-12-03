//! # DataForge Workspace Service
//!
//! Workspace lifecycle (`docs/02_ARCHITECTURE.md` §20, `docs/12_PROJECT_SYSTEM.md`
//! §4): a Workspace's identity, its list of Projects (as portable relative
//! paths), checkpointed interface state, and crash detection.
//!
//! This crate is the *mechanism*. It persists what the Workspace Manager owns
//! (identity, project references, the shutdown marker) and provides named,
//! independently checkpointed *sections* for interface state it does not
//! interpret — the UI layer defines what `"layout"` or `"tabs"` contain.
//! Opening and verifying the Projects themselves is `ProjectService`'s job;
//! the two services deliberately do not depend on each other.
//!
//! Start with [`WorkspaceService`]; see the [`workspace`] module docs for the
//! layout, the session lifecycle, and what "dropped without closing" means.
//!
//! Deliberately not yet here (tracked in `DECISION_LOG.md`): persistence of the
//! Workspace-scoped settings layer (wired by the Kernel, M006d), cross-process
//! exclusion, Workspace Templates.

mod manifest;
mod project_ref;
mod section;
mod workspace;

pub use manifest::{
    PreviousSession, SessionId, WorkspaceId, MANIFEST_SCHEMA_VERSION, WORKSPACE_FORMAT,
};
pub use project_ref::{ProjectRef, MAX_PROJECT_REF_LEN};
pub use section::{RestoreIssue, SectionRecord, MAX_SECTION_NAME_LEN};
pub use workspace::{SettingsDocument, Workspace, WorkspaceService};

// Application-layer crates may depend on Services and Infrastructure, not on the
// Core Layer directly (`docs/02_ARCHITECTURE.md` §5), yet every operation here
// returns the Core's error type. Re-exporting it gives them a sanctioned way to
// *name* it. Retire this once services have their own error types (TECH-DEBT-014).
pub use dataforge_data_model::CoreError;
