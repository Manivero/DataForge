# DataForge — Performance Model

**Документ:** `docs/15_PERFORMANCE.md` · **Статус:** официальная спецификация производительности DataForge.
**Подчинение:** `00_VISION.md` → `01_PRODUCT_BIBLE.md` → `02_ARCHITECTURE.md` → `08_PLATFORM_GOVERNANCE.md` → доменные `05`–`10`, `12`–`14`.
**Mandate (RULE-003):** документ **не переписывает** архитектуру Core/Viewer/Workflow/Security. Он определяет только: Performance Requirements, Budgets, SLA, Performance Contracts и способы проверки. Любая архитектурная деталь — ссылка.
**Терминология (RULE-001):** **MUST/MUST NOT** — абсолютное требование; **SHOULD/SHOULD NOT** — рекомендация (исключение требует обоснования); **MAY** — опционально.
**Traceability (RULE-002):** `Source:` — явно из authority-doc; `Derived from Architecture:` — бюджет, логически следующий из архитектуры данного документа; `Implicit:` — в §23 (не объявлен явно в `00`–`14`).

---

## 1. Performance Architecture

### 1.1 Performance Principles

| Principle | Statement | Source |
|---|---|---|
| Performance is a Contract | Производительность — часть контракта продукта, не последующая оптимизация; каждая подсистема имеет Hard/Soft Budget. | `00` §22; RULE-004 |
| Non-blocking UI | UI Thread никогда не блокируется дольше 16ms; тяжёлая работа — off-UI-thread. | `02` GOAL-001, CONSTRAINT-017; `01` NFR-002 |
| Streaming-first | Большие данные обрабатываются потоково/пагинированно по viewport, не полной загрузкой в RAM. | `02` §25/§35; GOAL-008 |
| Lazy by Default | Вычисляется/загружается только запрошенное минимальное подмножество. | `02` §12/§35; `03` §11 |
| Zero-cost Abstractions | Абстракции Core/Engine не добавляют рантайм-overhead сверх ручной реализации. | `02` PRINCIPLE-007 |
| Determinism-bound Cache | Кэш безопасен только благодаря детерминизму (GOAL-005); eviction не меняет результат. | `05` CORE-INVARIANT-025; `02` §35 |
| Predictable Degradation | При нехватке ресурсов — graceful degradation с уведомлением, не сбой/фриз. | `00` §22; §10 |

### 1.2 Performance Goals (consolidated)

| ID | Goal | Metric | Source |
|---|---|---|---|
| PERF-GOAL-001 | UI Thread не блокируется > 16ms | p95 frame time < 16ms под целевой нагрузкой | `02` GOAL-001, `01` NFR-002 |
| PERF-GOAL-002 | Operation latency над типовым объёмом | < 50ms на operation | `01` NFR-001; `02` §35 |
| PERF-GOAL-003 | Operation детерминирована | 100% совпадение с Golden-Output | `02` GOAL-005, `01` NFR-006 |
| PERF-GOAL-004 | Viewer открывает Data Slice > доступной RAM | Hex Viewer открывает файл в 10× больше RAM без OOM | `02` GOAL-008 |
| PERF-GOAL-005 | Telemetry/Diagnostics overhead | < 1% бюджета (число — Technical Specs) | `02` §35 |
| PERF-GOAL-006 | Plugin Host изоляция | fixed memory ceiling per Plugin (256MB default) | `08` §12.2 |

### 1.3 Performance Modes (RULE-006)

| Mode | Target / Deadline | Examples | Source |
|---|---|---|---|
| `Instant` | < 16ms (single frame, non-blocking) | input ack, Capability check, cache hit | PERF-GOAL-001 |
| `Interactive` | < 500ms | local AI inference (simple), tool execution | `10` §9.2; `09` |
| `Realtime` | < 16ms deadline (sustained, per frame) | Viewer viewport scroll/render, animation 100–300ms | `03` §11/§19 |
| `Streaming` | первое окно данных ASAP, потом incremental | Hex/Text/Network Viewer render-by-viewport, cloud AI token stream | `03` §11; `02` §25 |
| `Batch` | минуты–часы, observable+cancellable | Execution of large Workflow over big Data Slice | `02` §14/§27 |
| `Background` | без блокировки UI | autosave Workspace State, GC cache, Plugin update | `12` PRJ-LAW-015/016 |
| `Lazy` | по требованию | Structured Viewer node expansion, History rows, Search pages | `03` §11/§13 |
| `Prefetch` | ahead-of-need (idle) | viewport scroll buffer, Workflow dirty-node precompute | `02` §35 viewport+buffer |
| `Idle` | only when system idle | cache warming, diagnostics aggregation | Derived |

---

## 2. Performance Decision Records (PDR)

> Каждое фундаментальное performance-решение оформлено как мини-PDR (RULE-004). PDR не пересматривает архитектуру — он фиксирует performance-импликации уже принятых в `00`–`14` решений.

### PDR-001: Streaming over Full-Load
- **Decision:** Data Slice доставляется к Viewer/Engine потоково (range/viewport), не полной загрузкой в heap.
- **Motivation:** GOAL-008 — Viewer должен открывать Data Slice > RAM; `02` §25 — только viewport-sized projection через IPC.
- **Trade-offs:** Дополнительный round-trip на каждый viewport-change vs. OOM-риск full-load. Выбрана память/стабильность.
- **Rejected:** Full-load в RAM — нарушает GOAL-008 на больших файлах (§8).
- **Source:** `02` §25/§35, GOAL-008.

### PDR-002: Lazy Evaluation (pull-model Workflow)
- **Decision:** Workflow Engine вычисляет только минимальное поддерево, нужное запрошенному Sink/Breakpoint.
- **Motivation:** `02` §12/§35 — pull-модель; экономия CPU на неиспользуемых ветвях.
- **Trade-offs:** Латентность первого доступа к невычисленной ветви vs. eager-precompute всего графа.
- **Rejected:** Eager full-graph exec — тратит CPU/RAM на незапрошенные данные.
- **Source:** `02` §12/§35.

