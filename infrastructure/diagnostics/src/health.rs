//! Pluggable health checks and their aggregation.
//!
//! `docs/02_ARCHITECTURE.md` §24 lists concrete checks — Engine heartbeat
//! via the Event Bus, Plugin Host Process IPC responsiveness, Storage
//! Layer checksum scans — but none of the components that would register
//! those (Engine Layer, Plugin Engine, Storage's scheduled scan) exist yet.
//! This module is the generic mechanism any of them will register into:
//! it does not know or assume what a "check" examines, only how to run one
//! and aggregate the result — the same shape as
//! `dataforge_command_bus::CommandHandler`/`dataforge_settings::SettingDeclaration`:
//! a trait the eventual caller implements, dispatched by name.
//!
//! Detecting an unhealthy component is this module's job; *acting* on it
//! (§24's "a hung Plugin Host Process is force-terminated and marked
//! Faulted") belongs to whichever component owns that resource (Plugin
//! Engine) — this registry only reports.

use async_trait::async_trait;
use dataforge_common::UtcTimestamp;
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

/// The result of one health check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HealthStatus {
    /// Operating normally.
    Healthy,
    /// Operating, but with a known, non-fatal problem.
    Degraded,
    /// Not operating correctly.
    Unhealthy,
}

/// One check's outcome, timestamped and with an optional human-readable
/// explanation.
///
/// `detail` is plain diagnostic text authored by the check implementation,
/// not raw user content — the same "code-authored text is fine, raw
/// user/DataSlice bytes are not" boundary `dataforge-logging` draws for log
/// messages.
#[derive(Debug, Clone)]
pub struct HealthReport {
    /// The outcome.
    pub status: HealthStatus,
    /// When the check ran.
    pub checked_at: UtcTimestamp,
    /// Optional human-readable explanation (present for `Degraded`/`Unhealthy`,
    /// typically `None` for `Healthy`).
    pub detail: Option<String>,
}

impl HealthReport {
    /// A `Healthy` report timestamped now.
    #[must_use]
    pub fn healthy() -> Self {
        Self {
            status: HealthStatus::Healthy,
            checked_at: UtcTimestamp::now(),
            detail: None,
        }
    }

    /// A `Degraded` report with `detail`, timestamped now.
    #[must_use]
    pub fn degraded(detail: impl Into<String>) -> Self {
        Self {
            status: HealthStatus::Degraded,
            checked_at: UtcTimestamp::now(),
            detail: Some(detail.into()),
        }
    }

    /// An `Unhealthy` report with `detail`, timestamped now.
    #[must_use]
    pub fn unhealthy(detail: impl Into<String>) -> Self {
        Self {
            status: HealthStatus::Unhealthy,
            checked_at: UtcTimestamp::now(),
            detail: Some(detail.into()),
        }
    }
}

/// One registerable health probe.
#[async_trait]
pub trait HealthCheck: Send + Sync {
    /// A stable name for this check (used as its key in
    /// [`HealthRegistry::check_all`]'s result map).
    fn name(&self) -> &str;

    /// Runs the check. May perform real I/O (an IPC ping, a checksum scan),
    /// hence async.
    async fn check(&self) -> HealthReport;
}

/// Registers [`HealthCheck`]s by name and runs them on demand.
#[derive(Default)]
pub struct HealthRegistry {
    checks: RwLock<BTreeMap<String, Arc<dyn HealthCheck>>>,
}

