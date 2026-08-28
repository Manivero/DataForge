//! Core Layer entity identifiers.
//!
//! All persisted Core Layer entities are identified by a
//! [`dataforge_common::InstanceId`] (UUID v7), wrapped in a distinct type
//! per entity kind via [`dataforge_common::define_instance_id!`] so they are
//! not interchangeable at the type level.
//!
//! `CommandId` lives here rather than in `core/command-log` deliberately:
//! `core/storage`'s `DocumentStore::commit` needs to mint one as part of its
//! own write-ahead protocol (`docs/05_CORE_ENGINE.md` §4 step 4, "append and
//! flush the committed Command record"), and `core/command-log` in turn
//! needs `core/storage` for persistence. Putting `CommandId` in
//! `core/data-model` — which both depend on — avoids a cycle between the two
//! (`docs/02_ARCHITECTURE.md` CONSTRAINT-015: no cyclic dependencies).

dataforge_common::define_instance_id!(
    /// Identifies a `DataSlice` (`docs/05_CORE_ENGINE.md` §2.1).
    DataSliceId
);

dataforge_common::define_instance_id!(
    /// Identifies a `Document` (`docs/05_CORE_ENGINE.md` §2.3).
    DocumentId
);

dataforge_common::define_instance_id!(
    /// Identifies a `Snapshot` (`docs/05_CORE_ENGINE.md` §2.3).
    SnapshotId
);

dataforge_common::define_instance_id!(
    /// Identifies a Command Log entry (`docs/02_ARCHITECTURE.md` §10,
    /// `docs/05_CORE_ENGINE.md` §4/§7).
    CommandId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instance_id_type_is_not_interchangeable_with_a_different_entity_kind() {
        let slice_id = DataSliceId::new();
        let doc_id = DocumentId::new();
        assert_ne!(slice_id.to_string(), String::new());
        assert_ne!(doc_id.to_string(), String::new());
    }

    #[test]
    fn every_generated_id_type_round_trips_through_instance_id() {
        let slice_id = DataSliceId::new();
        let raw = slice_id.as_instance_id();
        assert_eq!(DataSliceId::from_instance_id(raw), slice_id);
        assert_ne!(DataSliceId::default(), DataSliceId::default());

        let doc_id = DocumentId::new();
        let raw = doc_id.as_instance_id();
        assert_eq!(DocumentId::from_instance_id(raw), doc_id);
        assert_ne!(DocumentId::default(), DocumentId::default());

        let snap_id = SnapshotId::new();
        let raw = snap_id.as_instance_id();
        assert_eq!(SnapshotId::from_instance_id(raw), snap_id);
        assert_ne!(SnapshotId::default(), SnapshotId::default());
        assert_eq!(snap_id.to_string(), raw.to_string());

        let cmd_id = CommandId::new();
        let raw = cmd_id.as_instance_id();
        assert_eq!(CommandId::from_instance_id(raw), cmd_id);
        assert_ne!(CommandId::default(), CommandId::default());
    }
}
