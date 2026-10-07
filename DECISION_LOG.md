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