### PDR-003: Determinism-bound Cache
- **Decision:** Кэш Data Slice keyed by (Node + input version); eviction только payload, не provenance.
- **Motivation:** `02` §35, `05` CORE-INVARIANT-025 — повтор того же вызова возвращает кэш; безопасно только благодаря детерминизму (GOAL-005).
- **Trade-offs:** Память на кэш vs. повторное вычисление; LRU-cap (Global Settings) ограничивает рост.
- **Rejected:** Кэш над недетерминированной операцией — нарушает GOAL-005.
- **Source:** `02` §35; `05` §5/CORE-INVARIANT-025.

### PDR-004: Memory-mapping for large on-disk Data Slice
- **Decision:** Data Slice из файла > порога → read-only mmap вместо копирования в heap.
- **Motivation:** `02` §25 — mmap read-only (Constraint-004 never mutate in place), избегает фрагментации/копирования.
- **Trade-offs:** Зависимость от OS pager (page fault latency) vs. экономия heap.
- **Rejected:** Полное чтение в буфер — OOM на больших файлах.
- **Source:** `02` §25; `05` §5.

### PDR-005: Fixed-size I/O pool, N-1 Worker pool
- **Decision:** Worker Thread Pool = logical_cores − 1; I/O Thread Pool = fixed small (не по ядрам).
- **Motivation:** `02` §26 — I/O bound FS-параллелизмом, не CPU; reserve под I/O/system threads.
- **Trade-offs:** Простой при low-corecount vs. стабильнось при high I/O contention.
- **Rejected:** Worker pool = cores — риск starvation I/O threads.
- **Source:** `02` §26.

### PDR-006: Cooperative Cancellation (no timeouts on intra-process Engine calls)
- **Decision:** Внутренние Engine-вызовы не имеют timeout; длительность ограничена CancellationToken, проверяемым на границах (перед Operation, перед I/O).
- **Motivation:** `02` §27 — совместимо с детерминизмом (GOAL-005); timeout на deterministic compute бессмысленен.
- **Trade-offs:** Зависимость от cooperative check-points vs. принудительный kill.
- **Rejected:** Hard timeout внутри процесса — может оставить inconsistent state.
- **Source:** `02` §27/§14.

### PDR-007: Bounded queues + explicit backpressure policy
- **Decision:** Каждая граница имеет bounded queue с явной политикой (block для security/domain-critical; drop-oldest для DiagnosticEvent).
- **Motivation:** `02` §9/§27 — no unbounded memory growth; предсказуемое поведение при перегрузке.
- **Trade-offs:** Drop-oldest теряет диагностические события vs. block рискует deadlock.
- **Rejected:** Unbounded queue — OOM под нагрузкой.
- **Source:** `02` §9/§27.

---

## 3. Performance Budgets (Master Table)

> RULE-004: каждая подсистема имеет Hard (MUST) / Soft (SHOULD) / Worst-Case SLA / Dataset / Mode / Traceability. Числа без явного authority — `Derived`/`Implicit` (§23). Workload-profile обязателен (Governance §6.1): бюджет без профиля недействителен.

| Component | Operation | Hard Budget (MUST) | Soft Budget (SHOULD) | Worst-Case SLA | Dataset | Mode | Traceability |
|---|---|---|---|---|---|---|---|
| Core/Storage | DataSlice read (range, cache hit) | < 1ms | < 0.5ms | 5ms | viewport-sized | Instant | `02` §35; Derived |
| Core/Storage | BLAKE3 digest (1MB) | < 10ms | < 2ms | 50ms | 1MB | Streaming | `05` §5; `14` §10.2 |
| Core/Storage | Atomic commit (write temp+rename+fsync) | < 50ms | < 20ms | 500ms | typical Document | Background | `12` PRJ-LAW-005; Derived |
| Core | Capability check | < 1ms | < 0.1ms | 5ms | — | Instant | `14` §10.2; `08` §6.2 |
| Operation Engine | single Operation (typical) | < 50ms | — | (profile-bound) | typical volume | Interactive | `01` NFR-001 |
| Workflow Engine | incremental exec (dirty subgraph) | < 500ms | < 100ms | profile-bound | dirty nodes | Interactive | `02` §35; Derived |
| Viewer Engine | viewport render (Hex) | < 16ms | < 8ms | 32ms | visible range | Realtime | PERF-GOAL-001/004 |
| Viewer Engine | structured node expand (lazy) | < 16ms | < 8ms | 100ms | node subtree | Lazy | `03` §11 |
| IPC | Renderer→Main (round-trip) | < 5s (timeout) | «significantly below» | 5s | message | Interactive | `02` §11/§35 |
| IPC | Main→Plugin Host (sync op) | 2s default timeout | < 500ms | 2s | message | Interactive | `02` §11 |
| AI Engine | local inference (simple) | < 2s | < 500ms | 10s | prompt | Streaming | `10` §9.2 |
| AI Engine | local inference (complex) | < 10s | < 2s | 30s | prompt | Streaming | `10` §9.2 |
| AI Engine | cloud inference | < 30s | < 5s | 60s + retry policy | prompt | Streaming | `10` §9.2 |
| AI Engine | context preparation | < 500ms | < 100ms | 1s | context | Interactive | `10` §9.2 |
| External Tool | sandboxed spawn | < 1s | < 200ms | 5s | process | Interactive | `09` §5; `14` §10.2 |
| Plugin Engine | Plugin Host spawn | < 500ms | < 100ms | 2s | process | Background | `02` §16; `14` §10.2 |
| Telemetry | metric emit | non-blocking | < 0.1ms | drop-oldest | — | Background | `02` §35 (<1%) |
| Audit | append event | < 5ms | < 1ms | 50ms | record | Instant | `14` §10.2 |

> «profile-bound»: Operation/Workflow latency зависит от workload-profile (input type/size/distribution, hardware class, cache state) — Governance §6.1. Бюджет действителен только с зафиксированным профилем в RFC/benchmark metadata.

