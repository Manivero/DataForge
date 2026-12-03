//! Persisted Snapshot records.

use dataforge_common::UtcTimestamp;
use dataforge_data_model::{DocumentId, SnapshotId};

/// An immutable, content-addressed root referencing a consistent set of
/// Documents and an optional parent Snapshot (`docs/05_CORE_ENGINE.md`
/// §2.3).
///
/// A Snapshot may reference any number of Documents, committed atomically
/// via [`DocumentStore::commit_snapshot`](crate::DocumentStore::commit_snapshot)
/// (`docs/05_CORE_ENGINE.md` CORE-INVARIANT-024). Documents unchanged since
/// the parent Snapshot are carried over by id rather than re-committed, so
/// they are structurally shared between Snapshots. `document_ids` lists
/// carried-over Documents first, then newly committed ones.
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
