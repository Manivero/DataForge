# PROJECT STATE — DataForge

> This file is the project's memory. It is checked at the start of every
> engineering session and updated at the end of every milestone. If this file
> and reality disagree, this file is wrong and must be corrected in the same
> session that discovers the discrepancy.

## Completion Overview
- Overall Completion: ~11% (8 of 30 crates have real implementation; UI/TS
  layer not yet scaffolded at all)
- Phase: **Phase 1 — Foundation (MVP)** per `docs/19_ROADMAP.md` §E.20 — in progress
- Current Milestone: M005 — Infrastructure, **nearly done**: Event Bus,
  Command Bus, Logging, and Settings complete; only Diagnostics remains
- Last Updated: end of session 3 (post-Settings)
- **Verified this session** (clean workspace build): `cargo build --workspace` ✅
  `cargo test --workspace` ✅ (126 test cases across 8 real crates, 0 failed)
  `cargo clippy --workspace --all-targets -- -D warnings` ✅ (0 warnings, all 30 crates)
  `cargo fmt --all -- --check` ✅
- **A sandbox filesystem reset occurred mid-session** (see DECISION-007)
  after Logging was checkpointed but before Settings was. Recovery
  procedure worked exactly as documented: `scripts/setup-toolchain.sh` (one
  new wrinkle patched into the script itself — see below) +
  `/mnt/user-data/outputs/dataforge.zip` restore, verified against a full
  build+test+clippy+fmt pass *before* re-applying the in-flight work, then
  Settings was rewritten from this session's own prior output and
  re-verified. **`scripts/setup-toolchain.sh` now disables a NodeSource apt
  source** that isn't in this project's network allow-list and was making
  `apt-get update` abort entirely before reaching the Ubuntu mirrors the
  script actually needs — a latent issue in the recovery procedure itself,
  now fixed for future resets.
- **Operational note:** see `DECISION_LOG.md` DECISION-007 for the recurring
  sandbox filesystem reset issue and the recovery procedure
  (`scripts/setup-toolchain.sh` + last checkpoint in
  `/mnt/user-data/outputs/dataforge.zip`). Checkpoint immediately after every
  verified milestone.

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
      asserted)

## In-Progress Milestones
- [~] M005: Infrastructure (`02_ARCHITECTURE.md` §9/§10/§22/§23/§24)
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
  - [ ] Diagnostics (health checks, `§24`)

## Pending Milestones (in dependency order)
- [ ] M006: Application Kernel + Workspace Manager + Project System skeleton (`02_ARCHITECTURE.md` §7/§19/§20, `12_PROJECT_SYSTEM.md`) — also decides whether Command Bus and DocumentStore share a `CommandLog` instance (DECISION-011) and resolves TECH-DEBT-007 (multi-Document atomic commits)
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
  Buffer-based (not streaming) staging and single-Document-per-Snapshot
  scope are tracked as TECH-DEBT-006/007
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
- Diagnostics (Infrastructure): 0% (crate stubbed only)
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
- `dataforge_storage::{DocumentStore, LocalDocumentStore, StagedDocument, VerifiedDocument, CommitReceipt, SnapshotRecord}`
- `dataforge_event_bus::{EventBus, EventSubscription, BackpressurePolicy, DomainEvent, SecurityEvent, DiagnosticEvent}`
- `dataforge_command_bus::{CommandBus, CommandHandler, CommandRequest, HandlerOutcome, CommandOutcome}`
- `dataforge_logging::{LoggingConfig, LoggingHandle, build, init, redact_path}`
- `dataforge_settings::{SettingsResolver, SettingsLayer, SettingDeclaration, AllowedScopes, TargetScope, ResolvedSetting, RolledBackOverride, Validator}`

## Implemented File Formats
- none yet (Storage Layer file format is internal/content-addressed, not a
  user-facing document format — those arrive with Project System, M006)

## Test Coverage (this workspace only; not yet measured with cargo-llvm-cov — TECH-DEBT-003)
- Unit tests: 126 across `common` (17), `core/data-model` (17 unit + 1
  property), `core/command-log` (8), `core/storage` (17),
  `infrastructure/event-bus` (11), `infrastructure/command-bus` (12),
  `infrastructure/logging` (20), `infrastructure/settings` (22), all passing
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
