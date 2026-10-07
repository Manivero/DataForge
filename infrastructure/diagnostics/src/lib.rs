//! `dataforge-diagnostics` — health checks, performance/memory profiling,
//! and redacted crash reports.
//!
//! Implements `docs/02_ARCHITECTURE.md` §24 (Diagnostics):
//!
//! - **Health checks** ([`HealthRegistry`]): a generic registry of
//!   [`HealthCheck`] probes (Engine heartbeats, Plugin Host IPC pings,
//!   Storage checksum scans — none of which exist yet to register
//!   themselves), run on demand and aggregated into an overall
//!   [`HealthStatus`]. Reporting only: *acting* on an unhealthy component
//!   (§24's "a hung Plugin Host Process is force-terminated and marked
//!   Faulted") belongs to whichever component owns that resource.
//! - **Performance/memory profiling** ([`MetricsRegistry`]): named
//!   [`Counter`]s, [`Gauge`]s, and [`LatencyRecorder`]s with p50/p95/p99
//!   percentile queries. Synchronous by design, usable from any hot path.
//!   Nothing here leaves the process — `docs/02_ARCHITECTURE.md` §24 keeps
//!   profiling data local unless a Telemetry opt-in exists (it does not yet).
//! - **Crash reports** ([`CrashReport`], [`install_panic_hook`]): a
//!   redacted snapshot of a panic (message, location, backtrace — never
//!   `DataSlice` content, which nothing in this crate can even see).
//!   Installing the panic hook is an explicit, caller-owned decision,
//!   not an automatic side effect of linking this crate.
//!
//! # What this crate deliberately does not do
//!
//! - **No concrete checks or metric names.** The specific things to check
//!   or measure belong to the subsystems that own them (Core Engine, Plugin
//!   Engine, Storage). This crate is the generic *mechanism* each will
//!   register into — the same shape `dataforge-command-bus` and
//!   `dataforge-settings` already take.
//! - **No cross-Infrastructure dependency.** This crate does not depend on
//!   `dataforge-logging`, `dataforge-event-bus`, or any other
//!   Infrastructure sibling (`docs/02_ARCHITECTURE.md` PRINCIPLE-008): e.g.
//!   it returns a [`CrashReport`] to its caller's `on_crash` closure
//!   rather than logging it itself.

#![deny(dead_code)]
#![warn(missing_docs)]
#![warn(unused_imports)]

mod crash;
mod health;
mod metrics;

pub use crash::{install_panic_hook, CrashReport};
pub use health::{HealthCheck, HealthRegistry, HealthReport, HealthStatus};
pub use metrics::{
    Counter, Gauge, LatencyPercentiles, LatencyRecorder, MetricsRegistry, MetricsSnapshot,
};
