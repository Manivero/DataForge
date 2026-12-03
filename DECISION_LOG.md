# Decision Log

Lightweight record of implementation decisions, per the process described in
the operator's Master Prompt ("DECISION LOG" section). This is distinct from
and lighter-weight than a formal ADR (`docs/20_ADR.md` §A.2/§A.3): items here
did not meet a formal-ADR trigger (public API change, `unsafe` boundary,
non-trivial dependency, security-relevant choice, stabilization/deprecation,
constraint waiver). The first decision that *does* meet a trigger — Storage
indexing strategy — is explicitly reserved as `docs/20_ADR/` ADR-001 per
`docs/19_ROADMAP.md` §J.33 and will be written when Milestone 3 starts.

---

### DECISION-001: Rust toolchain — Ubuntu-packaged 1.85.1, MSRV declared as 1.85
- **Milestone:** M001 Foundation
- **Context:** The sandbox's network allow-list includes `archive.ubuntu.com`/
  `security.ubuntu.com` but not `static.rust-lang.org`, so the standard
  `rustup` install path is unavailable. Ubuntu 24.04 (noble) packages several
  parallel Rust toolchain versions (`rustc-1.75` through `rustc-1.91`).
- **Decision:** Install `rust-1.85-all` via `apt` and set it as the default
  `rustc`/`cargo`/`rustfmt`/`cargo-clippy`. Declare
  `[workspace.package].rust-version = "1.85"`.
- **Reason:** 1.85 is the exact floor a prior, related project's memory
  records as required for Tauri v2 (`src-tauri` compilation was blocked on
  a 1.75 sandbox previously). Since this workspace will eventually host the
  Tauri-based desktop shell (`app/kernel`), setting the MSRV here now avoids
  a later MSRV bump (`17_CODE_STANDARDS.md` §J.30.2: "Bumping the MSRV is a
  MINOR breaking change").
- **Trade-offs:** Newer toolchains (up to 1.91) were available and were not
  used, trading a slightly narrower "uses the newest available" surface for
  landing exactly on a floor with a known, documented reason.
- **Affected subsystems:** all Rust crates (`rust-version` is workspace-wide).

---

### DECISION-002: `clippy::missing_inline_in_public_items` intentionally not enabled
- **Milestone:** M001 Foundation
- **Context:** `docs/17_CODE_STANDARDS.md` §I.28.2's example
  `[workspace.lints.clippy]` table includes
  `missing_inline_in_public_items = "warn"`. The same document's §G.23.2
  states `#[inline] SHOULD be applied to small, hot, non-generic public
  functions only after a benchmark justifies it (premature inlining violates
  CODE-LAW-008)`. Enabling the lint as shown would make every undecorated
  `pub fn` warn-worthy, which is exactly the "add `#[inline]` without
  justification" behavior §G.23.2 forbids.
- **Decision:** Omit `missing_inline_in_public_items` from
  `[workspace.lints.clippy]`. This is a documentation inconsistency, flagged
  and resolved per the Master Prompt's own instruction ("STOP, explain,
  propose smallest correction, continue") — resolved in favor of §G.23.2,
  since it states an affirmative, benchmark-gated engineering principle,
  where §I.28.2's inclusion of the lint reads as an unexamined example.
- **Reason:** Smallest correction that keeps both documents' intent
  satisfiable: `#[inline]` is still added per §G.23.2 case-by-case, just not
  demanded blanket by a lint.
- **Affected subsystems:** all (workspace-wide lint table).

---

### DECISION-003: `unwrap_used`/`expect_used`/`panic` set to `deny`, not `forbid`
- **Milestone:** M001 Foundation
- **Context:** `docs/17_CODE_STANDARDS.md` §F.19.4 permits `.unwrap()`/
  `.expect()` inside `#[cfg(test)]`, and permits
  `expect("invariant: ...")` in production code when reaching the line
  proves a logic bug the type system can't express. Clippy's `allow` can
  override a `deny`-level lint at a narrower scope but cannot override
  `forbid`.
- **Decision:** Workspace lints use `"deny"` for `unwrap_used`/`expect_used`/
  `panic`, never `"forbid"`. Test modules get a local
  `#[allow(clippy::unwrap_used, clippy::expect_used)]`; the rare
  `expect("invariant: ...")` in production code gets the same, narrowly
  scoped, with the invariant stated inline.
- **Reason:** `"forbid"` would make §F.19.4's own stated exceptions
  impossible to express, which would be the tool config contradicting the
  prose policy it's supposed to enforce.
- **Affected subsystems:** all.

---

### DECISION-004: `DataType` is owned by `core/data-model`, not `engines/operation`
- **Milestone:** M002 Core Data Model
- **Context:** `docs/06_OPERATION_ENGINE.md` §8.1 is where the `DataType`
  enum is exhaustively written out, and that document is an *Engine Layer*
  document. But `docs/05_CORE_ENGINE.md` §2.1 makes `DataType` a field of the
  *Core Layer* `DataSlice` entity, and `docs/02_ARCHITECTURE.md` §5 forbids
  Core Layer from depending on Engine Layer. A crate cannot literally depend
  on a type owned by a crate one layer above it.
- **Decision:** The `DataType` enum and its `is_compatible` logic are
  implemented in `core/data-model` (Core Layer). `06_OPERATION_ENGINE.md`
  remains the normative *specification* of its semantics; `engines/operation`
  (once implemented) will depend on `dataforge-data-model::DataType`, not the
  reverse.
- **Reason:** Resolves the direction-of-dependency conflict in the only way
  consistent with `02_ARCHITECTURE.md` CONSTRAINT-001/CONSTRAINT-014
  (Core Layer forbidden dependencies) — the alternative (Core depending on
  Engine) is not just undocumented, it is explicitly forbidden.
- **Affected subsystems:** Core Data Model (owns it now), Operation Engine
  and Workflow Engine (will consume it later — `07_WORKFLOW_ENGINE.md` §5.4
  `can_connect` explicitly says it must reuse the same rules as Operation
  Engine §8.2, so both future crates depending on one shared implementation
  in Core also satisfies that reuse requirement in one move).

---

### DECISION-005: Plugin SDK is a single crate (`dataforge-sdk`), not three
- **Milestone:** M001 Foundation (naming only; crate remains a stub)
- **Context:** Code examples in `docs/06_OPERATION_ENGINE.md` §16 and
  `docs/07_WORKFLOW_ENGINE.md` §20.1 use `dataforge_sdk`/`dataforge_workflow`;
  `docs/10_AI_SYSTEM.md` §10.1 and `docs/11_VIEWER_SYSTEM.md` §9.1 use
  `dataforge_ai_sdk`/`dataforge_viewer_sdk`. `docs/02_ARCHITECTURE.md` §32
  (the authoritative package structure) declares exactly one `plugin-sdk/`
  directory, not four.
- **Decision:** `plugin-sdk/api` is package-named `dataforge-sdk`. The
  illustrative `dataforge_ai_sdk`/`dataforge_viewer_sdk` names in the AI/
  Viewer documents are treated as informal references to "the relevant part
  of the SDK" (future `dataforge_sdk::ai`, `dataforge_sdk::viewer`
  modules/preludes), not as separate crates.