---

## 4. Startup & Shutdown Performance

> Authority-docs фиксируют бюджеты выполнения (NFR-001/002), но **не cold-start SLA**. Числа ниже — `Implicit` (§23), требуют подтверждения benchmark'ом. Workload: типовой пустой Workspace + 1 средний Project, reference hardware class.

| Scenario | Cold Start Hard (MUST) | Cold Start Soft (SHOULD) | Warm Start (SHOULD) | Worst Case | Source |
|---|---|---|---|---|---|
| App launch to interactive UI | < 2s | < 1s | < 500ms | < 5s | Implicit (§23) |
| Workspace restore (verified Snapshot + replay) | < 1s | < 300ms | < 200ms | < 3s | `12` §6.3 recovery; Implicit numbers |
| Project open (Manifest only, lazy data) | < 500ms | < 200ms | < 100ms | < 2s | `12` PRJ-LAW-034; Implicit numbers |
| Plugin Host spawn (per plugin) | < 500ms | < 100ms | — | < 2s | `02` §16; `14` §10.2 |
| Shutdown (flush + checkpoint Workspace State) | < 2s | < 500ms | — | < 5s | `12` PRJ-LAW-005/016; Implicit |

**Constraint (MUST):** холодный старт никогда не загружает все DataSlice — partial load по Manifest (PRJ-LAW-034). **MUST NOT:** shutdown не блокируется pending Plugin (Plugin Engine isolates, `02` §33). **Source:** `12` §3/§5; `02` §16.

---

## 5. Memory Model

| Aspect | Budget | Source |
|---|---|---|
| DataSlice in heap | shared `Arc` reference — O(1) clone, no byte copy | `02` §25 |
| DataSlice from file > threshold | read-only mmap (no heap copy) | `02` §25; PDR-004 |
| Core cache (computed DataSlice) | ≤ configurable % of RAM (Global Settings), LRU eviction | `02` §25/§35 |
| Core cache eviction | payload evictable; **MUST NOT** evict provenance/identity | `05` CORE-INVARIANT-025 |
| Plugin Host Process | fixed ceiling: 256 MB default (overridable via Capability) | `08` §12.2 |
| UI Layer (Renderer) | VRAM virtualized to visible Viewer area; never full DataSlice | `02` §25, GOAL-008 |
| IPC payload to Renderer | viewport-sized projection only (paged) | `02` §25/§35 |
| Pool allocators | fixed-size pools for small frequent structs (CommandId, EventEnvelope) | `02` §25 |
| Shared mutable state | none via raw pointers; Arc / move / channel only | `02` §26 |

**Peak Memory Estimation (Implicit):** `peak ≈ Σ(active DataSlice mmap views) + Core_cache_cap + Σ(Plugin_host_ceilings) + UI_viewport_working_set`. Cache miss recomputes via owner Engine, same result/provenance (`05` §5).

**Memory Pressure Strategy (MUST):**
1. Core cache LRU-evicts materialized payload (never provenance) — `05` CORE-INVARIANT-025.
2. mmap views released before heap buffers.
3. DiagnosticEvent queue applies drop-oldest — `02` §9.
4. **Graceful Degradation:** Viewer reduces prefetch buffer / disables preview; user notified (§10); never OOM-crash silently.

---

## 6. CPU & GPU Model

### 6.1 CPU

| Aspect | Budget | Source |
|---|---|---|
| UI Thread frame | p95 < 16ms; MUST NOT execute I/O or Core call synchronously | `02` GOAL-001, CONSTRAINT-017 |
| Worker Thread Pool | logical_cores − 1 | `02` §26; PDR-005 |
| I/O Thread Pool | fixed small (FS-parallelism bound, not core-count) | `02` §26 |
| Operation CPU (single) | < 50ms typical; cancellable at check-points | `01` NFR-001; `02` §27 |
| Deadlock prevention | MUST NOT hold >1 lock simultaneously | `02` §26 |
| Cancellation | cooperative, checked before each Operation & each I/O | `02` §27 |

### 6.2 GPU

| Aspect | Contract | Source |
|---|---|---|
| Capability `gpu` | available to plugins (default Allow), overridable | `08` §6.1 |
| GPU offload criteria | MUST be opt-in per Operation; deterministic contract preserved (GOAL-005) | `00` §22; `08` §6.1 |
| Degradation (GPU lost) | MUST fall back to CPU path or report unsupported; never silent correctness loss | §10; PERF-ANTI |

> **Implicit:** GPU memory budget = virtualized to visible viewport (as VRAM budget, `02` §25). **No explicit per-op GPU latency** fixed in `00`–`14` → profile-bound benchmark (§14).

---

## 7. I/O Model

| Operation | Hard Limit (MUST) | Soft Limit (SHOULD) | Strategy | Source |
|---|---|---|---|---|
| Storage read (range/mmap) | non-blocking UI; async on I/O pool | p95 < 16ms (viewport) | mmap + range read | `02` §26/§35 |
| Storage atomic write | < 50ms typical | < 20ms | temp+rename+fsync dir | `12` PRJ-LAW-005 |
| IPC Renderer→Main | 5s timeout, no auto-retry | p95 « 5s | structured binary, async | `02` §11 |
| IPC Main→Plugin | 2s default timeout, no auto-retry | < 500ms | brokered, async | `02` §11 |
| Network egress (AI/Marketplace) | explicit timeout per op; cancellable | — | Command + preview + consent | `02` §27; `08` §3.3 |
| Audit append | < 5ms | < 1ms | append-only, async flush | `14` §10.2 |
| Event Bus publish | non-blocking publisher (deliver on subscriber thread) | — | bounded queue + backpressure policy | `02` §9 |
| Plugin FS access (sandboxed) | via broker only; prefixed virtual FS | — | WASI broker | `08` §12.1 |

