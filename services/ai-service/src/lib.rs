//! `dataforge-ai-service` — Service Layer facade over the AI Engine; the only caller of AIEngine allowed to touch the Command Bus.
//!
//! **Status: not yet implemented.** This crate is declared now so the
//! workspace's dependency graph matches the target architecture
//! (`docs/02_ARCHITECTURE.md` §32) from the start, per the Foundation
//! milestone. See `docs/02_ARCHITECTURE.md §8, docs/10_AI_SYSTEM.md AI-INVARIANT-039`.
//!
//! Planned for milestone **M011** — see `PROJECT_STATE.md` at the
//! workspace root for current status and dependency order.

#![deny(dead_code)]
#![warn(unused_imports)]
