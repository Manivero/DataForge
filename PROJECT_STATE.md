# PROJECT STATE — DataForge

> This file is the project's memory. It is checked at the start of every
> engineering session and updated at the end of every milestone. If this file
> and reality disagree, this file is wrong and must be corrected in the same
> session that discovers the discrepancy.

## Completion Overview
- Overall Completion: ~14% (11 of 30 crates have real implementation; UI/TS
  layer not yet scaffolded at all)
- Phase: **Phase 1 — Foundation (MVP)** per `docs/19_ROADMAP.md` §E.20 — in progress
- Current Milestone: **M006 in progress**, split into sub-milestones
  (DECISION-017): **M006a done** (Core: multi-Document atomic commits,
  resolves TECH-DEBT-007); **M006b done** (ProjectService, DECISION-018);
  **M006c done** (WorkspaceService + Core `sealed` module, DECISION-019/020);
  next M006d Application layer + Kernel
- Last Updated: end of session 3 (post-M006c)
- **Verified this session** (clean workspace build): `cargo build --workspace` ✅
  `cargo test --workspace` ✅ (260 test cases incl. 2 doctests, across 11 real crates, 0 failed)
  `cargo clippy --workspace --all-targets -- -D warnings` ✅ (0 warnings, all 30 crates)
  `cargo fmt --all -- --check` ✅
- **Three sandbox filesystem resets occurred this session** (see
  DECISION-007). Each was recovered with the documented procedure:
  `scripts/setup-toolchain.sh` + restore of
  `/mnt/user-data/outputs/dataforge.zip`, verified against a full
  build+test pass *before* any in-flight work was re-applied. The one new
  lesson: `scripts/setup-toolchain.sh` now disables a NodeSource apt
  source that isn't in this project's network allow-list and was making
  `apt-get update` abort before it reached the Ubuntu mirrors the script
  actually needs. **Operational rule that paid off every time:**
  checkpoint to `/mnt/user-data/outputs/` the moment a crate is verified,
  *before* starting the next piece of work — two of the three resets hit
  while uncheckpointed work was in flight, and that work was cheap to redo
  only because it had been written out in full in the conversation.
- **Operational note:** see `DECISION_LOG.md` DECISION-007 for the full
  recovery procedure.

## Completed Milestones
- [x] M001: Foundation — workspace scaffold (30 crates), toolchain, lint policy, docs synced, CI authored
- [x] M002: Core Data Model (`dataforge-data-model`) — `DataType` + compatibility
      matrix, `CoreError` hierarchy, `DataSliceMetadata`, Core entity ids
      (`DataSliceId`/`DocumentId`/`SnapshotId`/`CommandId` — the last one
      added in M003 once its cross-crate need became clear)
- [x] M003: Storage Layer + Command Log (`dataforge-storage`,
      `dataforge-command-log`) — `ContentStore`/`LocalContentStore`
      (content-addressed, deduplicating, mmap-backed reads),
      `DocumentStore`/`LocalDocumentStore` (full write-ahead commit
      protocol, digest verification, read-only degraded mode),
      `CommandLog`/`FileCommandLog` (append-only, two-phase, gap-free
      sequencing, crash-safe recovery semantics — proven by tests, not just
      asserted). **M004 (originally "Storage Layer") was pulled forward and
      merged into M003** because the Command Log is a hard dependency of
      `DocumentStore`'s commit protocol; there is no separate M004.
- [x] M005: Infrastructure (`02_ARCHITECTURE.md` §9/§10/§22/§23/§24)
  - [x] Event Bus (`dataforge-event-bus`) — generic `EventBus<E>` engine;
        `DomainEvent`/`SecurityEvent` (blocking, bounded), `DiagnosticEvent`
        (drop-oldest); see DECISION-010
  - [x] Command Bus (`dataforge-command-bus`) — `CommandHandler` dispatch,
        unconditional Command Log audit trail, Undo/Redo stacks with
        CORE-LAW-008 contract enforcement; see DECISION-011
  - [x] Logging (`dataforge-logging`) — structured JSON via `tracing`,
        non-blocking bounded delivery to a background writer thread,
        hand-rolled size+count log rotation (DECISION-012), explicit
        shutdown-flag lifecycle (DECISION-013), path redaction helper
  - [x] Settings (`dataforge-settings`) — Default < Global < Workspace
        layered resolution, non-silent invalid-override rollback,
        `AllowedScopes` enforced on both read and write, no concrete
        `WorkspaceId` needed (DECISION-014)
  - [x] Diagnostics (`dataforge-diagnostics`) — generic `HealthRegistry`,
        `MetricsRegistry` (Counter/Gauge/LatencyRecorder with p50/p95/p99),
        redacted `CrashReport` + opt-in `install_panic_hook`; no concrete
        checks/metrics baked in (DECISION-015)

