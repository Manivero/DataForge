//! What a Workspace can tell the user after a crash (`docs/02_ARCHITECTURE.md`
//! §39: "show a summary of what was restored before the user continues").

use dataforge_workspace_service::{
    PreviousSession, ProjectRef, RestoreIssue, SessionId, Workspace,
};

use crate::WorkspaceHandle;

/// A section of interface state that was restored when the Workspace opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveredSection {
    /// The section's name.
    pub name: String,
    /// `true` if the crashed session itself had checkpointed it, so it is as
    /// fresh as the crash allowed; `false` if it dates from an earlier session
    /// and the crashed session never got to update it.
    pub from_crashed_session: bool,
}

/// The Workspace-level account of a crash.
///
/// This covers the *Workspace* only. What happened inside each Project — which
/// Commands were replayed, whether anything is damaged — is reported by that
/// Project when it is opened (`Project::integrity`), not computed here for
/// every Project up front.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoverySummary {
    /// The session that never closed.
    pub crashed_session: SessionId,
    /// The interface state that was restored, ordered by name.
    pub sections: Vec<RecoveredSection>,
    /// State that could not be restored.
    pub issues: Vec<RestoreIssue>,
    /// The Projects the Workspace references, to be reopened.
    pub projects: Vec<ProjectRef>,
}

impl WorkspaceHandle {
    /// A summary of how the previous session ended, or `None` if it ended
    /// cleanly or this Workspace is new.
    ///
    /// It describes the Workspace as it is *now*, so ask for it straight after
    /// opening, before the user starts changing things.
    pub async fn recovery_summary(&self) -> Option<RecoverySummary> {
        summarize(&*self.read().await)
    }
}

fn summarize(workspace: &Workspace) -> Option<RecoverySummary> {
    let PreviousSession::Crashed { session_id, .. } = workspace.previous_session() else {
        return None;
    };
    let mut sections: Vec<RecoveredSection> = workspace
        .sections()
        .map(|(name, record)| RecoveredSection {
            name: name.to_owned(),
            from_crashed_session: record.session_id == *session_id,
        })
        .collect();
    sections.sort_by(|a, b| a.name.cmp(&b.name));
    Some(RecoverySummary {
        crashed_session: *session_id,
        sections,
        issues: workspace.restore_issues().to_vec(),
        projects: workspace.projects().to_vec(),
    })
}