impl HealthRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `check` under its own [`HealthCheck::name`]. Registering a
    /// second check under the same name replaces the first.
    pub fn register(&self, check: Arc<dyn HealthCheck>) {
        let name = check.name().to_string();
        self.checks_write().insert(name, check);
    }

    /// Removes the check registered under `name`, if any.
    pub fn unregister(&self, name: &str) {
        self.checks_write().remove(name);
    }

    /// Runs every registered check (sequentially — concurrent execution
    /// would need a futures-combinator dependency this crate has no
    /// caller needing yet) and returns one report per check, keyed by name.
    pub async fn check_all(&self) -> BTreeMap<String, HealthReport> {
        let checks: Vec<Arc<dyn HealthCheck>> = self.checks_read().values().cloned().collect();
        let mut reports = BTreeMap::new();
        for check in checks {
            reports.insert(check.name().to_string(), check.check().await);
        }
        reports
    }

    /// The worst status across every registered check (`Healthy` if there
    /// are none), without needing the caller to run [`Self::check_all`]
    /// and reduce it themselves.
    pub async fn overall_status(&self) -> HealthStatus {
        self.check_all()
            .await
            .values()
            .map(|report| report.status)
            .max()
            .unwrap_or(HealthStatus::Healthy)
    }

    fn checks_read(
        &self,
    ) -> std::sync::RwLockReadGuard<'_, BTreeMap<String, Arc<dyn HealthCheck>>> {
        self.checks
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn checks_write(
        &self,
    ) -> std::sync::RwLockWriteGuard<'_, BTreeMap<String, Arc<dyn HealthCheck>>> {
        self.checks
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    struct FixedCheck {
        name: String,
        report: HealthReport,
    }

    #[async_trait]
    impl HealthCheck for FixedCheck {
        fn name(&self) -> &str {
            &self.name
        }

        async fn check(&self) -> HealthReport {
            self.report.clone()
        }
    }

    #[tokio::test]
    async fn an_empty_registry_is_healthy_overall() {
        let registry = HealthRegistry::new();
        assert_eq!(registry.overall_status().await, HealthStatus::Healthy);
        assert!(registry.check_all().await.is_empty());
    }

    #[tokio::test]
    async fn check_all_reports_every_registered_check_by_name() {
        let registry = HealthRegistry::new();
        registry.register(Arc::new(FixedCheck {
            name: "storage".to_string(),
            report: HealthReport::healthy(),
        }));
        registry.register(Arc::new(FixedCheck {
            name: "plugin-host-a".to_string(),
            report: HealthReport::degraded("slow to respond"),
        }));

        let reports = registry.check_all().await;
        assert_eq!(reports.len(), 2);
        assert_eq!(reports["storage"].status, HealthStatus::Healthy);
        assert_eq!(reports["plugin-host-a"].status, HealthStatus::Degraded);
    }

    #[tokio::test]
    async fn overall_status_is_the_worst_of_all_checks() {
        let registry = HealthRegistry::new();
        registry.register(Arc::new(FixedCheck {
            name: "a".to_string(),
            report: HealthReport::healthy(),
        }));
        registry.register(Arc::new(FixedCheck {
            name: "b".to_string(),
            report: HealthReport::unhealthy("crashed"),
        }));
        registry.register(Arc::new(FixedCheck {
            name: "c".to_string(),
            report: HealthReport::degraded("slow"),
        }));

        assert_eq!(registry.overall_status().await, HealthStatus::Unhealthy);
    }

    #[tokio::test]
    async fn registering_the_same_name_twice_replaces_the_first() {
        let registry = HealthRegistry::new();
        registry.register(Arc::new(FixedCheck {
            name: "x".to_string(),
            report: HealthReport::healthy(),
        }));
        registry.register(Arc::new(FixedCheck {
            name: "x".to_string(),
            report: HealthReport::unhealthy("now broken"),
        }));

        let reports = registry.check_all().await;
        assert_eq!(reports.len(), 1);
        assert_eq!(reports["x"].status, HealthStatus::Unhealthy);
    }

    #[tokio::test]
    async fn unregister_removes_a_check() {
        let registry = HealthRegistry::new();
        registry.register(Arc::new(FixedCheck {
            name: "x".to_string(),
            report: HealthReport::healthy(),
        }));
        registry.unregister("x");
        assert!(registry.check_all().await.is_empty());
    }

    #[test]
    fn health_status_ordering_places_unhealthy_worst() {
        assert!(HealthStatus::Unhealthy > HealthStatus::Degraded);
        assert!(HealthStatus::Degraded > HealthStatus::Healthy);
    }
}
