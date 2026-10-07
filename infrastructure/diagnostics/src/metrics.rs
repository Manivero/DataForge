//! Performance and memory profiling primitives.
//!
//! `docs/02_ARCHITECTURE.md` §6/§24 names concrete metrics (active `DataSlice`
//! count, memory occupied by them, Operation latency p50/p95/p99, Command
//! Log size) that Core Engine and other components will report — none of
//! them exist yet to report anything. This module is the generic
//! collection mechanism those future call sites will use: named
//! [`Counter`]s, [`Gauge`]s, and [`LatencyRecorder`]s, gathered by a
//! [`MetricsRegistry`].
//!
//! Deliberately synchronous: recording a metric (incrementing a counter,
//! setting a gauge) must be usable from anywhere, including a hot path
//! with no async runtime nearby — the same reasoning `dataforge-logging`
//! applies to its own writer.
//!
//! Nothing here leaves the process: `docs/02_ARCHITECTURE.md` §24 is
//! explicit that profiling data is available locally and "not sent outward
//! without Telemetry opt-in" — a Telemetry system does not exist yet, and
//! this module has no network code at all for it to opt into.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

/// A monotonically-increasing count (e.g. `operation_executions_total`).
#[derive(Debug, Default)]
pub struct Counter {
    value: AtomicU64,
}

impl Counter {
    /// Increments by 1.
    pub fn increment(&self) {
        self.add(1);
    }

    /// Increments by `n`.
    pub fn add(&self, n: u64) {
        self.value.fetch_add(n, Ordering::Relaxed);
    }

    /// The current value.
    #[must_use]
    pub fn get(&self) -> u64 {
        self.value.load(Ordering::Relaxed)
    }
}

/// A value that can move up or down (e.g. `operation_memory_bytes`).
#[derive(Debug, Default)]
pub struct Gauge {
    value: AtomicI64,
}

impl Gauge {
    /// Sets the gauge to an absolute value.
    pub fn set(&self, value: i64) {
        self.value.store(value, Ordering::Relaxed);
    }

    /// Adds `delta` (which may be negative) to the current value.
    pub fn add(&self, delta: i64) {
        self.value.fetch_add(delta, Ordering::Relaxed);
    }

    /// The current value.
    #[must_use]
    pub fn get(&self) -> i64 {
        self.value.load(Ordering::Relaxed)
    }
}

/// A bounded ring buffer of observed durations, supporting percentile
/// queries (e.g. `operation_execution_duration_seconds` p50/p95/p99).
///
/// Percentiles are computed by sorting the currently retained samples on
/// query, not maintained incrementally — simple and correct for the
/// sample volumes this milestone has any real caller for. If a future
/// caller needs this on a true hot path at high sample rates, a streaming
/// approximation (e.g. t-digest) would replace this internally without
/// changing the public API.
pub struct LatencyRecorder {
    samples: RwLock<VecDeque<Duration>>,
    capacity: usize,
}

impl LatencyRecorder {
    /// A recorder retaining at most `capacity` most-recent samples
    /// (oldest evicted first). `capacity` is normalized up to `1` if `0` is
    /// passed, since a recorder that can hold no samples at all would make
    /// every query trivially empty.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: RwLock::new(VecDeque::new()),
            capacity: capacity.max(1),
        }
    }

    /// Records one observed duration, evicting the oldest sample if this
    /// recorder is already at capacity.
    pub fn record(&self, duration: Duration) {
        let mut samples = self.samples_write();
        if samples.len() >= self.capacity {
            samples.pop_front();
        }
        samples.push_back(duration);
    }

    /// How many samples are currently retained.
    #[must_use]
    pub fn count(&self) -> usize {
        self.samples_read().len()
    }

    /// The `p`-th percentile of currently retained samples (`p` in
    /// `0.0..=1.0`; `0.5` is the median, `0.99` is p99). Returns `None` if
    /// no samples have been recorded. `p` is clamped into `0.0..=1.0`
    /// rather than treated as an error — a percentile query is a read, not
    /// a validated write, and clamping gives a well-defined answer (the
    /// min or max sample) instead of forcing every caller to handle a
    /// third error case for an out-of-range float.
    #[must_use]
    pub fn percentile(&self, p: f64) -> Option<Duration> {
        let samples = self.samples_read();
        if samples.is_empty() {
            return None;
        }
        let mut sorted: Vec<Duration> = samples.iter().copied().collect();
        sorted.sort_unstable();
        let clamped = p.clamp(0.0, 1.0);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let index = ((sorted.len() - 1) as f64 * clamped).round() as usize;
        sorted.get(index).copied()
    }

    fn samples_read(&self) -> std::sync::RwLockReadGuard<'_, VecDeque<Duration>> {
        self.samples
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn samples_write(&self) -> std::sync::RwLockWriteGuard<'_, VecDeque<Duration>> {
        self.samples
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// The p50/p95/p99 readout of one [`LatencyRecorder`], each `None` if that
/// recorder has no samples yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LatencyPercentiles {
    /// The median.
    pub p50: Option<Duration>,
    /// The 95th percentile.
    pub p95: Option<Duration>,
    /// The 99th percentile.
    pub p99: Option<Duration>,
}