**Constraint (MUST):** ни одна I/O операция не выполняется на UI Thread (CONSTRAINT-017). Все Storage/IPC — async tasks единого runtime (`02` §27).

---

## 8. Large File Performance — Part 1: File Operations

> RULE-005: файлы 100MB / 1GB / 10GB / 100GB / 1TB. Бюджеты — `Implicit`/`Derived` (§23): authority фиксирует принцип (streaming, mmap, GOAL-008 «10×RAM»), но не per-size latency. Числа — target для benchmark-верификации на reference hardware. Workload: sequential read on SSD class, cache cold unless noted.

| Size | Open (Manifest+lazy) | Import (digest+stage) | Export (atomic write) | Snapshot | Recovery (replay) |
|---|---|---|---|---|---|
| 100 MB | < 100ms | < 500ms | < 1s | < 500ms | < 1s |
| 1 GB | < 200ms | < 3s | < 5s | < 1s | < 3s |
| 10 GB | < 300ms | < 30s (streamed digest) | < 60s | < 2s | < 10s |
| 100 GB | < 500ms | streaming, progress-shown | streaming, progress-shown | < 5s | < 60s |
| 1 TB | < 1s | streaming, long-running, cancellable | streaming, long-running, cancellable | < 10s | streaming replay |

**Invariants (MUST):** Open MUST NOT load full bytes (mmap/lazy, GOAL-008); Import/Export > RAM MUST stream with progress + cancellation (`02` §27); Snapshot references content-addressed digest, not copy (dedup, `12` PRJ-LAW-027); Recovery MUST be deterministic from committed log (`12` §6.3). **Traceability:** `02` §25/§35; `12` §6/§8.

---

## 9. Large File Performance — Part 2: Interactive Scenarios

> Same workload note as §8. «Viewer Render» = visible viewport only. Interactive budgets MUST hold regardless of total file size (viewport-virtualization, GOAL-008).

| Size | Viewer Render (viewport) | Search | Replace | Workflow Execute | AI Analysis |
|---|---|---|---|---|---|
| 100 MB | < 16ms | < 500ms | < 100ms | profile-bound | `10` §9.2 budgets |
| 1 GB | < 16ms | streaming, p95 < 16ms/frame | streaming | profile-bound | context-prep < 500ms |
| 10 GB | < 16ms | streaming, progress | streaming, progress | profile-bound | RAG scoped to context |
| 100 GB | < 16ms | streaming, long, cancellable | streaming, long, cancellable | batch, cancellable | bounded context budget |
| 1 TB | < 16ms | streaming, long, cancellable | streaming, long, cancellable | batch, cancellable | bounded context budget |

**Invariants (MUST):** Viewer Render MUST stay < 16ms independent of file size (viewport paging, `03` §11); Search/Replace on > RAM MUST stream with cancellation (`02` §27); Workflow Execute MUST be incremental (dirty subgraph only, `02` §12); AI context MUST be bounded by Context Budget (`10` AI-LAW-020). **Traceability:** `03` §11; `02` §12/§35; `10` §5/§9.

---

## 10. Degradation Modes

| Scenario | Detection | User Notification | Degraded Behavior | Recovery Path | Source |
|---|---|---|---|---|---|
| File > available RAM | size probe at open | inline hint «large file, virtualized» | viewport-only load, no full preview | automatic (mmap) | GOAL-008; `02` §25 |
| Low memory (cache pressure) | Core cache hit threshold / allocator watermark | notification «memory pressure, previews reduced» | LRU evict payload; shrink prefetch buffer; disable preview | free memory → restore | `05` CORE-INVARIANT-025; §5 |
| GPU lost / unavailable | capability probe / device-loss event | inline hint «GPU unavailable, CPU fallback» | CPU path or unsupported-op report | GPU restore → re-opt-in | `08` §6.1; §6.2 |
| Plugin Host resource limit hit | broker pre-exhaustion abort | notification «Plugin X hit resource limit, isolated» | Plugin → Faulted; others unaffected | restart plugin | `08` §12.2/PLG-INVARIANT-035 |
| CPU saturation (worker pool full) | queue depth / starvation metric | progress indicator + cancel affordance | queue tasks, keep UI responsive | reduce concurrency | `02` §26/§27 |
| Disk slow / I/O contention | I/O latency p99 | non-blocking indicator | slow operations, no UI freeze | I/O completes or cancel | `02` §26 |
| Cloud AI timeout/slow | inference timeout (`10` §9.2) | inline hint + cancel | retry policy / fallback to local (opt-in only) | restore network | `10` §9.2; `02` §27 |
| Sandbox mechanism unavailable (platform) | platform capability check | blocking message «isolation unavailable» | execution blocked (fail-closed) | run on supported platform | `09` EXT-INVARIANT-040 |

**Constraint (MUST):** degradation MUST be visible & non-fatal; never silent correctness loss; never UI freeze. `00` §22; PERF-LAW (§18).

---

## 11. Scalability Model

| Dimension | Target / Behavior | Limit | Source |
|---|---|---|---|
| File size (single DataSlice) | до 1 TB и более (mmap, streaming) | available disk + OS mmap limits | GOAL-008; §8 |
| Concurrent Viewers | O(1) memory per viewport; не зависит от общего размера | UI/VRAM budget | `02` §25 |
| Workflow graph size | thousands of nodes (incremental, lazy) | топологический порядок; profile-bound | `02` §12/§14 |
| Concurrent Operations | Worker pool (cores−1) | CPU cores | `02` §26 |
| Plugins | N Plugin Host Processes (fixed ceiling each) | host RAM = Σ(ceilings) | `08` §12.2 |
| Vertical scaling | scales with cores/RAM (worker pool, cache cap) | single machine (desktop-first) | `01` §15 |
| Horizontal / distributed | **Out of Scope** (Remote Execution — `01` §14) | n/a (Future, §25) | `01` §14 |
| Multi-user | **Out of Scope** (Collaboration — `01` §14) | n/a (Future, §25) | `01` §14 |

