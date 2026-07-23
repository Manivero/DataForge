//! `dataforge-data-model` — the Core Layer's canonical data model.
//!
//! Implements the schema/type half of `docs/05_CORE_ENGINE.md`: the
//! [`DataType`] system, [`DataSliceMetadata`], Core Layer entity ids, and
//! the [`CoreError`] hierarchy. Per `docs/02_ARCHITECTURE.md` §5, this crate
//! has no dependency on any Engine, Service, Application, or UI Layer crate,
//! and no network/filesystem/UI-framework dependency — only
//! [`dataforge_common`] and pure value-type crates (`serde`, `thiserror`,
//! `uuid`).
//!
//! # What's deliberately *not* here yet
//! - Live byte payloads / `ContentStore`/`DocumentStore` (→ `core/storage`,
//!   Milestone 3).
//! - `DerivationRecord` / the provenance DAG (→ blocked on `OperationId`,
//!   see `TECH_DEBT.md` TECH-DEBT-002).
//! - Canonical (digest-safe) serialization (→ `TECH_DEBT.md` TECH-DEBT-001).

#![deny(dead_code)]
#![warn(missing_docs)]
#![warn(unused_imports)]

mod data_slice;
mod data_type;
pub mod error;

pub use data_slice::{DataSliceId, DataSliceMetadata, DocumentId, ProvenanceSource, SnapshotId};
pub use data_type::{
    AudioFormat, ColumnDescriptor, CsvDialect, CustomTypeId, DataType, ImageFormat, TableSchema,
    TextEncoding,
};
pub use error::CoreError;
