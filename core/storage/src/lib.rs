//! `dataforge-storage` — content-addressed, write-ahead-committed storage.
//!
//! Implements the persistence half of `docs/05_CORE_ENGINE.md`: a
//! [`ContentStore`] for immutable, deduplicating byte-blob storage, and a
//! [`DocumentStore`] for schema-versioned, digest-verified, Snapshot-chained
//! structured entities, committed through the full write-ahead protocol
//! (`docs/05_CORE_ENGINE.md` §4 / `docs/08_PLATFORM_GOVERNANCE.md` §4.1).
//!
//! # What's deliberately *not* here yet
//! - Streaming `stage()` (TECH_DEBT.md TECH-DEBT-006).
//! - Multi-Document atomic commits (TECH_DEBT.md TECH-DEBT-007).
//! - Per-Project lineage isolation (Project System, Milestone 6).

#![deny(dead_code)]
#![warn(missing_docs)]
#![warn(unused_imports)]

mod byte_view;
mod content_store;
mod document_store;
mod io_util;
pub mod sealed;
mod snapshot;

pub use byte_view::{ByteRange, ByteView};
pub use content_store::{ContentStore, DataSliceRef, LocalContentStore, StagedSlice};
pub use document_store::{
    CommitReceipt, DocumentStore, LocalDocumentStore, SnapshotCommit, SnapshotContents,
    StagedDocument, VerifiedDocument,
};
pub use snapshot::SnapshotRecord;