**Constraint (MUST):** UI responsiveness MUST NOT degrade with data volume (GOAL-008); degradation scales gracefully (§10), не обвально. **Source:** `00` §22; `01` §14/§15.

---

## 12. Performance API

> RULE-006/007: сигнатуры trait'ов. Infrastructure API (Profiler, MetricsCollector) освобождены от Big-O (RULE-007). Эти trait'ы оборачивают Diagnostics (`02` §24), не заменяют.

```rust
/// Description: façade for runtime perf observation; wraps Diagnostics (`02` §24).
/// Non-blocking; overhead < 1% (PERF-GOAL-005).
#[stable(since = "1.0")]
trait PerformanceMonitor: Send + Sync {
    async fn record_latency(&self, op: &OpId, d: Duration) -> Result<(), CoreError>;
    async fn record_memory(&self, tag: &str, bytes: usize) -> Result<(), CoreError>;
    fn frame_time_p95(&self) -> Duration;  // PERF-GOAL-001
}

#[stable(since = "1.0")]
trait Profiler: Send + Sync {
    async fn span(&self, name: &str) -> SpanGuard;       // infrastructure, no Big-O mandate
    fn start_trace(&self, root: &str) -> TraceId;
}

#[stable(since = "1.0")]
trait MetricsCollector: Send + Sync {
    fn counter(&self, name: &str) -> Counter;             // infrastructure
    fn histogram(&self, name: &str) -> Histogram;         // infrastructure
}

#[stable(since = "1.0")]
trait BenchmarkRunner: Send + Sync {
    /// Complexity (RULE-007): O(n) over dataset size for digest/hash; O(1) cache-lookup check.
    async fn run(&self, suite: &BenchmarkSuite, profile: &WorkloadProfile) -> Result<BenchReport, CoreError>;
}

#[stable(since = "1.0")]
trait PerformanceBudget: Send + Sync {
    /// Description: asserts Hard/Soft budget for an op against a measured sample.
    fn assert(&self, op: &OpId, sample: &Sample) -> Result<(), BudgetViolation>;
}
```

| Trait | Stability | Big-O mandate? | Used in |
|---|---|---|---|
| PerformanceMonitor | stable 1.0 | no (infra) | §13 telemetry, §16 validation |
| Profiler | stable 1.0 | no (infra) | §13 tracing, §14 benchmark |
| MetricsCollector | stable 1.0 | no (infra) | §13 counters/histograms |
| BenchmarkRunner | stable 1.0 | yes (on data ops) | §14 suite |
| PerformanceBudget | stable 1.0 | yes | §16 regression |

**API Complexity (RULE-007), data-touching public contracts:**

| Operation | Time | Memory | Source |
|---|---|---|---|
| DataSlice clone (Arc) | O(1) | O(1) | `02` §25 |
| Cache lookup (Node+input version) | O(1) | O(1) | `02` §35 |
| BLAKE3 digest | O(n) | O(1) stream buffer | `05` §5 |
| Capability check | O(1) hash lookup | O(1) | `14` §10.2 |
| Workflow topological sort | O(V+E) | O(V+E) | `07` WF Engine |
| Audit append | O(1) | O(1) | `14` §10.2 |

---

## 13. Runtime Telemetry

| Aspect | Contract | Source |
|---|---|---|
| Production metrics | latency (p50/p95/p99) per Operation & Execution; cache hit rate; queue depth; RSS/VRAM; CPU%; IOPS; frame time | `02` §24/§35; §15 |
| Sampling strategy | continuous low-overhead capture; heavy traces sampled | `02` §35 (<1%) |
| Counters / Histograms | via MetricsCollector; no raw user content in payload | `02` §24; `14` SEC-INV-018 |
| Tracing | span-based via Profiler; never crosses into user-data bytes | §12 |
| Overhead budget | < 1% of target budget (число — Technical Specs) | PERF-GOAL-005 |
| Privacy gate | telemetry opt-in, locally inspectable, no DataSlice/path/Workflow content | `02` §40; `14` §13 |

**Constraint (MUST):** telemetry MUST be cancellable; opt-out takes effect immediately and retroactively (`02` §40). MUST NOT contain raw bytes/secrets/full paths (`14` SEC-INV-018).

---

## 14. Benchmark Suite

| Category | Purpose | Example | Source |
|---|---|---|---|
| Micro | single Operation latency/determinism | hash 1MB, parse 10KB | `01` NFR-001/006 |
| Macro | end-to-end Workflow Execution | decode→analyze→export pipeline | `02` §14 |
| Stress | resource ceiling / degradation | open 10×RAM file; N concurrent plugins | GOAL-008; `08` §12.2 |
| Load | sustained throughput | batch over 100GB | §8 |
| Regression | latency-vs-baseline; threshold (Governance §6.1) | compare p95 to fixed baseline | `02` §35/§36 |
| Large Dataset | file-size matrix (§8/§9) | 100MB/1GB/10GB/100GB/1TB | RULE-005 |

**Regression threshold:** Governance §6.1 — regression evaluated against fixed profile + statistically stable baseline; допустимый порог/шум фиксируются в RFC/benchmark metadata, не неявным числом. (Legacy informal «5%» из шаблона задания не зафиксирован в authority — см. §23 Implicit.)

---

## 15. Performance Metrics

| Metric | Definition | Source |
|---|---|---|
| Latency p50/p95/p99 | per-Operation & per-Execution | `02` §24/§35 |
| Throughput | ops/s, bytes/s (stream) | §3 |
| RSS | resident heap (Main, Renderer, Plugin Hosts) | §5 |
| VRAM | GPU memory, virtualized to viewport | `02` §25 |
| CPU% | per process / per pool utilization | `02` §26 |
| GPU% | utilization when offload active | `08` §6.1 |
| IOPS | storage ops/s | `02` §26 |
| FPS / Frame time | Renderer; p95 < 16ms | PERF-GOAL-001 |
| Queue depth | Event Bus / IPC / Worker | `02` §9/§11/§26 |
| Cache hit rate | DataSlice cache | `02` §35 |