- **Reason:** §32 is the architecture document; per
  `docs/21_MASTER_PROMPT.md` §C.5 priority table, Architecture outranks
  illustrative code samples in domain documents when they disagree on
  structure (not semantics).
- **Affected subsystems:** `plugin-sdk/api` (naming only so far — no public
  surface implemented yet).

---

### DECISION-006: Source docs are copied into `docs/`, not merely referenced
- **Milestone:** M001 Foundation
- **Context:** Every one of the 24 documents contains dozens of
  `docs/XX_NAME.md §N` cross-references written as if `docs/` already exists
  inside the repository (this is how `docs/17_CODE_STANDARDS.md` §0.4's
  "verified-anchor policy" and `docs/20_ADR.md`'s link/ID CI check are meant
  to work). The documents were reachable read-only at `/mnt/project/` outside
  the repo.
- **Decision:** Copy them into `dataforge/docs/` verbatim (`cp`, not
  retyped) rather than leaving the repo without a `docs/` folder.
- **Reason:** Every cross-reference in every specification document assumes
  `docs/` is part of the repository; not copying them would make the
  project's own internal citations point nowhere. This does create a second
  copy relative to whatever the user's own document source of truth is —
  flagged here explicitly (Vision Law 17, "One source of truth per fact") so
  it's a visible, reviewable choice rather than silent duplication. If the
  user maintains these documents elsewhere and updates them, `docs/` in this
  repo needs to be re-synced; that re-sync is a single `cp`, tracked here
  rather than hidden.
- **Affected subsystems:** none (documentation only).

---

### DECISION-007: Sandbox does not reliably persist installed packages or the working directory
- **Milestone:** M003 Storage
- **Context:** Twice during this milestone, the entire working directory
  (and the apt-installed toolchain) disappeared mid-session with no action
  on my part that should have caused it. The last delivered
  `dataforge.zip` in `/mnt/user-data/outputs/` survived both times.
- **Decision:** Treat `/mnt/user-data/outputs/` as the only durable
  checkpoint. Recovery procedure: unzip the last delivered archive as a
  baseline, re-apply every change made since (from this session's own
  transcript), and re-deliver a fresh zip *before* doing any further
  polish work, not after. Added `scripts/setup-toolchain.sh` so toolchain
  re-provisioning is one command.
- **Reason:** No alternative once the loss had happened; re-deriving lost
  work from the conversation transcript was faster and more reliable than
  reconstructing design decisions from scratch a third time.
- **Trade-offs:** Checkpoints are now delivered more frequently and earlier
  relative to "polish" steps (strict clippy, fmt, doc-link checking),
  specifically to shrink how much work a future reset could destroy.
- **Affected subsystems:** process only.

---

### DECISION-008: `DocumentStore` HEAD is derived from the Command Log, never stored independently
- **Milestone:** M003 Storage
- **Context:** `docs/05_CORE_ENGINE.md` §3's `commit` takes
  `expected_parent: Option<SnapshotId>` as a precondition, implying a
  tracked current HEAD. The obvious implementation (a separate `HEAD` file
  written alongside each commit) creates a second place that can drift from
  the Command Log if a crash lands between writing the two.
- **Decision:** `LocalDocumentStore` has no `HEAD` file. On `open()`, it
  replays `CommandLog::read_committed()` and takes the last
  `document_committed` entry's `snapshot_id` as HEAD. At runtime, HEAD is
  only updated in memory, inside the same mutex guard that serializes
  `commit()` calls.
- **Reason:** One fewer durable artifact means one fewer way for two
  sources of truth to disagree (`docs/00_VISION.md` Product Law 17).
- **Trade-offs:** `open()` costs an O(log size) scan instead of O(1) —
  acceptable at this scale; a HEAD *cache*, rebuilt from the log rather than
  blindly trusted, would be the fix if this ever matters.
- **Affected subsystems:** `core/storage` only.

---

### DECISION-009: `ContentStore::stage` takes `&[u8]`, not a stream, this milestone
- **Milestone:** M003 Storage
- **Context:** The normative signature (`docs/05_CORE_ENGINE.md` §3) is
  `stage(source: ByteStream, ...)`. No producer of a `ByteStream` exists yet
  (Operation Engine, Milestone 7) to design the chunking/backpressure
  contract against.
