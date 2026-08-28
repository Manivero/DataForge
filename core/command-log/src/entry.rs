//! The public shape of a committed Command Log entry.

use dataforge_common::UtcTimestamp;
use dataforge_data_model::{CommandId, SnapshotId};

/// One fully-committed entry from the Command Log, in the order it was
/// durably recorded.
///
/// Deliberately narrower than the rich `CommandLogRecord` in
/// `docs/12_PROJECT_SYSTEM.md` §6.1 — that's an Application Layer concept
/// (Milestone 6) layered on top of this crate's domain-agnostic primitive.
/// `intent` here is opaque (`serde_json::Value`) so this crate never needs
/// to know what a Workflow or a Project is.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommandLogEntry {
    /// This entry's unique, stable identifier.
    pub command_id: CommandId,
    /// Strictly monotonic, gap-free within one log (CORE-INVARIANT-003).
    pub sequence_number: u64,
    /// When this entry was prepared (not when it was marked committed).
    pub timestamp: UtcTimestamp,
    /// Caller-defined, opaque intent payload.
    pub intent: serde_json::Value,
    /// The Snapshot lineage this entry's caller expected to build on.
    pub expected_parent: Option<SnapshotId>,
}
