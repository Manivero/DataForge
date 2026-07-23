//! `dataforge-common` — cross-cutting value types with **zero domain logic**.
//!
//! Per `docs/02_ARCHITECTURE.md` §32, `common/` may be depended on by any
//! layer but MUST NOT itself depend on any layer, and carries no business
//! logic ("Общие утилиты без доменной логики (без права на бизнес-логику)").
//! If a type here ever needs to know about `DataType`, `Operation`, or any
//! other domain concept, it has outgrown this crate and belongs in
//! `core/data-model` or higher.
//!
//! # What's here
//! - [`InstanceId`] — UUID v7 identifier for a persisted Core Layer entity
//!   (`docs/05_CORE_ENGINE.md` CORE-LAW-023), plus [`define_instance_id!`]
//!   to mint distinct, non-interchangeable typed wrappers over it.
//! - [`CapabilityId`] — UUID v5 identifier for a *capability* (Operation,
//!   custom `DataType`, Plugin), deliberately time-**un**ordered and
//!   deterministic across machines (`docs/06_OPERATION_ENGINE.md` §3.5).
//! - [`ContentDigest`] — BLAKE3 content digest over exact canonical bytes
//!   (`docs/05_CORE_ENGINE.md` §2.1).
//! - [`UtcTimestamp`] — UTC-only timestamp (`docs/12_PROJECT_SYSTEM.md`
//!   PRJ-LAW-042: "All timestamps — UTC (ISO-8601)").

#![deny(dead_code)]
#![warn(missing_docs)]
#![warn(unused_imports)]

mod digest;
mod id;
mod time;

pub use digest::ContentDigest;
pub use id::{CapabilityId, InstanceId};
pub use time::UtcTimestamp;