- **Decision:** Implement `stage(&self, bytes: &[u8])` now; streaming
  staging is `TECH_DEBT.md` TECH-DEBT-006, not a guess.
- **Reason:** Same judgment already applied to `DerivationRecord` in
  Milestone 2 — build the part with a real consumer, name the part without
  one as debt.
- **Trade-offs:** `read()` *is* implemented via mmap despite no streaming
  consumer either, because that guarantee (never loading a whole large blob
  to serve a range) doesn't depend on a streaming producer existing.
- **Affected subsystems:** `core/storage::ContentStore`.

---

### DECISION-010: `EventBus<E>` is one generic engine; policy is baked into each event category's constructor, not chosen per-call
- **Milestone:** M005 Infrastructure (Event Bus)
- **Context:** `docs/02_ARCHITECTURE.md` §9 mandates two different
  backpressure behaviours: `SecurityEvent`/`DomainEvent` get blocking
  delivery with a bounded queue (never silently dropped — data-integrity
  relevant); `DiagnosticEvent` gets a non-blocking queue with drop-oldest
  (never allowed to apply backpressure to whoever is *causing* the
  diagnostic). A single `EventBus` with a runtime `if policy == X` branch on
  every `publish()` would let a caller accidentally construct a
  `SecurityEvent` bus with the wrong policy — the two must not be
  interchangeable at the type level.
- **Decision:** `EventBus<E>` is a single generic engine parameterized by
  the backpressure mechanism chosen at construction
  (`tokio::sync::mpsc` for `Blocking`, `tokio::sync::broadcast` for
  `DropOldest`, unified behind `EventSubscription<E>::recv()`, which
  transparently skips `Lagged` notifications on the broadcast side rather
  than surfacing them as an error subscribers would have to know to ignore).
  `DomainEvent::bus(capacity)` and `SecurityEvent::bus(capacity)` hard-code
  `Blocking`; `DiagnosticEvent::bus(capacity)` hard-codes `DropOldest`. There
  is no public constructor that takes a policy as a parameter for these
  three types — the policy is a property of *which type* you asked for, not
  a runtime choice.
