# PROJECT STATE — DataForge

> This file is the project's memory. It is checked at the start of every
> engineering session and updated at the end of every milestone. If this file
> and reality disagree, this file is wrong and must be corrected in the same
> session that discovers the discrepancy.

## Completion Overview
- Overall Completion: ~6% (4 of 30 crates have real implementation)
- Phase: **Phase 1 — Foundation (MVP)** per `docs/19_ROADMAP.md` §E.20 — in progress
- Current Milestone: M003 — Storage Layer, **done for its stated scope**
  (`core/command-log` pulled forward from M004 and done alongside it — see
  `DECISION_LOG.md` for why the two turned out to be tightly coupled)
- Last Updated: end of session 2
- **Verified this session** (clean workspace build): `cargo build --workspace` ✅
  `cargo test --workspace` ✅ (61 test cases across 4 real crates, 0 failed)
  `cargo clippy --workspace --all-targets -- -D warnings` ✅ (0 warnings)
  `cargo fmt --all -- --check` ✅
- **Operational note:** this session's sandbox lost its entire working
  directory twice, unprompted. See `DECISION_LOG.md` DECISION-007 and
  `scripts/setup-toolchain.sh`. Checkpoints are now delivered immediately
  after each verified milestone, before further polish.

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

## Pending Milestones (in dependency order)
- [ ] M005: Infrastructure — Event Bus, Command Bus, Logging, Settings, Diagnostics (`02_ARCHITECTURE.md` §9/§10/§22/§23/§24)
- [ ] M006: Application Kernel + Workspace Manager + Project System skeleton (`02_ARCHITECTURE.md` §7/§19/§20, `12_PROJECT_SYSTEM.md`)
- [ ] M007: Operation Engine (`dataforge-operation-engine`) — `Operation` trait, registry, first Core operations (Base64, Hex, SHA-256) (`06_OPERATION_ENGINE.md`); also resolves TECH-DEBT-002 (DerivationRecord) and TECH-DEBT-006 (streaming stage)
- [ ] M008: Workflow Engine — Graph/Node/Edge model, validation, topological execution plan (`07_WORKFLOW_ENGINE.md`)
- [ ] M009: Execution Engine — scheduling, cancellation (`06_OPERATION_ENGINE.md` §5, `02_ARCHITECTURE.md` §14)
- [ ] M010: Viewer Engine + first Viewer (Hex) contracts (`11_VIEWER_SYSTEM.md`)
- [ ] M011: AI Engine skeleton — Provider trait, Safety Layer stubs (`10_AI_SYSTEM.md`)
- [ ] M012: Plugin SDK + Plugin Engine — WASM/WASI sandbox, Capability broker (`08_PLUGIN_SDK.md`, `14_SECURITY.md`)
- [ ] M013+: External Tools, UI (TypeScript/Tauri), remaining Viewers, Marketplace, polish, optimization

Note: M006 (Project System) also resolves TECH-DEBT-007 (multi-Document
atomic commits) — `DocumentStore::commit` will need a `Vec<StagedDocument>`
signature once Project System needs to commit more than one Document at once.

## Blocked Milestones
- none currently

## Implemented Subsystems
- Common primitives (`common`): Milestone 1 scope complete — `InstanceId`
  (UUIDv7), `CapabilityId` (UUIDv5), `ContentDigest` (BLAKE3), `UtcTimestamp`,
  17 unit tests + 1 doctest, all passing
- Core Data Model (`core/data-model`): `DataType` (+ compatibility matrix
  matching `06_OPERATION_ENGINE.md` §8.2 exactly), `CoreError` hierarchy
  (now with `new()`/`with_*` constructors for cross-crate use),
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
- Infrastructure (Event Bus / Command Bus / Logging / Settings / Diagnostics): 0% (crates stubbed only)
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
- `dataforge_data_model::error::{CoreError, ValidationError, IntegrityViolation, CompatibilityIssue, StorageError, Conflict, BugId}` (each non_exhaustive type now has `new()`/`with_*` constructors)
- `dataforge_command_log::{CommandLog, FileCommandLog, CommandLogEntry}`
- `dataforge_storage::{ContentStore, LocalContentStore, StagedSlice, DataSliceRef, ByteRange, ByteView}`
- `dataforge_storage::{DocumentStore, LocalDocumentStore, StagedDocument, VerifiedDocument, CommitReceipt, SnapshotRecord}`

## Implemented File Formats
- none yet (Storage Layer not implemented)

## Test Coverage (this workspace only; not yet measured with cargo-llvm-cov — TECH-DEBT-003)
- Unit tests: 60 across `common` (17), `core/data-model` (17 unit + 1 property),
  `core/command-log` (8), `core/storage` (17), all passing
- Integration tests: none as a separate `tests/` dir yet, but
  `core/storage`'s tests exercise real cross-crate integration (Storage +
  Command Log + real filesystem over a temp dir, not mocked — per
  `docs/17_CODE_STANDARDS.md` §I.27.1)
- Property tests: 1 (`dataforge_data_model::data_type` — `is_compatible` is
  reflexive for arbitrary text encodings)
- Doctests: 1 (the `define_instance_id!` macro example), passing
- Recovery-correctness tests (not a formal category in `16_TESTING.md` yet,
  but load-bearing): gap-free sequencing across process restart, HEAD
  reconstruction from the Command Log across restart, prepared-but-
  uncommitted exclusion, on-disk corruption detection, idempotent commit
- Benchmarks: none yet (nothing perf-sensitive exists yet to benchmark)

## Documentation Status
- Docs synced: Yes — `docs/` is a verbatim copy of the 23 authoritative source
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