- [x] M006a: Core Layer — multi-Document atomic commits (resolves
      TECH-DEBT-007; DECISION-016). `DocumentStore::commit_snapshot` +
      `read_snapshot`; single-Document `commit` is now a wrapper over the one
      commit path; fault-injection-verified all-or-nothing
- [x] M006b: `ProjectService` (`services/project-service`; DECISION-018).
      create / open-with-integrity-verification / atomic multi-entity save /
      history over Core Documents + Snapshots. Manifest is an identity-only
      entity; the Snapshot membership list is the entity list (deviates from
      `12` §3.2 for a structural reason, see DECISION-018). 43 tests, 11/11
      injected mutants killed. New debt: TECH-DEBT-008/009/010/011
- [x] M006c: `WorkspaceService` (`services/workspace-service`; DECISION-019/020).
      Core extension first: the Document file format + durable atomic write
      extracted into one public module `dataforge_storage::sealed` (no format
      change — golden fixture captured from the old code; 29 pre-existing Core
      tests unchanged; temp file now removed on failed write). Then: sealed
      manifest (identity, project list as portable relative `ProjectRef`s,
      shutdown marker), opaque named UI-state sections checkpointed one file at a
      time, crash detection (`PreviousSession::{FirstRun,Clean,Crashed}`),
      atomic-exclusive create. 51 tests + doctest; 15/15 mutants killed (+5/5 on
      `sealed`). New debt: TECH-DEBT-012/013, amended 005/009

## Pending Milestones (in dependency order)
- [ ] M006d: Application layer (`app/project-system`, `app/workspace-manager`, `app/kernel`) — orchestration, Kernel bootstrap/shutdown state machine (§7), clean-shutdown marker + crash detection (§39); wires Settings layers to Documents and decides Command Bus / DocumentStore log sharing (DECISION-011, DECISION-014); **must hold exactly one `Project` handle per Bundle** (TECH-DEBT-009)
      **M006c hand-off requirements:** hold exactly one `Workspace` handle per
      Workspace and one `Project` handle per Bundle (TECH-DEBT-009); on open,
      consume `Workspace::previous_session()` — `Crashed` ⇒ open each project
      (read-only + `IntegrityReport` on damage) and present a recovery summary;
      call `Workspace::close()` on orderly shutdown (dropping = crash signal);
      persist the Workspace-scoped settings layer in a file *separate from*
      `sessions/` (configuration is not transient UI state, PRJ-LAW-018)
- [ ] M007: Operation Engine (`dataforge-operation-engine`) — `Operation` trait, registry, first Core operations (Base64, Hex, SHA-256) (`06_OPERATION_ENGINE.md`); also resolves TECH-DEBT-002 (DerivationRecord) and TECH-DEBT-006 (streaming stage)
- [ ] M008: Workflow Engine — Graph/Node/Edge model, validation, topological execution plan (`07_WORKFLOW_ENGINE.md`)
- [ ] M009: Execution Engine — scheduling, cancellation (`06_OPERATION_ENGINE.md` §5, `02_ARCHITECTURE.md` §14)
- [ ] M010: Viewer Engine + first Viewer (Hex) contracts (`11_VIEWER_SYSTEM.md`)
- [ ] M011: AI Engine skeleton — Provider trait, Safety Layer stubs (`10_AI_SYSTEM.md`)
- [ ] M012: Plugin SDK + Plugin Engine — WASM/WASI sandbox, Capability broker (`08_PLUGIN_SDK.md`, `14_SECURITY.md`)
- [ ] M013+: External Tools, UI (TypeScript/Tauri), remaining Viewers, Marketplace, polish, optimization

## Blocked Milestones
- none currently

## Implemented Subsystems
- Common primitives (`common`): Milestone 1 scope complete — `InstanceId`
  (UUIDv7), `CapabilityId` (UUIDv5), `ContentDigest` (BLAKE3), `UtcTimestamp`,
  17 unit tests + 1 doctest, all passing
- Core Data Model (`core/data-model`): `DataType` (+ compatibility matrix
  matching `06_OPERATION_ENGINE.md` §8.2 exactly), `CoreError` hierarchy
  (with `new()`/`with_*` constructors for cross-crate use),
  `DataSliceMetadata`, `DataSliceId`/`DocumentId`/`SnapshotId`/`CommandId`;
  18 unit tests + 1 property test, all passing. `DerivationRecord` and
  Unicode-normalized canonical serialization still NOT implemented
  (TECH-DEBT-002, TECH-DEBT-001 narrowed)