- **Reason:** Encodes GOAL-010-style boundary safety (`docs/02_ARCHITECTURE.md`
  §9's two-policy split is a correctness property, not a preference) into
  the type system, per this project's own Vision Law 9 (Zero hidden state) —
  the policy is visible in the type, not hidden behind a constructor
  argument someone could pass wrong.
- **Trade-offs:** The three event category structs are near-identical
  (topic + JSON payload + timestamp); they are generated by one
  `macro_rules!` in `events.rs` rather than hand-duplicated three times, so
  the "boilerplate cost" of three types is paid once, not three times.
- **Affected subsystems:** `infrastructure/event-bus` only. No event
  producers exist yet (Workflow Engine, Plugin Engine, etc.), so this is a
  pure-infrastructure milestone; concrete event *variants* (e.g.
  `WorkflowCompleted`) arrive with their owning Engine.

---

### DECISION-011: Command Bus's audit-trail `CommandLog` is a separate instance from any `DocumentStore`'s, by construction
- **Milestone:** M005 Infrastructure (Command Bus)
- **Context:** `dataforge-storage::LocalDocumentStore` already takes an
  `Arc<dyn CommandLog>` as its own internal write-ahead durability
  primitive, at Document-commit grain (`docs/05_CORE_ENGINE.md` §4).
  `docs/02_ARCHITECTURE.md` §10 separately requires a Command Bus that logs
  *user-facing actions* — a coarser grain that may span zero, one, or many
  underlying Document commits, or touch no Document at all (e.g. a
  UI-only reversible action). Both are legitimately "the Command Log" in
  their own document's vocabulary, but they are not obviously the *same*
  log.
- **Decision:** `dataforge-command-bus::CommandBus::new` takes its own
  `Arc<dyn CommandLog>`. This crate does not assume, require, or forbid
  sharing the physical log file with any `DocumentStore` — that wiring
  choice belongs to the Application Kernel (Milestone 6), which is the
  first place both concerns are actually visible together.
- **Reason:** Vision Law 17 (One source of truth per fact) argues for
  reusing the *type* (`CommandLog`/`FileCommandLog`), which this does; it
  does not argue for forcing a shared *instance* before there is a concrete
  caller to prove which grain of "command" a given log file should hold.
  Guessing that wiring now, with no Application Kernel to test it against,
  risks exactly the mistake DECISION-009 already named for
  `ContentStore::stage`.
- **Trade-offs:** If Milestone 6 decides the logs *should* be unified, no
  code written in this milestone needs to change — `CommandBus` already
  takes the log as a constructor parameter, not a global.
- **Affected subsystems:** `infrastructure/command-bus` only.

---

### DECISION-012: Hand-rolled size-based log rotation instead of `tracing-appender`
- **Milestone:** M005 Infrastructure (Logging)
- **Context:** `docs/02_ARCHITECTURE.md` §23 requires log rotation "by file
  size and by number of retained files." `tracing-appender` — the
  ecosystem-standard crate for a non-blocking `tracing` writer, and the
  obvious first choice to reach for — only rotates by *time*
  (`Rotation::DAILY`/`HOURLY`/`MINUTELY`/`NEVER`); it has no size-based mode.
  Approximating the spec with time-based rotation would be a silent
  narrowing of a documented requirement, not a faithful implementation.
- **Decision:** Implement rotation directly (`infrastructure/logging::rotation::SizeRotatingFile`,
  pure `std::fs`/`std::io` logic, no async, fully unit-testable in
  isolation from the channel/thread machinery) and layer `dataforge-logging`'s
  own non-blocking async delivery on top of it (see DECISION-013), rather
  than depending on `tracing-appender` at all.
- **Reason:** Faithfulness to the documented requirement outweighs the
  convenience of an off-the-shelf crate that does *something adjacent* but
  not the specified thing. The rotation policy itself (rename-and-shift
  generations, delete beyond the retention window) is a small, precisely
  specifiable piece of logic — exactly the kind of thing worth writing
  correctly rather than approximating.
- **Trade-offs:** One more hand-rolled subsystem to maintain, versus a
  dependency that would need workarounds anyway. `max_files` counts backup
  generations only (`.1`...`.<max_files>`), not the active file — the
  `logrotate`/Python `RotatingFileHandler` convention — documented
  explicitly on `LoggingConfig::max_files` and `SizeRotatingFile` since the
  source spec doesn't disambiguate this itself.
- **Affected subsystems:** `infrastructure/logging` only.

---

### DECISION-013: Logging's writer-thread shutdown is an explicit `AtomicBool` flag, not channel-disconnect detection
- **Milestone:** M005 Infrastructure (Logging)
- **Context:** The first implementation had the background writer thread
  loop on `receiver.recv()` until the channel disconnected (all
  `SyncSender` clones dropped), with `LoggingHandle::drop` dropping *its*
  clone to trigger that. This hung every test that wrote through a
  `tracing_subscriber` formatter and then dropped the handle:
  `tracing_subscriber::fmt`'s `MakeWriter::make_writer` clones the writer
  handle on every event, and those clones live inside the installed
  `Subscriber` (and, transiently, inside `tracing`'s own dispatcher
  machinery) for a duration this crate cannot predict or control — so the
  channel's sender count never reliably reached zero when `LoggingHandle`
  was dropped, and `recv()` blocked forever waiting for a message that was
  never coming and a disconnect that was never happening.
- **Decision:** The writer thread polls `receiver.recv_timeout(10ms)` in a
  loop and checks a separate `Arc<AtomicBool>` shutdown flag on each
  timeout tick; `LoggingHandle::drop` sets that flag directly rather than
  relying on being the last surviving sender. On shutdown, the thread
  drains anything already queued via `try_recv()` before exiting, so
  records accepted before shutdown are not lost.
- **Reason:** Shutdown must be *unconditional* — triggerable by the one
  component that actually owns the lifetime decision (`LoggingHandle`),
  independent of how many other clones of the writer handle exist or how
  long they happen to survive. Relying on reference-counted channel closure
  makes correctness depend on a fact (every other clone's exact drop
  timing) this crate has no visibility into.
- **Trade-offs:** Shutdown latency is bounded by the poll interval (10ms)
  rather than being instantaneous — an imperceptible cost for a shutdown
  path, paid in exchange for the process never being able to hang here
  regardless of what `tracing`'s internals do with a stale subscriber.
- **Affected subsystems:** `infrastructure/logging` only. **General
  learning for later milestones:** any "background worker + handle-that-
  signals-shutdown-on-Drop" pattern in this codebase should default to an
  explicit shutdown signal (flag, dedicated channel, `Notify`), not
  ref-counted channel/handle disconnection, whenever an *external* API
  (like `tracing_subscriber::MakeWriter`) can independently clone and
  retain a handle to the same channel.

---

### DECISION-014: Settings has no concrete `WorkspaceId`; the Workspace layer is "loaded or not," identity-agnostic
- **Milestone:** M005 Infrastructure (Settings)
- **Context:** `docs/02_ARCHITECTURE.md` §22 defines three scopes — Default
  < Global < Workspace — but a concrete Workspace *entity* (with a stable
  identifier) does not exist in the workspace yet; Workspace Manager is
  Milestone 6. Inventing a `WorkspaceId` newtype now, ahead of the real
  Workspace Manager design, risks guessing wrong about what identifies a
  Workspace (a UUID? the canonicalized root path? a digest of it?) — the
  exact mistake this project's own conventions (DECISION-009,
  `17_CODE_STANDARDS.md` CODE-LAW-014) warn against.
- **Decision:** `dataforge-settings::SettingsResolver` tracks at most one
  Workspace layer at a time as `Option<SettingsLayer>` with no identity
  attached (`load_workspace_layer`/`clear_workspace_layer`). It is the
  caller's job to know *which* Workspace that layer belongs to and to swap
  it out when the active Workspace changes.
- **Reason:** Every documented three-tier behavior (a Workspace override
  beats Global beats Default; clearing the Workspace layer falls back to
  Global; a scope-restricted setting rejects the wrong scope) is fully
  testable and correct without ever needing to name *which* Workspace is
  active — that fact is orthogonal to the resolution algorithm itself.
- **Trade-offs:** A caller juggling multiple simultaneously-open Workspaces
  (`docs/01_PRODUCT_BIBLE.md` FR-004) needs one `SettingsResolver` per open
  Workspace (or to swap layers on focus-change) rather than one resolver
  keyed by Workspace — a reasonable shape for Milestone 6 to decide once
  Workspace Manager exists, not before.
- **Affected subsystems:** `infrastructure/settings` only.
- **Related:** also decided in this crate — `AllowedScopes` is enforced on
  *read* (`SettingsResolver::resolve` treats a value sitting in a
  disallowed scope as though it were invalid, not just rejected at write
  time), so the invariant holds even against a value that reached a layer
  by some path other than `SettingsResolver::set` (e.g. a raw `Document`
  edit). Symmetric with DECISION-013's general lesson: enforce an invariant
  at the point that actually matters, not only at the one call path this
  crate happens to control end-to-end.

