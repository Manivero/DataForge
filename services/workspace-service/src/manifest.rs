//! The Workspace manifest: identity, project list, and the shutdown marker.
//!
//! This is the Workspace State Document of `docs/12_PROJECT_SYSTEM.md` §4.4,
//! stored as a Core *sealed* file (schema version + BLAKE3 digest, published
//! atomically — see `dataforge_storage::sealed`). It holds only what the
//! Workspace Manager owns and understands. Interface state (layout, tabs,
//! viewers…) is *not* in here: that belongs to the UI layer and lives in
//! named, independently checkpointed sections (see [`crate::section`]).
//!
//! # Crash detection
//!
//! `docs/02_ARCHITECTURE.md` §39 detects a crashed previous run "by the
//! absence of a marker of orderly shutdown in the Workspace State". That
//! marker is [`ShutdownState`]: opening a Workspace records
//! `InProgress { session }`; closing it records `Clean`. Finding `InProgress`
//! at open therefore means the previous session never closed.

use dataforge_common::UtcTimestamp;
use serde::{Deserialize, Serialize};

use crate::project_ref::ProjectRef;

dataforge_common::define_instance_id!(
    /// Identifies a Workspace (`docs/12_PROJECT_SYSTEM.md` §4.4
    /// `workspace_id`). Persisted in its manifest; stable for its lifetime.
    WorkspaceId
);

dataforge_common::define_instance_id!(
    /// Identifies one Session — one open→close period of a Workspace
    /// (PRJ-LAW-028: it ties together everything done in that period).
    SessionId
);

/// The `format` string identifying a DataForge Workspace manifest.
pub const WORKSPACE_FORMAT: &str = "dataforge-workspace";

/// The manifest schema version this build writes and understands. A newer one
/// is refused with an explainable `Compatibility` error rather than misread.
pub const MANIFEST_SCHEMA_VERSION: u32 = 1;

/// Whether the last session ended in an orderly way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub(crate) enum ShutdownState {
    /// The last session called `close`.
    Clean,
    /// A session opened the Workspace and has not (yet) closed it.
    InProgress {
        session_id: SessionId,
        started_at: UtcTimestamp,
    },
}

/// `deny_unknown_fields`: a field added by a later build must come with a
/// [`MANIFEST_SCHEMA_VERSION`] bump, so older builds refuse explainably
/// instead of silently dropping what they don't understand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkspaceManifest {
    pub(crate) format: String,
    pub(crate) workspace_id: WorkspaceId,
    pub(crate) created_at: UtcTimestamp,
    pub(crate) projects: Vec<ProjectRef>,
    pub(crate) shutdown: ShutdownState,
}

/// How the session *before* this one ended.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PreviousSession {
    /// This Workspace was just created; there was no previous session.
    FirstRun,
    /// The previous session closed the Workspace in an orderly way.
    Clean,
    /// The previous session never closed — the application was killed, lost
    /// power, or crashed. The restored session state is whatever it last
    /// checkpointed.
    Crashed {
        /// The session that did not close.
        session_id: SessionId,
        /// When it began.
        started_at: UtcTimestamp,
    },
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn sample(shutdown: ShutdownState) -> WorkspaceManifest {
        WorkspaceManifest {
            format: WORKSPACE_FORMAT.to_owned(),
            workspace_id: WorkspaceId::new(),
            created_at: UtcTimestamp::now(),
            projects: vec![ProjectRef::new("a/p").unwrap()],
            shutdown,
        }
    }

    #[test]
    fn manifest_round_trips_in_both_shutdown_states() {
        for shutdown in [
            ShutdownState::Clean,
            ShutdownState::InProgress {
                session_id: SessionId::new(),
                started_at: UtcTimestamp::now(),
            },
        ] {
            let m = sample(shutdown);
            let v = serde_json::to_value(&m).unwrap();
            assert_eq!(serde_json::from_value::<WorkspaceManifest>(v).unwrap(), m);
        }
    }

    #[test]
    fn shutdown_state_has_a_stable_readable_shape() {
        let v = serde_json::to_value(sample(ShutdownState::Clean)).unwrap();
        assert_eq!(v["shutdown"], serde_json::json!({"state": "clean"}));
        let v = serde_json::to_value(sample(ShutdownState::InProgress {
            session_id: SessionId::new(),
            started_at: UtcTimestamp::now(),
        }))
        .unwrap();
        assert_eq!(v["shutdown"]["state"], "in-progress");
    }

    #[test]
    fn unknown_fields_and_hostile_project_refs_are_refused() {
        let mut v = serde_json::to_value(sample(ShutdownState::Clean)).unwrap();
        v["from_the_future"] = serde_json::json!(1);
        assert!(serde_json::from_value::<WorkspaceManifest>(v).is_err());

        let mut v = serde_json::to_value(sample(ShutdownState::Clean)).unwrap();
        v["projects"] = serde_json::json!(["/etc/passwd"]);
        assert!(serde_json::from_value::<WorkspaceManifest>(v).is_err());
    }
}