---

## 16. Performance Validation

| Mechanism | Contract | Source |
|---|---|---|
| CI Performance Tests | dedicated test level; blocks release on regression beyond threshold | `02` §36 |
| Regression Detection | vs fixed profile + stable baseline; threshold in RFC/metadata | Governance §6.1 |
| Budget Verification | PerformanceBudget.assert per op vs Hard/Soft | §12 |
| Continuous Benchmarking | results compared across releases; workload profile pinned | `02` §35; §14 |
| Determinism test | Golden-Output 100% match (cross-platform) | `02` GOAL-005; `01` NFR-006 |
| Architecture boundary test | perf-relevant layer boundaries enforced in CI | `02` §36/PRINCIPLE-003 |

**Constraint (MUST):** release-ready feature MUST have workload benchmark + traceable budget (Governance §6.3). Unknown/unpassed perf condition → Experimental, not Stable.

---

## 17. Performance Invariants (≥15)

> RULE-008: invariants — always-true свойства; cross-ref to enforcing PDR/Law, не переформулировка.

| ID | Invariant | Enforced by / Source |
|---|---|---|
| PERF-INV-001 | UI Thread frame time p95 < 16ms под целевой нагрузкой. | PERF-GOAL-001; `02` GOAL-001 |
| PERF-INV-002 | Ни одна Operation не выполняется synchronously на UI Thread. | PERF-LAW-002; `02` CONSTRAINT-017 |
| PERF-INV-003 | DataSlice clone — O(1), без копирования байтов. | `02` §25 |
| PERF-INV-004 | Viewer memory не зависит от общего размера DataSlice (viewport-virtualized). | PERF-GOAL-004; `02` §25 |
| PERF-INV-005 | Кэш eviction не меняет observable output/provenance. | PDR-003; `05` CORE-INVARIANT-025 |
| PERF-INV-006 | Повтор той же Operation над той же input-версией возвращает кэш. | `02` §35 |
| PERF-INV-007 | memory-mapped user-data region — read-only. | PDR-004; `05` CORE-INVARIANT-020 |
| PERF-INV-008 | Worker Pool = cores−1; I/O pool fixed. | PDR-005; `02` §26 |
| PERF-INV-009 | Ни один поток не удерживает >1 lock одновременно. | `02` §26 |
| PERF-INV-010 | Внутренние Engine-вызвы не имеют timeout (cooperative cancellation only). | PDR-006; `02` §27 |
| PERF-INV-011 | Каждая граница имеет bounded queue + явную backpressure-политику. | PDR-007; `02` §9/§27 |
| PERF-INV-012 | Plugin Host имеет fixed memory ceiling (default 256MB). | PERF-GOAL-006; `08` §12.2 |
| PERF-INV-013 | Ресурсный лимит Plugin применяется до исчерпания ресурса. | `08` PLG-INVARIANT-035 |
| PERF-INV-014 | Telemetry overhead < 1% бюджета. | PERF-GOAL-005; `02` §35 |
| PERF-INV-015 | Operation latency over typical volume < 50ms. | PERF-GOAL-002; `01` NFR-001 |
| PERF-INV-016 | Open of file > RAM succeeds без OOM (mmap/stream). | PERF-GOAL-004; PDR-001 |
| PERF-INV-017 | Cancellation проверяется перед каждой Operation и каждой I/O. | PDR-006; `02` §27 |
| PERF-INV-018 | Recovery deterministic из committed log + Snapshot. | `12` §6.3; `05` CORE-INVARIANT-005 |

---

## 18. Performance Laws (≥15)

| ID | Law (MUST/MUST NOT/SHOULD) | Source |
|---|---|---|
| PERF-LAW-001 | Производительность — часть контракта; каждая подсистема MUST иметь Hard/Soft Budget. | `00` §22; RULE-004 |
| PERF-LAW-002 | UI Thread MUST NOT выполнять I/O или Core/Engine вызов synchronously. | `02` CONSTRAINT-017, GOAL-001 |
| PERF-LAW-003 | Тяжёлая работа MUST выполняться off-UI-thread с progress + cancellation. | `02` §27; `03` §19 |
| PERF-LAW-004 | Большие данные MUST обрабатываться streaming/viewport, не full-load. | `02` §25; GOAL-008 |
| PERF-LAW-005 | Workflow Engine MUST вычислять только dirty/запрошенное поддерево (lazy/incremental). | `02` §12/§35; PDR-002 |
| PERF-LAW-006 | Кэш MUST быть keyed by (Node + input version); eviction только payload. | `05` CORE-INVARIANT-025; PDR-003 |
| PERF-LAW-007 | Абстракции Core/Engine MUST NOT добавлять runtime overhead (zero-cost). | `02` PRINCIPLE-007 |
| PERF-LAW-008 | Каждая async операция через process/device boundary MUST иметь явный timeout. | `02` §27 |
| PERF-LAW-009 | Каждая граница MUST иметь bounded queue + явную backpressure-политику. | `02` §9/§27; PDR-007 |
| PERF-LAW-010 | Degradation MUST быть visible, non-fatal, с уведомлением; never silent correctness loss. | `00` §22; §10 |
| PERF-LAW-011 | Telemetry MUST быть opt-in, < 1% overhead, no raw user content. | `02` §40/§35; PERF-GOAL-005 |
| PERF-LAW-012 | Operation latency budget MUST объявляться с workload-profile. | Governance §6.1 |
| PERF-LAW-013 | Release-blocking perf regression test MUST запускаться в CI. | `02` §36 |
| PERF-LAW-014 | Бюджет без workload-profile — недействителен (implicit number = не normative). | Governance §6.1; RULE-004 |
| PERF-LAW-015 | Plugin resource limits MUST применяться до исчерпания ресурса. | `08` PLG-INVARIANT-035 |
| PERF-LAW-016 | Cancellation MUST быть cooperative, проверяться на check-points; intra-process timeout запрещён. | `02` §27; PDR-006 |
| PERF-LAW-017 | Memory-mapped user-data region MUST быть read-only. | `05` CORE-INVARIANT-020; PDR-004 |