- Command Log (`core/command-log`): `CommandLog` trait + `FileCommandLog` —
  append-only JSONL, two-phase prepared/committed, gap-free sequencing
  proven across process restarts by test; 8 tests, all passing
- Storage Engine (`core/storage`): `ContentStore`/`LocalContentStore`
  (content-addressed, deduplicating, mmap-backed reads, on-disk corruption
  detection) and `DocumentStore`/`LocalDocumentStore` (full write-ahead
  commit protocol, digest verification, Conflict on precondition mismatch,
  HEAD reconstructed from the Command Log not a separate file, read-only
  degraded mode for tampered Documents); 17 tests, all passing.
  Multi-Document atomic Snapshots with structural sharing (M006a,
  DECISION-016) — 29 tests incl. fault injection. Buffer-based (not
  streaming) staging is tracked as TECH-DEBT-006
- Event Bus (`infrastructure/event-bus`): generic `EventBus<E>` +
  `EventSubscription<E>` over `mpsc` (Blocking) or `broadcast`
  (DropOldest, transparently skipping `Lagged`); `DomainEvent`,
  `SecurityEvent` (Blocking, hard-coded), `DiagnosticEvent` (DropOldest,
  hard-coded) generated from one macro; 11 tests (backpressure-by-timeout,
  dropped-subscriber pruning, fan-out, no-subscriber no-hang), all passing.
  No concrete event *variants* yet — none of Workflow/Plugin/AI Engines
  exist yet to publish them (expected sequencing, not a gap)
- Command Bus (`infrastructure/command-bus`): `CommandBus` — action-keyed
  `CommandHandler` dispatch, unconditional audit trail via its own
  `CommandLog` instance (DECISION-011), Undo/Redo stacks with
  CORE-LAW-008's reversible-contract enforced by construction (the
  `Executed` enum makes "reversible but no inverse" unrepresentable rather
  than checked-then-`expect()`ed); 12 tests (dispatch, missing-handler,
  contract violation, audit-trail durability, undo, redo, empty-stack
  errors, redo invalidation on new command, multi-command composition,
  introspection), all passing
- Logging (`infrastructure/logging`): `build()`/`init()` produce a
  JSON-structured `tracing` subscriber writing through a bounded,
  non-blocking channel to a dedicated background thread (`std::thread`, not
  Tokio — logging must work before the runtime starts and during panic
  unwinding); hand-rolled `SizeRotatingFile` for size+count rotation
  (DECISION-012, since `tracing-appender` only rotates by time);
  `LoggingHandle` shutdown is an explicit `AtomicBool` flag polled at 10ms,
  not channel-refcount disconnection (DECISION-013 — the refcount approach
  hung every test, since `tracing_subscriber`'s `MakeWriter` clones the
  writer on every event and those clones outlive `LoggingHandle`
  unpredictably); `redact_path()` helper for the §23 privacy requirement;
  20 tests (rotation policy in isolation, async delivery under saturation,
  flush-on-drop, a *surviving writer clone* not preventing shutdown,
  level filtering, end-to-end rotation), all passing