/// A point-in-time readout of every metric a [`MetricsRegistry`] holds.
#[derive(Debug, Clone, Default)]
pub struct MetricsSnapshot {
    /// Counter name → current value.
    pub counters: BTreeMap<String, u64>,
    /// Gauge name → current value.
    pub gauges: BTreeMap<String, i64>,
    /// Latency recorder name → its p50/p95/p99 readout.
    pub latencies: BTreeMap<String, LatencyPercentiles>,
}

/// Get-or-create storage for named [`Counter`]s, [`Gauge`]s, and
/// [`LatencyRecorder`]s.
#[derive(Default)]
pub struct MetricsRegistry {
    counters: RwLock<BTreeMap<String, Arc<Counter>>>,
    gauges: RwLock<BTreeMap<String, Arc<Gauge>>>,
    latencies: RwLock<BTreeMap<String, Arc<LatencyRecorder>>>,
}

impl MetricsRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the named counter, creating it (starting at `0`) if it
    /// doesn't exist yet.
    pub fn counter(&self, name: &str) -> Arc<Counter> {
        if let Some(existing) = self.read_lock(&self.counters).get(name) {
            return existing.clone();
        }
        self.write_lock(&self.counters)
            .entry(name.to_string())
            .or_insert_with(|| Arc::new(Counter::default()))
            .clone()
    }

    /// Returns the named gauge, creating it (starting at `0`) if it
    /// doesn't exist yet.
    pub fn gauge(&self, name: &str) -> Arc<Gauge> {
        if let Some(existing) = self.read_lock(&self.gauges).get(name) {
            return existing.clone();
        }
        self.write_lock(&self.gauges)
            .entry(name.to_string())
            .or_insert_with(|| Arc::new(Gauge::default()))
            .clone()
    }

    /// Returns the named latency recorder, creating it with `capacity` if
    /// it doesn't exist yet. `capacity` is only honored on first creation —
    /// a later call with a different `capacity` for the same `name`
    /// returns the already-existing recorder unchanged, rather than
    /// silently resizing (and discarding samples from) it.
    pub fn latency_recorder(&self, name: &str, capacity: usize) -> Arc<LatencyRecorder> {
        if let Some(existing) = self.read_lock(&self.latencies).get(name) {
            return existing.clone();
        }
        self.write_lock(&self.latencies)
            .entry(name.to_string())
            .or_insert_with(|| Arc::new(LatencyRecorder::new(capacity)))
            .clone()
    }

    /// A point-in-time readout of everything currently registered.
    #[must_use]
    pub fn snapshot(&self) -> MetricsSnapshot {
        let counters = self
            .read_lock(&self.counters)
            .iter()
            .map(|(name, counter)| (name.clone(), counter.get()))
            .collect();
        let gauges = self
            .read_lock(&self.gauges)
            .iter()
            .map(|(name, gauge)| (name.clone(), gauge.get()))
            .collect();
        let latencies = self
            .read_lock(&self.latencies)
            .iter()
            .map(|(name, recorder)| {
                (
                    name.clone(),
                    LatencyPercentiles {
                        p50: recorder.percentile(0.50),
                        p95: recorder.percentile(0.95),
                        p99: recorder.percentile(0.99),
                    },
                )
            })
            .collect();
        MetricsSnapshot {
            counters,
            gauges,
            latencies,
        }
    }

    fn read_lock<'a, T>(&self, lock: &'a RwLock<T>) -> std::sync::RwLockReadGuard<'a, T> {
        lock.read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn write_lock<'a, T>(&self, lock: &'a RwLock<T>) -> std::sync::RwLockWriteGuard<'a, T> {
        lock.write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn counter_starts_at_zero_and_accumulates() {
        let counter = Counter::default();
        assert_eq!(counter.get(), 0);
        counter.increment();
        counter.add(5);
        assert_eq!(counter.get(), 6);
    }

    #[test]
    fn gauge_can_move_up_and_down() {
        let gauge = Gauge::default();
        gauge.set(10);
        gauge.add(-3);
        assert_eq!(gauge.get(), 7);
    }

    #[test]
    fn latency_recorder_reports_none_when_empty() {
        let recorder = LatencyRecorder::new(10);
        assert_eq!(recorder.count(), 0);
        assert_eq!(recorder.percentile(0.5), None);
    }

    #[test]
    fn latency_recorder_computes_percentiles_over_recorded_samples() {
        let recorder = LatencyRecorder::new(100);
        for ms in 1..=100u64 {
            recorder.record(Duration::from_millis(ms));
        }
        assert_eq!(recorder.count(), 100);
        assert_eq!(recorder.percentile(0.0), Some(Duration::from_millis(1)));
        assert_eq!(recorder.percentile(1.0), Some(Duration::from_millis(100)));
        // Median of 1..=100 ms: sorted index round((100-1)*0.5) = round(49.5) = 50 -> value 51ms (0-indexed).
        assert_eq!(recorder.percentile(0.5), Some(Duration::from_millis(51)));
    }

    #[test]
    fn latency_recorder_evicts_oldest_beyond_capacity() {
        let recorder = LatencyRecorder::new(3);
        recorder.record(Duration::from_millis(1));
        recorder.record(Duration::from_millis(2));
        recorder.record(Duration::from_millis(3));
        recorder.record(Duration::from_millis(4)); // evicts the 1ms sample
        assert_eq!(recorder.count(), 3);
        assert_eq!(recorder.percentile(0.0), Some(Duration::from_millis(2)));
        assert_eq!(recorder.percentile(1.0), Some(Duration::from_millis(4)));
    }

    #[test]
    fn percentile_queries_are_clamped_not_erroneous() {
        let recorder = LatencyRecorder::new(10);
        recorder.record(Duration::from_millis(5));
        assert_eq!(recorder.percentile(-1.0), Some(Duration::from_millis(5)));
        assert_eq!(recorder.percentile(2.0), Some(Duration::from_millis(5)));
    }

    #[test]
    fn registry_counter_is_shared_across_repeated_lookups() {
        let registry = MetricsRegistry::new();
        registry.counter("requests").increment();
        registry.counter("requests").increment();
        assert_eq!(registry.counter("requests").get(), 2);
    }

    #[test]
    fn registry_gauge_and_latency_recorder_are_shared_too() {
        let registry = MetricsRegistry::new();
        registry.gauge("memory_bytes").set(1024);
        assert_eq!(registry.gauge("memory_bytes").get(), 1024);

        registry
            .latency_recorder("op", 10)
            .record(Duration::from_millis(7));
        assert_eq!(registry.latency_recorder("op", 10).count(), 1);
    }

    #[test]
    fn latency_recorder_capacity_is_only_honored_on_first_creation() {
        let registry = MetricsRegistry::new();
        let first = registry.latency_recorder("op", 5);
        let second = registry.latency_recorder("op", 999); // ignored: "op" already exists
        for i in 0..10 {
            second.record(Duration::from_millis(i));
        }
        assert_eq!(first.count(), 5, "capacity from first creation must stick");
    }

    #[test]
    fn snapshot_captures_every_registered_metric() {
        let registry = MetricsRegistry::new();
        registry.counter("c").add(3);
        registry.gauge("g").set(-2);
        registry
            .latency_recorder("l", 10)
            .record(Duration::from_millis(9));

        let snapshot = registry.snapshot();
        assert_eq!(snapshot.counters["c"], 3);
        assert_eq!(snapshot.gauges["g"], -2);
        let percentiles = snapshot.latencies["l"];
        assert_eq!(percentiles.p50, Some(Duration::from_millis(9)));
        assert_eq!(percentiles.p95, Some(Duration::from_millis(9)));
        assert_eq!(percentiles.p99, Some(Duration::from_millis(9)));
    }

    #[test]
    fn snapshot_of_an_empty_registry_is_empty() {
        let registry = MetricsRegistry::new();
        let snapshot = registry.snapshot();
        assert!(snapshot.counters.is_empty());
        assert!(snapshot.gauges.is_empty());
        assert!(snapshot.latencies.is_empty());
    }
}
