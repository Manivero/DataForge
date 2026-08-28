//! `dataforge-command-log` — the append-only, two-phase Command Log
//! primitive.
//!
//! Implements the low-level durability mechanism behind
//! `docs/05_CORE_ENGINE.md` §4 step 4 and `docs/08_PLATFORM_GOVERNANCE.md`
//! §4.1. Deliberately domain-agnostic — `CommandLogEntry::intent` is opaque
//! JSON; the richer `CommandIntent` taxonomy from `docs/12_PROJECT_SYSTEM.md`
//! §6.1 is layered on top by the Application Layer (Milestone 6).

#![deny(dead_code)]
#![warn(missing_docs)]
#![warn(unused_imports)]

mod entry;
mod file_log;

pub use entry::CommandLogEntry;
pub use file_log::{CommandLog, FileCommandLog};