---

## 19. Performance Anti-Patterns (≥20)

> RULE-008: cross-ref to enforcing Law/INV, не duplication.

| ID | Anti-Pattern | Why | Correct Approach | Source |
|---|---|---|---|---|
| PERF-ANTI-001 | Full-load DataSlice в heap | OOM на больших файлах | streaming/viewport/mmap | PERF-LAW-004; GOAL-008 |
| PERF-ANTI-002 | Synchronous Core call на UI Thread | UI freeze (>16ms) | async via IPC off-UI-thread | PERF-LAW-002 |
| PERF-ANTI-003 | Unbounded queue между границами | OOM под нагрузкой | bounded queue + backpressure policy | PERF-LAW-009 |
| PERF-ANTI-004 | Eager full-graph Workflow exec | CPU/RAM на незапрошенных ветвях | lazy/incremental | PERF-LAW-005 |
| PERF-ANTI-005 | Кэш над недетерминированной операцией | неверный результат на cache hit | determinism-bound cache (GOAL-005) | PDR-003 |
| PERF-ANTI-006 | Evict provenance/identity при cache pressure | ломает audit/repro | evict payload only | `05` CORE-INVARIANT-025 |
| PERF-ANTI-007 | In-process hard timeout на Engine call | inconsistent state | cooperative cancellation | PERF-LAW-016 |
| PERF-ANTI-008 | Auto-retry timed-out IPC (Renderer→Main) | amplify load | user-initiated retry only | `02` §11 |
| PERF-ANTI-009 | Worker pool = cores (no I/O reserve) | I/O starvation | cores−1 + fixed I/O pool | PDR-005; PERF-INV-008 |
| PERF-ANTI-010 | Hold >1 lock simultaneously | deadlock risk | single-lock rule / move / Arc | PERF-INV-009; `02` §26 |
| PERF-ANTI-011 | Shared mutable state via raw pointers | data race / UB | Arc / move / channel | `02` §26 |
| PERF-ANTI-012 | Silent perf degradation | user loses trust | visible notification + recovery | PERF-LAW-010 |
| PERF-ANTI-013 | Writable mmap user-data region | tampering / corruption | read-only mmap | PERF-LAW-017 |
| PERF-ANTI-014 | Telemetry with raw user content | privacy breach | redacted metrics only | PERF-LAW-011; `14` SEC-INV-018 |
| PERF-ANTI-015 | Latency budget without workload profile | untestable claim | pin profile in RFC/metadata | PERF-LAW-012/014 |
| PERF-ANTI-016 | Copy DataSlice bytes between layers | O(n) memory + CPU | Arc shared reference (O(1)) | PERF-INV-003; `02` §25 |
| PERF-ANTI-017 | Plugin exceeds fixed ceiling silently | host instability | pre-exhaustion abort + isolate | PERF-INV-012/013 |
| PERF-ANTI-018 | Blocking Event Bus publisher on subscriber | publisher (UI) freeze | deliver on subscriber thread; bounded queue | `02` §9 |
| PERF-ANTI-019 | GPU offload breaking determinism | violates GOAL-005 | deterministic contract preserved | `08` §6.1; PERF-LAW-007 |
| PERF-ANTI-020 | Release without perf regression check | latent regression ships | CI perf gate blocks release | PERF-LAW-013 |
| PERF-ANTI-021 | Convenience abstraction with runtime cost | скрытый budget violation | zero-cost abstraction | PERF-LAW-007; PRINCIPLE-007 |
| PERF-ANTI-022 | Background save blocking UI | violates 16ms frame | async autosave off-UI-thread | `12` PRJ-LAW-015 |
| PERF-ANTI-023 | Indeterminate spinner when progress is knowable | user mislead | show real progress | `03` §19 |
| PERF-ANTI-024 | Decoration animation delaying first paint | slow perceived start | no animation on Welcome Screen | `03` §19 |

---

## 20. Traceability Matrix

| PERF-REQ | Source / Derived | Covered By |
|---|---|---|
| PERF-REQ-001: UI не блокирует >16ms | `01` NFR-002; `02` GOAL-001 | §3 (UI Thread), PERF-LAW-002 |
| PERF-REQ-002: Operation <50ms typical | `01` NFR-001 | §3 (Operation), PERF-INV-015 |
| PERF-REQ-003: Operation deterministic | `01` NFR-006; `02` GOAL-005 | PERF-LAW-006/007; PDR-003 |
| PERF-REQ-004: Viewer > RAM (10×) | `02` GOAL-008 | §5/§8/§9, PERF-LAW-004, PDR-001/004 |
| PERF-REQ-005: streaming Viewer | `02` §25/§35; `03` §11 | §3/§7/§9, PERF-LAW-004 |
| PERF-REQ-006: lazy Workflow | `02` §12/§35 | PERF-LAW-005, PDR-002 |
| PERF-REQ-007: determinism-bound cache | `02` §35; `05` CORE-INVARIANT-025 | §5/§12, PERF-LAW-006, PDR-003 |
| PERF-REQ-008: mmap read-only | `02` §25; `05` CORE-INVARIANT-020 | §5, PERF-LAW-017, PDR-004 |
| PERF-REQ-009: thread model (N−1/fixed) | `02` §26 | §6/§12, PERF-INV-008, PDR-005 |
| PERF-REQ-010: cooperative cancellation | `02` §27 | §6/§7, PERF-LAW-016, PDR-006 |
| PERF-REQ-011: bounded backpressure | `02` §9/§27 | §7, PERF-LAW-009, PDR-007 |
| PERF-REQ-012: Plugin fixed ceiling | `08` §12.2 | §5/§6, PERF-INV-012 |
| PERF-REQ-013: AI perf budgets | `10` §9.2 | §3 (AI) |
| PERF-REQ-014: External Tool spawn budget | `09` §5; `14` §10.2 | §3 (External Tool) |
| PERF-REQ-015: telemetry <1% | `02` §35 | §13, PERF-LAW-011, PERF-GOAL-005 |
| PERF-REQ-016: CI perf gate | `02` §36 | §16, PERF-LAW-013 |
| PERF-REQ-017: zero-cost abstraction | `02` PRINCIPLE-007 | PERF-LAW-007 |
| PERF-REQ-018: atomic save budget | `12` PRJ-LAW-005 | §3/§7 |
| PERF-REQ-019: recovery determinism | `12` §6.3; `05` CORE-INVARIANT-005 | §4/§8, PERF-INV-018 |
| PERF-REQ-020: backpressure non-blocking publisher | `02` §9 | §7, PERF-ANTI-018 |

