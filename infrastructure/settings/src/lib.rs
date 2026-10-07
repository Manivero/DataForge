//! `dataforge-settings` — Settings System: Default < Global < Workspace
//! scope resolution.
//!
//! Implements `docs/02_ARCHITECTURE.md` §22:
//!
//! - **Three-tier scope**: Default (hard-coded, [`SettingDeclaration`]) <
//!   Global ([`SettingsLayer`], applies to every Workspace) < Workspace
//!   ([`SettingsLayer`], overrides Global for the currently active
//!   Workspace only). There is deliberately no Project-level scope — the
//!   doc is explicit that no Functional Requirement justifies one.
//! - **Non-silent validation.** [`SettingsResolver::resolve`] never applies
//!   an invalid override; it falls back toward Default and reports what it
//!   skipped via [`ResolvedSetting::rolled_back`], rather than silently
//!   substituting (`docs/01_PRODUCT_BIBLE.md` RULE-003).
//! - **Scope enforcement**, not just documentation: a setting declared
//!   [`AllowedScopes::GlobalOnly`]/[`AllowedScopes::WorkspaceOnly`] cannot
//!   be written — or even silently *read* — at the other scope
//!   (`docs/01_PRODUCT_BIBLE.md` FR-027).
//!
//! # What this crate deliberately does not do
//!
//! - **No concrete settings schema.** No specific setting keys (accent
//!   color, keyboard shortcuts, telemetry opt-in, ...) are declared here —
//!   those are scattered across `03_UI_UX_GUIDE.md`, `04_DESIGN_SYSTEM.md`,
//!   and others, and belong to whichever subsystem owns each one. This
//!   crate is the generic *mechanism*.
//! - **No I/O.** [`SettingsLayer::to_bytes`]/[`SettingsLayer::from_bytes`]
//!   are the serialization half of "stored the same way as any other
//!   `Document`" (`docs/02_ARCHITECTURE.md` §22); connecting those bytes to
//!   an actual `dataforge_storage::DocumentStore` is Application Kernel
//!   wiring (Milestone 6) — the same division of responsibility
//!   `dataforge-command-bus` already uses for its `CommandLog` (see
//!   `DECISION_LOG.md` DECISION-011).
//! - **No migration.** `docs/02_ARCHITECTURE.md` §22 says schema migration
//!   reuses the Update System's (§38) single migration function — that
//!   system does not exist yet, so there is nothing to wire up.
//! - **No cross-Infrastructure dependency.** Rolled-back overrides are
//!   returned as data, not logged directly: `docs/02_ARCHITECTURE.md`
//!   PRINCIPLE-008 keeps Infrastructure components (this crate,
//!   `dataforge-logging`, `dataforge-event-bus`, `dataforge-command-bus`)
//!   from depending on each other.

#![deny(dead_code)]
#![warn(missing_docs)]
#![warn(unused_imports)]

mod declaration;
mod layer;
mod resolver;

pub use declaration::{AllowedScopes, SettingDeclaration, Validator};
pub use layer::SettingsLayer;
pub use resolver::{ResolvedSetting, RolledBackOverride, SettingsResolver, TargetScope};