- Settings (`infrastructure/settings`): `SettingsResolver` — Default <
  Global < Workspace layered resolution; `SettingsLayer` is a
  storage-mechanism-agnostic (JSON, deterministic key order) key-value
  override set that the Application Kernel will connect to
  `DocumentStore` (DECISION-011's pattern, reapplied); `AllowedScopes`
  (GlobalOnly/WorkspaceOnly/Both) enforced on *both* read and write
  (DECISION-014); invalid overrides are rolled back to the next-lower tier
  and reported as data, never applied silently and never logged directly
  (Infrastructure components don't depend on each other); no concrete
  `WorkspaceId` type needed — the Workspace layer is tracked as
  "loaded or not," identity left to the caller (DECISION-014); 22 tests
  (layer round-trip, deterministic serialization, 3-tier priority,
  rollback on invalid/disallowed-scope values at both layers, write-time
  validation, scope enforcement in both directions, redeclaration), all
  passing
- Diagnostics (`infrastructure/diagnostics`): `HealthRegistry` (register
  `HealthCheck` trait objects by name, run all sequentially, aggregate to
  worst-case `HealthStatus`); `MetricsRegistry` (get-or-create named
  `Counter`/`Gauge`/`LatencyRecorder`, point-in-time `MetricsSnapshot` with
  named `LatencyPercentiles { p50, p95, p99 }` — a positional 3-tuple was
  replaced after clippy's `type_complexity` flagged it); `CrashReport` +
  `install_panic_hook` (redacted panic snapshot, installation is an
  explicit caller decision); synchronous `std::sync` primitives so metrics
  work from any context; no concrete checks or metric names baked in
  (DECISION-015); 18 tests including a single consolidated test for the
  process-global panic hook (see DECISION-015's testing learning), all
  passing
- Project Service (`services/project-service`): create / open / save /
  history. `ProjectService` (stateless entry point), `Project` handle,
  `EntityKey` (validated, no `Deserialize`), `EntityChange::{Put,Remove}`,
  `PortabilityClass`, `ProjectId`, `IntegrityReport`/`IntegrityIssue`.
  Opens read-only with a report on entity-level damage, hard-errors on
  unknowable identity; failed saves leave the handle unchanged; failed
  creates clean up after themselves. 43 tests (DECISION-018). Not yet:
  export/import, writer exclusion (TECH-DEBT-009), lazy open (TECH-DEBT-008),
  `reference`-class dependency resolution
- Workspace Service (`services/workspace-service`): `WorkspaceService`
  (create / open), `Workspace` handle (`add_project` / `remove_project`,
  `checkpoint` / `section` / `sections`, `previous_session`, `restore_issues`,
  `close`), `ProjectRef` (validated portable relative path), `WorkspaceId`,
  `SessionId`, `PreviousSession`, `RestoreIssue`, `SectionRecord`. Section
  problems never block opening; manifest problems are hard errors; symlinks in
  the sessions dir are never followed. 51 tests + doctest (DECISION-020). Not
  yet: settings-layer persistence (M006d), writer exclusion (TECH-DEBT-009),
  section size caps (TECH-DEBT-013)
- Core `sealed` module (`core/storage/src/sealed.rs`): `SealedFile`,
  `read_file`, `write_file`, `write_atomically` — the single definition of a
  self-validating Document file and of atomic publish (DECISION-019)
- Application Layer (Kernel / Workspace Manager / Project System): 0% (crates stubbed only)
- Operation Engine: 0% (crate stubbed only)
- Workflow Engine: 0% (crate stubbed only)
- Execution Engine: 0% (crate stubbed only)
- Viewer Engine: 0% (crate stubbed only)
- Plugin Engine / Plugin SDK: 0% (crates stubbed only, SDK crate named
  `dataforge-sdk` per DECISION-005)
- AI Engine: 0% (crate stubbed only)
- External Tools: 0% (not yet scaffolded — deferred to its own milestone)
- UI Layer (TypeScript): 0% (not yet scaffolded — see `ui/README.md`)

## Implemented Public APIs
- `dataforge_common::{InstanceId, CapabilityId, ContentDigest, UtcTimestamp}`
- `dataforge_common::define_instance_id!` macro
- `dataforge_data_model::{DataType, TextEncoding, CsvDialect, ImageFormat, AudioFormat, TableSchema, ColumnDescriptor}`
- `dataforge_data_model::{DataSliceId, DocumentId, SnapshotId, CommandId, DataSliceMetadata, ProvenanceSource}`
- `dataforge_data_model::error::{CoreError, ValidationError, IntegrityViolation, CompatibilityIssue, StorageError, Conflict, BugId}` (each non_exhaustive type has `new()`/`with_*` constructors)
- `dataforge_command_log::{CommandLog, FileCommandLog, CommandLogEntry}`
- `dataforge_storage::{ContentStore, LocalContentStore, StagedSlice, DataSliceRef, ByteRange, ByteView}`
- `dataforge_storage::{DocumentStore, LocalDocumentStore, StagedDocument, VerifiedDocument, CommitReceipt, SnapshotRecord, SnapshotContents, SnapshotCommit}`
- `dataforge_event_bus::{EventBus, EventSubscription, BackpressurePolicy, DomainEvent, SecurityEvent, DiagnosticEvent}`
- `dataforge_command_bus::{CommandBus, CommandHandler, CommandRequest, HandlerOutcome, CommandOutcome}`
- `dataforge_logging::{LoggingConfig, LoggingHandle, build, init, redact_path}`
- `dataforge_settings::{SettingsResolver, SettingsLayer, SettingDeclaration, AllowedScopes, TargetScope, ResolvedSetting, RolledBackOverride, Validator}`
- `dataforge_diagnostics::{HealthRegistry, HealthCheck, HealthReport, HealthStatus, MetricsRegistry, MetricsSnapshot, LatencyPercentiles, Counter, Gauge, LatencyRecorder, CrashReport, install_panic_hook}`

## Implemented File Formats
- none yet (Storage Layer file format is internal/content-addressed, not a
  user-facing document format — those arrive with Project System, M006)

## Test Coverage (this workspace only; not yet measured with cargo-llvm-cov — TECH-DEBT-003)
- Tests: 260 total incl. 2 doctests (sum of every `test result`); per crate: `services/workspace-service` (51 + 1 doctest), `services/project-service` (43 + 1 doctest), `common` (17), `core/data-model` (17 unit + 1
  property), `core/command-log` (8), `core/storage` (37; 29 + 8 for `sealed`),
  `infrastructure/event-bus` (11), `infrastructure/command-bus` (12),
  `infrastructure/logging` (20), `infrastructure/settings` (22),
  `infrastructure/diagnostics` (18), all passing
- Integration tests: none as a separate `tests/` dir yet, but
  `core/storage`'s, `infrastructure/command-bus`'s, and
  `infrastructure/logging`'s tests exercise real cross-crate integration
  (real filesystem over a temp dir, not mocked — per
  `docs/17_CODE_STANDARDS.md` §I.27.1)
- Property tests: 1 (`dataforge_data_model::data_type` — `is_compatible` is
  reflexive for arbitrary text encodings)
- Doctests: 1 (the `define_instance_id!` macro example), passing
- Recovery-correctness tests (not a formal category in `16_TESTING.md` yet,
  but load-bearing): gap-free sequencing across process restart, HEAD
  reconstruction from the Command Log across restart, prepared-but-
  uncommitted exclusion, on-disk corruption detection, idempotent commit,
  Command Bus audit trail durable independent of Undo/Redo state, Logging
  writer-thread shutdown never hanging even with a surviving writer clone
- Benchmarks: none yet (nothing perf-sensitive exists yet to benchmark)

## Documentation Status
- Docs synced: Yes — `docs/` is a verbatim copy of the 24 authoritative source
  documents as of this session; no drift
- Pending doc updates: none this session (all new code is newly documented,
  not documenting-after-the-fact)

## Open Decisions Awaiting the User
- **Spec discrepancy to resolve (found during M006 planning, DECISION-017):**
  `docs/12_PROJECT_SYSTEM.md` §3.1/§3.3 shows the Application Layer's Project
  System depending directly on Storage, contradicting
  `docs/02_ARCHITECTURE.md` §5 (Application → Service only) and §4/§8
  (`Project System → ProjectService → Core`). Implementation follows `02`.
  Suggested minimal fix to `12`: redraw §3.1 as `Project System →
  ProjectService → Storage API` and reword §3.3's "Application Layer над
  Core §3". Not edited unilaterally.
- **Further `12` deviations (found during M006b, DECISION-018):** §0/§3.2 puts
  an *entity list* in `manifest.document`, but the Snapshot's membership list
  already is that list and a manifest cannot name `DocumentId`s minted by its
  own commit — manifest is identity-only here. §3.3 `open(id: ProjectId)` →
  implemented as open-by-path (Workspace stores paths, `02` §20); `recover`
  is subsumed by `open` (Core replays committed log; open verifies); `close`
  omitted (Drop); `import`/`export` deferred. Suggested fix to `12`: amend
  those sections to match. Not edited unilaterally.
- **Workspace deviations from `12` (found during M006c, DECISION-020):**
  §4.4's typed `WorkspaceStateDocument` fields (`windows`, `layout_presets`,
  tabs, …) are implemented as opaque, UI-owned *sections* (the UI layer does
  not exist and PRJ-LAW-018 separates transient UI state); `open_projects` is
  the manifest's project list; the §0/§3.2 `sessions/*` directory holds one file
  per *section* rather than per-session history; the `02 §39` shutdown marker
  lives in the manifest; no `cache/` yet. Suggested fix to `12`: amend §3.2/§4.4
  to match. Not edited unilaterally.
- **License**: no license is specified anywhere in `docs/`. `Cargo.toml` sets
  `publish = false` and omits a `license` field rather than inventing a
  choice. This is a business decision, not an engineering one.
- **Repository URL**: `Cargo.toml` `repository` field is a placeholder
  (`https://example.invalid/dataforge`).

## Toolchain (this sandbox)
- `rustc 1.85.1`, `cargo 1.85.1`, `rustfmt 1.8.0`, `clippy 0.1.85` — installed
  via `apt` from `archive.ubuntu.com` (network allow-list has no
  `static.rust-lang.org`/`rustup`, so `rustup` was not usable; the
  Ubuntu-packaged toolchain was used instead). This also resolves the
  `rustc ≥ 1.85` floor that Tauri v2 will need once the UI milestone starts.