---

## 21. Uncovered Requirements (Optional)

> Per QUALITY GATE: включено только при наличии контента.

| Item | Reason | Source |
|---|---|---|
| Numerical cold-start SLA | authority фиксирует принцип (lazy, partial load), но не ms-числа | §4 (Implicit targets pending benchmark) |
| Per-size file-operation latency | authority фиксирует принцип streaming/mmap, не per-size | §8 (Implicit) |
| GPU per-op latency | не зафиксировано; profile-bound | §6.2 |

---

## 22. Architecture Conflicts (Optional)

| Item | Conflict | Resolution |
|---|---|---|
| (none identified) | Все performance-бюджеты согласованы с `00`–`14`; расхождений не обнаружено. | — |

> Примечание: если будущий authority-документ введёт число, противоречащее Implicit-бюджету здесь, данный документ обязан быть приведён в соответствие (он — downstream, не authority).

---

## 23. Implicit Budgets

> Бюджеты, логически следующие из архитектуры, но не объявленные явно в `00`–`14`. Все — `Derived`/targets, требуют benchmark-подтверждения (PERF-LAW-012) и Technical Specs для finalization.

| ID | Implicit Budget | Derivation |
|---|---|---|
| IMPLICIT-BUDGET-001 | Cold start to interactive UI < 2s | Derived: lazy Workspace/Project load (`12` PRJ-LAW-034), Plugin Host spawn budget (`14`) |
| IMPLICIT-BUDGET-002 | Workspace restore < 1s | Derived: verified Snapshot + replay committed log (`12` §6.3) |
| IMPLICIT-BUDGET-003 | Project open (Manifest) < 500ms | Derived: partial load, no full DataSlice (`12` PRJ-LAW-034) |
| IMPLICIT-BUDGET-004 | Atomic commit < 50ms typical | Derived: temp+rename+fsync (`12` PRJ-LAW-005) |
| IMPLICIT-BUDGET-005 | Core cache cap = configurable % of RAM | Derived: LRU with eviction (`02` §25/§35); конкретное число — Technical Specs |
| IMPLICIT-BUDGET-006 | Regression threshold (informal "5%") | NOT fixed in authority; Governance §6.1 — threshold in RFC/metadata |
| IMPLICIT-BUDGET-007 | Telemetry overhead < 1% | `02` §35 declares «< 1% по бюджету»; concrete number — Technical Specs |
| IMPLICIT-BUDGET-008 | GPU VRAM = viewport-virtualized | Derived from UI/VRAM budget (`02` §25) |

---

## 24. Performance Boundaries

| What Performance Model controls | What it delegates to OS/architecture | What it does NOT protect |
|---|---|---|
| Operation/Workflow/Viewer/AI budgets; cache caps; queue bounds; cancellation; degradation policy | OS pager (mmap), OS scheduler, FS parallelism, OS CSPRNG (crypto) | Hardware side-channel (timing/power) — `14` SEC-NG-002 |
| Plugin/Tool resource ceilings | OS process isolation primitives (`09` §6.1) | Compromised OS/user account — `14` SEC-NG-008 |
| Telemetry overhead cap | — | Physical device speed (disk/network class) |

---

## 25. Future Performance Evolution

| Extension | Condition | Source/Note |
|---|---|---|
| Remote/distributed execution perf model | Out of Scope currently (`01` §14); requires verifiable remote model | `01` §14 |
| Multi-user collaboration perf model | Out of Scope (`01` §14) | `01` §14 |
| Constant-time / side-channel hardening | Regulated audience | `14` SEC-NG-002 |
| GPU compute broader offload | per-Operation opt-in, determinism preserved | `08` §6.1 |
| Formal cold-start / large-file SLA | benchmark finalization + Technical Specs | §21, IMPLICIT-BUDGET-001/003 |

---

## QUALITY GATES

- [x] Every subsystem has Hard/Soft Budgets (§3).
- [x] Every budget has Traceability (Source/Derived/Implicit) (§3, §20).
- [x] Large File scenarios 100MB–1TB covered in both tables (§8, §9).
- [x] Startup (§4), Memory (§5), CPU (§6), I/O (§7) covered.
- [x] Degradation Modes defined (§10).
- [x] Runtime Telemetry defined (§13).
- [x] Benchmark suite complete (§14).
- [x] No duplicated Laws/Invariants (RULE-008; cross-refs in §17/§18/§19).
- [x] No orphan references (§20 coverage complete; all authority IDs verified).
- [x] No architecture rewritten (RULE-003; all arch detail = ссылка).
- [x] Optional sections included only with content (§21/§22).

**Coverage:** 25 секций. PERF-INV ×18, PERF-LAW ×17, PERF-ANTI ×24, PDR ×7, PERF-REQ ×20, IMPLICIT-BUDGET ×8. Все authority-ID (NFR-001/002/005/006, GOAL-001/005/008, CONSTRAINT-017, PRINCIPLE-007, CORE-INVARIANT-005/020/025, PRJ-LAW-005/015/016/027/034, PLG-INVARIANT-035, SEC-INV-018/NG-002/NG-008, AI-LAW-020) перепроверены на существование в `00`–`14`.
