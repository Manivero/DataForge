//! Persisted Snapshot records.

use dataforge_common::UtcTimestamp;
use dataforge_data_model::{DocumentId, SnapshotId};

/// An immutable, content-addressed root referencing a consistent set of
/// Documents and an optional parent Snapshot (`docs/05_CORE_ENGINE.md`
/// §2.3).
///
/// **Scope note (this milestone):** [`LocalDocumentStore`](crate::LocalDocumentStore)
/// currently produces exactly one `document_ids` entry per commit — see
/// `TECH_DEBT.md` TECH-DEBT-007. Atomic multi-Document commits are deferred
/// to whichever higher-level component first needs them (likely Project
/// System, Milestone 6).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SnapshotRecord {
    /// This Snapshot's own identity.
    pub id: SnapshotId,
    /// The Snapshot this one extends, if any. Always set to whatever the
    /// caller's HEAD was *before* this Snapshot was created, so parent
    /// references form an acyclic chain (CORE-INVARIANT-012) by
    /// construction.
    pub parent: Option<SnapshotId>,
    /// The Documents this Snapshot references.
    pub document_ids: Vec<DocumentId>,
    /// When this Snapshot was created.
    pub created_at: UtcTimestamp,
}