---

### DECISION-015: Diagnostics is a generic mechanism (no concrete checks/metric names); process-global state is exercised by exactly one test function
- **Milestone:** M005 Infrastructure (Diagnostics)
- **Context:** `docs/02_ARCHITECTURE.md` §24 lists concrete diagnostics —
  Engine heartbeats, Plugin Host Process IPC pings, Storage checksum scans,
  named metrics like active `DataSlice` count and Operation latency
  percentiles — but every component that would own and report those
  (Engine Layer, Plugin Engine, Core Engine's live instrumentation) is a
  stub or future milestone. Hard-coding specific checks or metric names
  now would mean guessing at what each of those subsystems will want to
  report, before any of them exist.
- **Decision:** `dataforge-diagnostics` provides the *mechanism* only:
  `HealthRegistry` (register `HealthCheck` trait objects by name, run all,
  aggregate to a worst-case `HealthStatus`), `MetricsRegistry`
  (get-or-create named `Counter`/`Gauge`/`LatencyRecorder`, point-in-time
  `MetricsSnapshot`), and `CrashReport`/`install_panic_hook` (a redacted
  panic snapshot plus an explicit, caller-invoked hook installer). No
  specific check, metric name, or panic-handling policy is baked in. This
  is the same pattern `dataforge-command-bus` (`CommandHandler`) and
  `dataforge-settings` (`SettingDeclaration`) already follow.
- **Reason:** Each subsystem registers its own checks/metrics when it
  exists, in terms of its own real internals — rather than this crate
  guessing, and later having to be corrected.
- **Trade-offs:** `HealthRegistry::check_all` runs checks sequentially
  (concurrent execution would pull in a futures-combinator dependency with
  no caller yet needing it); `LatencyRecorder` computes percentiles by
  sorting retained samples on query rather than maintaining a streaming
  sketch (correct and simple at current volumes; a t-digest swap would not
  change the public API). Metrics use `std::sync` (not Tokio) so recording
  never needs an async runtime — same reasoning as DECISION-013's logging
  writer thread. A poisoned `RwLock` is recovered via
  `PoisonError::into_inner` rather than panicking: the guarded data
  (a `BTreeMap`, a `VecDeque`) is never left half-mutated by the short
  critical sections here.
- **Testing learning (applies workspace-wide):** `std::panic::set_hook`
  is process-global with no per-thread scoping — the same class of hazard
  as `tracing`'s one-per-process global subscriber (DECISION-013's
  `init()` test). Mitigation, applied here: exactly **one** test function
  in the crate touches the global hook, exercises every scenario
  sequentially inside itself, and restores the previous hook before
  returning — rather than several tests each installing/restoring it,
  which would race under cargo's default parallel test execution. An
  earlier draft of this crate's crash tests did exactly the wrong thing
  (two hook-manipulating tests, one of whose doc comments simultaneously
  claimed to be "the only" such test) and was caught and merged into one
  before it ever ran. Any future crate that must test process-global state
  (signal handlers, global allocators, env vars, `tracing` default
  dispatch) should follow the same rule.
- **Affected subsystems:** `infrastructure/diagnostics` only.

---

### DECISION-016: Multi-Document atomic commits via `commit_snapshot` with structural sharing; `kind` renamed to `snapshot_committed` with legacy replay
- **Milestone:** M006a (Core Layer extension; resolves TECH-DEBT-007)
- **Context:** A Project is several Documents (manifest, workflows,
  annotations, ...). `docs/05_CORE_ENGINE.md` CORE-INVARIANT-001/024 require
  a Snapshot to reference a consistent set of Documents, committed
  all-or-nothing. The Milestone-3 `commit` took exactly one
  `StagedDocument`, so the invariant held only trivially. Separately, the
  trait offered no way to *read* a Snapshot at all, so a caller could not
  enumerate what a Snapshot contained.
- **Decision:**
  1. Add `DocumentStore::commit_snapshot(SnapshotContents, expected_parent)`.
     `SnapshotContents` = `new_documents` (staged, minted fresh ids) +
     `carried_over` (existing `DocumentId`s kept unchanged). Carry-over is
     the point: editing one Document of a Project must not re-commit and
     re-identify every other Document — Snapshots share unchanged Documents
     structurally, like Git trees share unchanged blobs.
  2. Add `DocumentStore::read_snapshot(SnapshotId) -> SnapshotRecord`
     (NotFound for unknown ids; Integrity for unparseable records or a
     record stored under the wrong id).
  3. Keep `commit(draft, parent)` and the normative `CommitReceipt`
     (`Copy`, exactly the §3 shape) **unchanged**; `commit` becomes a thin
     wrapper over `commit_snapshot`, so there is still exactly one durable
     commit path. The new ids come back in a separate `SnapshotCommit
     { receipt, new_document_ids }` rather than bloating `CommitReceipt`.
  4. Ordering inside a Snapshot's `document_ids`: carried-over first (in the
     order given), then new (in the order given) — specified and tested.
  5. Write order: validate (pure) → HEAD lock + conflict check → verify
     carried-over Documents exist → write every new Document → write the
     Snapshot record → Command Log prepare → committed marker → advance
     in-memory HEAD. Anything before the marker leaves at most unreferenced
     orphan files; HEAD is rebuilt from committed log entries only, so
     orphans are invisible even across restart.
  6. Command Log `kind` for new entries is `snapshot_committed` (the unit of
     atomicity is the Snapshot; the per-entry `document_ids`/`carried_over`
     arrays replace the singular `document_id`). `reconstruct_head` accepts
     **both** `snapshot_committed` and the legacy `document_committed`, so a
     log written by any earlier version still replays (CORE-LAW-016) — tested
     with a hand-written legacy entry.
- **Reason:** Smallest change that makes the Core invariant real and gives
  Project System what it needs, while leaving every existing caller and test
  untouched (all 17 pre-existing storage tests pass unmodified).
- **Alternatives considered:** (a) `commit(Vec<StagedDocument>)` — rejected:
  no carry-over, so every save re-identifies every Document, breaking any
  cross-Document reference by id. (b) Adding `document_ids` to
  `CommitReceipt` — rejected: breaks `Copy` and the documented normative
  shape. (c) Requiring `carried_over` to be members of the *parent*
  Snapshot — rejected: needs a parent read on every commit and forbids
  legitimate branch/merge shapes; existence is the real consistency
  requirement.
- **Trade-offs:** Carry-over is checked for *existence*, not digest —
  digest verification stays on `read` (and any future `verify_snapshot`
  the Project layer calls). N new Documents cost N fsyncs (see
  TECH-DEBT-007's "left over" note).
- **Verification:** failure injected at Command Log `prepare` and at the
  `committed` marker; validation rejections proven side-effect-free by file
  counts; two mutation checks confirmed to be caught.
- **Affected subsystems:** `core/storage`. New public items:
  `SnapshotContents`, `SnapshotCommit`, `DocumentStore::{commit_snapshot,
  read_snapshot}`.

---

### DECISION-017: M006 follows `02_ARCHITECTURE.md`'s Application → Service → Core layering and is split into four sub-milestones
- **Milestone:** M006 planning
- **Context — a documentation discrepancy.** `docs/02_ARCHITECTURE.md` §5
  limits the Application Layer's allowed dependencies to *Service Layer +
  Infrastructure*, and its §4 diagram and §8 table route
  `Project System → ProjectService → Core` and
  `Workspace Manager → WorkspaceService → Core`. But
  `docs/12_PROJECT_SYSTEM.md` §3.1 draws `Project System → Storage API`
  directly and §3.3 calls `ProjectManager` an "Application Layer над Core
  §3". Taken literally the two cannot both hold: an Application crate
  depending on `dataforge-storage` directly violates §5.
- **Decision:** `docs/02_ARCHITECTURE.md` wins (it outranks `12` in
  `08_PLATFORM_GOVERNANCE.md` §1.1's authority order). Therefore:
  - Bundle lifecycle logic (manifest, create/open/validate/save/snapshot/
    close, integrity checking) lives in `services/project-service`, built
    over Core's `DocumentStore`/`CommandLog`.
  - Workspace manifest and Session/Workspace-State persistence live in
    `services/workspace-service`, likewise over Core.
  - The Application Layer (`app/project-system`, `app/workspace-manager`,
    `app/kernel`) *orchestrates* — which Projects are open in which
    Workspace, Session checkpoint cadence, bootstrap/shutdown order, crash
    detection — and depends only on Services and Infrastructure.
  This also gives each layer a coherent job rather than an empty pass-through.
- **Sub-milestones** (each independently verifiable and checkpointed;
  "Complexity Control — split large tasks"): **M006a** Core multi-Document
  commits (done, DECISION-016); **M006b** ProjectService; **M006c**
  WorkspaceService; **M006d** Application layer + Kernel, including a
  mechanical **architecture-boundary test** (dependency-direction check over
  `cargo metadata`, `docs/16_TESTING.md` / NFR-010) so the layering rule
  stops being a convention.
- **Alternatives considered:** put the logic in the Application crates
  directly over Core (follows `12`'s diagram; simpler; rejected because it
  violates the higher-authority `02` §5 and would leave the Service crates
  as permanent empty shells).
- **Needs the user's eye:** `docs/12_PROJECT_SYSTEM.md` §3.1/§3.3 should be
  amended to match `02` §4/§8 (smallest correction: redraw `Project System →
  ProjectService → Storage API` and say "Application Layer over Service
  Layer"). The spec files in `docs/` are the user's source of truth, so they
  have **not** been edited here.
- **Affected subsystems:** `services/project-service`,
  `services/workspace-service`, `app/*` (all currently stubs).

---

### DECISION-018: Project manifest is an identity-only entity; the Snapshot is the entity list

- **Milestone:** M006b (`services/project-service`)
- **Context:** `docs/12_PROJECT_SYSTEM.md` §0/§3.2 defines `manifest.document`
  as the Bundle's root Document carrying `id`, `schema_version`,
  `portability_class` **and an entity list**, and §3.3 sketches a
  `ProjectManager` (`open(id)`, `save`, `create_snapshot`, `recover`,
  `validate`, `close`, `import`, `export`). Building it on the Core surfaced
  a structural problem with the entity list: it would hold the `DocumentId`s
  of the entities, but those ids are **minted inside `commit_snapshot`** — a
  manifest cannot name ids that the very commit containing it is about to
  create. It would also duplicate a fact the Snapshot already owns: the
  Snapshot's membership list *is* the set of Documents that make up the
  Project (Vision Law 17, one source of truth per fact).
- **Decision:**
  1. The manifest is an ordinary entity of reserved kind `project-manifest`
     (id `root`) in every Snapshot, carried over unchanged, holding **identity
     only**: `format`, `project_id` (UUIDv7), `portability_class`,
     `created_at`. Its Document envelope supplies `schema_version`
     (PRJ-INVARIANT-008). Strict `deny_unknown_fields`; a newer schema
     version is refused with a `Compatibility` error (PRJ-LAW-029).
  2. Every Project Document wraps its payload in `{kind, entity_id, data}`.
     The entity index (`EntityKey → DocumentId`) is **derived from the HEAD
     Snapshot at open and never persisted**. `Project::save(Vec<EntityChange>)`
     maps a batch to one `commit_snapshot` (unchanged entities carried over),
     updating in-memory state only after the commit is durable.
  3. Integrity at open (PRJ-LAW-043/045): every referenced Document is read
     and digest-verified. Entity-level problems (missing / corrupt / not an
     envelope / ambiguous duplicate claim) → the Project opens **read-only**
     with an `IntegrityReport`, `save` fails closed, healthy entities remain
     readable. Problems that make the Project's identity unknowable (no or
     several manifests, unreadable manifest, newer schema, unreadable HEAD
     Snapshot record) → hard error. Transient failures (I/O, permissions) abort
     the open rather than being misreported as corruption. A corrupt
     Document is recognised via both `CoreError::Integrity` and
     `StorageError::Corrupt` (the Core emits either).
  4. API deviations from `12` §3.3, each deliberate:
     `open`/`create` take a **bundle path**, not a `ProjectId` — resolving id →
     location is a Workspace concern and `02` §20 says the Workspace stores
     *paths*; `recover` is **subsumed by `open`** (the Core already rebuilds
     HEAD by replaying only committed Command Log entries; `open` then verifies
     the result) until something recovery-specific needs reporting;
     `close` is **omitted** (`Drop`; every save is durable on return);
     `import`/`export` are **deferred** (archive format undecided).
  5. `ProjectId` is defined in `project-service`, not `dataforge-data-model`:
     `data-model` holds *Core Layer* entity ids, `02` §42 gives `Project` to the
     Project System, and nothing below the Service layer needs it.
  6. `ProjectService` is a concrete struct, not a trait — one implementation
     today (CODE-ANTI-019 premature abstraction); extract when a second impl
     or double is actually needed.
  7. Lifecycle safety: `create` refuses any non-empty directory and never
     clobbers an existing Project; a *failed* create removes what it made so a
     retry is not blocked; `open` requires `history/command.log` to already
     exist, because `FileCommandLog::open` creates a missing log and would
     otherwise silently turn an arbitrary directory into a Bundle.
- **Reason:** One owner per fact; no manifest/Snapshot divergence to
  reconcile; fail-closed integrity with an explanation (UX-005) instead of an
  opaque refusal; the Core's atomic multi-Document commit (DECISION-016) used
  as designed.
- **Tradeoffs:** `open` is O(documents) — every Document is read and verified
  (TECH-DEBT-008). The index is derived, so there is no cheap "open by reading
  one manifest" path yet. Deviating from `12`'s literal text means `12` should
  be amended (below).
- **Alternatives Considered:** (a) manifest lists entity `DocumentId`s —
  needs caller-supplied ids (changes the Core's minting rule) or a two-phase
  commit (non-atomic, a crash between phases leaves a stale manifest);
  (b) manifest lists entity *content digests* — computable before commit, but
  forces this crate to replicate the Core's canonicalisation (diverges the
  moment TECH-DEBT-001 NFC normalisation lands) unless the Core exposes a
  helper; (c) a fixed-name `manifest.document` file outside the store — a
  second envelope/digest implementation beside the Core's.
- **Affected Subsystems:** project-service (new). Downstream: Workflow Engine
  will `Put{kind:"workflow"}`; Kernel (M006d) must hold **one `Project` handle
  per Bundle** (TECH-DEBT-009).
- **Verification:** 43 tests, including every `open` failure branch, atomicity
  of rejected batches (file-count proof of no side effects), fault injection
  at prepare and at commit marker, failed-create cleanup. 11 injected
  mutants (state updated before commit; touched entities carried over;
  read-only guard removed; bundle-marker check removed; cleanup removed;
  corruption treated as fatal; identity check removed; manifest mutable;
  duplicate keys accepted; newer schema accepted; duplicates not withheld) —
  all killed.
- **Needs the user's eye:** `docs/12` §0/§3.2/§3.3 should be amended to match
  (manifest = identity only; Snapshot = entity list; open by path; `recover`
  folded into `open`). Not edited unilaterally — same handling as DECISION-017.

---

### DECISION-019: Document file format and durable write become one public Core module (`sealed`)

- **Milestone:** M006c (Core extension, found while designing WorkspaceService)
- **Context:** A Workspace State Document is "itself a Document"
  (`12 §0`): a mutable, fixed-name, self-validating file that must be published
  atomically. The Core already knew how — but only privately, inside
  `LocalDocumentStore` (`DocumentEnvelope`, `write_atomically`,
  `read_envelope`). A service needing the same thing could copy ~60 lines of
  *durability-critical* code (fsync, rename, digest), after which a fix such as
  TECH-DEBT-005 (directory fsync) would land in one copy and silently miss the
  other.
- **Decision:** Extract into `dataforge_storage::sealed` — `SealedFile`
  (`seal` / `to_bytes` / `from_bytes` / `verify`), `read_file`, `write_file`,
  `write_atomically` — and make `LocalDocumentStore` delegate to it (one
  implementation of "self-validating Document file" and one of "publish
  atomically or not at all", CORE-INVARIANT-018). `content_store`'s blob
  publish path is a different flow (staging area) and is left alone.
  **No format change:** the on-disk bytes were captured from the *pre-extraction*
  implementation (157 bytes, digest `595eddc6…`) and are pinned as a golden test;
  all 29 pre-existing Core tests pass unchanged (CORE-LAW-016/025).
- **Deliberate behavior change:** `write_atomically` now removes its temp file
  when a write or rename fails (best-effort). Before, a failure leaked it —
  invisible and rare for Documents, but Workspace checkpoints are frequent, so
  a full disk would have left one partial file *per failed checkpoint*, making
  the disk-full condition worse.
- **Details worth knowing:** `verify(entity)` attaches the entity and both
  digests as structured fields on `IntegrityViolation` (its `Display` shows only
  the redacted message — assert on the fields, not the string). `read_file`'s
  `NotFound` names only the file name, never the directory.
- **Tradeoffs:** The Core's public surface grew, which is a compatibility
  commitment (CORE-LAW-025) — accepted because the alternative was duplicating
  the very code that must never diverge.
- **Verification:** 8 new tests; 5 injected mutants (no temp cleanup; verify
  disabled; path leaked in `NotFound`; digest over different bytes; non-atomic
  copy instead of rename) all killed.
- **Affected Subsystems:** `core/storage` (refactor, extended); consumed by
  `services/workspace-service`.

---

### DECISION-020: Workspace state is a sealed manifest plus independently checkpointed opaque sections

- **Milestone:** M006c (`services/workspace-service`)
- **Context:** `02 §20` / `12 §3.2, §4.4`: a Workspace stores paths to Projects,
  restorable Session state, and (`02 §39`) a marker from which a crashed
  previous run is detected. `12 §4.4` types that state as `windows`,
  `layout_presets`, tabs, scroll positions, …; but the UI Layer does not exist,
  `PRJ-LAW-018` keeps transient UI state out of domain data, and `PRJ-LAW-038`
  / `PRJ-ANTI-040` forbid rewriting the whole state at each checkpoint.
- **Decision:**
  1. **Manifest** (`.dataforge/workspace.manifest`, sealed): `workspace_id`
     (UUIDv7), `created_at`, project list, shutdown marker. Strict
     (`deny_unknown_fields`); newer schema → `Compatibility`; written only
     through `sealed`.
  2. **Sections**: UI state is opaque, named, versioned by its writer, one sealed
     file each under `.dataforge/sessions/`. A checkpoint rewrites only that
     section (satisfies PRJ-LAW-038 with no journal or compaction). Checkpoints
     of *different* sections are not atomic together — interface state is
     advisory; documented.
  3. **`ProjectRef`**: validated canonical `/`-separated relative path (leading
     `..` run only; non-portable characters rejected; `serde(try_from)` so
     deserialization validates). An absolute path *inside* the root is
     relativized; outside the root it must be given relative, so leaving the
     root is always an explicit choice. Nothing absolute is ever persisted
     (PRJ-LAW-011/026).
  4. **Crash detection**: `open` records `InProgress{session}`; `close` records
     `Clean`; finding `InProgress` at open ⇒ `PreviousSession::Crashed{…}`.
     **Dropping a `Workspace` without `close` is an unclean shutdown by design.**
     Session ids are UUIDv7 (PRJ-LAW-028).
  5. **Asymmetric failure policy:** manifest problems are hard errors (identity
     and project list untrusted); *section* problems never block opening — they
     are reported as `RestoreIssue::{SectionCorrupt, SectionUnreadable,
     SessionStateUnavailable}`. Only regular files are considered sections;
     symlinks in the sessions directory are never followed. A refused open never
     rewrites the manifest (it may belong to a newer build).
  6. **Lifecycle safety:** `create` is atomic-exclusive (`create_dir` on
     `.dataforge`, so two simultaneous creates cannot both win), works in a
     populated directory (a Workspace is a folder the user already works in —
     unlike a Project Bundle), and a failed create removes only what it made.
     In-memory state is updated only after the durable write succeeds.
  7. **Deviations from `12`:** typed `WorkspaceStateDocument` fields →
     opaque sections owned by the UI layer; `open_projects` → the manifest's
     project list; `sessions/` holds one file per *section* (not a per-session
     history); no `cache/` directory yet. The crate does **not** depend on
     `project-service` (no Service→Service edge); opening Projects is
     composed by the Application layer.
  8. **Not here (M006d):** persisting the Workspace-scoped *settings layer*.
     Settings are configuration, not transient UI state, so they must **not**
     live in `sessions/` (which can be discarded without harm) — a separate file,
     decided when the Kernel wires it.
- **Reason:** Keeps the mechanism generic (as for Settings, Diagnostics,
  ProjectService) until owners exist; makes damage local (one section) and
  checkpoints cheap; makes crash detection a property of the persisted state
  rather than of a running process.
- **Alternatives Considered:** one state Document rewritten per checkpoint
  (violates PRJ-ANTI-040); an append-only checkpoint journal with compaction
  (torn-tail handling, replay, compaction — all for state that is advisory);
  reusing the domain `CommandLog` for UI checkpoints (violates PRJ-ANTI-026,
  and its entries carry a domain `SnapshotId`); typed UI fields now (the types
  would be invented before the UI exists).
- **Verification:** 51 tests + 1 doctest; 15 injected mutants, all killed.
  Verification itself found three real problems, all fixed rather than
  footnoted: (a) a stray *directory* in the sessions folder made `open` refuse the
  whole Workspace — contradicting the stated principle, so the *code* changed;
  (b) a "tampered manifest" test failed for the wrong reason (a structural
  error, not the digest) and let a digest-check-removal mutant survive — the
  tamper is now structurally valid so only the digest can catch it;
  (c) the "unreadable section" test is **vacuous when run as root** (this sandbox
  is uid 0, so mode-000 files remain readable) — the policy is therefore also
  tested deterministically through the pure `issue_for` function, and the
  chmod-based test remains for non-root CI.
- **Needs the user's eye:** `docs/12` §3.2 / §4.4 should be amended to match
  (sections; manifest-held shutdown marker; `sessions/` meaning). Not edited
  unilaterally — same handling as DECISION-017/018.

