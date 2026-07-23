# PROJECT STATE — DataForge

> This file is the project's memory. It is checked at the start of every
> engineering session and updated at the end of every milestone. If this file
> and reality disagree, this file is wrong and must be corrected in the same
> session that discovers the discrepancy.

## Completion Overview
- Overall Completion: ~3% (2 of 30 crates have real implementation; the
  remaining 28 are declared-but-empty per the target architecture, which is
  itself ~100% declared)
- Phase: **Phase 1 — Foundation (MVP)** per `docs/19_ROADMAP.md` §E.20 — in progress
- Current Milestone: M002 — Core Data Model (`core/data-model`) — first
  slice complete and verified; `DerivationRecord` and canonical
  serialization explicitly deferred (see `TECH_DEBT.md` TECH-DEBT-001/002)
- Last Updated: end of session 1
- **Verified this session** (clean rebuild from `cargo clean`):
  `cargo build --workspace` ✅ · `cargo test --workspace` ✅ (58/58 test
  binaries `ok`, 35 individual test cases, 0 failed) ·
  `cargo clippy --workspace --all-targets -- -D warnings` ✅ (0 warnings) ·
  `cargo fmt --all -- --check` ✅ · `cargo doc --workspace --no-deps` with
  `-D rustdoc::broken_intra_doc_links` ✅

## Completed Milestones
- [x] M001: Foundation — workspace scaffold (30 crates declared per
      `docs/02_ARCHITECTURE.md` §32), toolchain (Rust 1.85.1 installed and
      verified), lint policy, docs synced in-repo, CI pipeline authored
- [x] M002 (first slice): Core Data Model (`dataforge-data-model`) —
      `DataType` + compatibility matrix, `CoreError` hierarchy,
      `DataSliceMetadata` + Core entity ids. `DerivationRecord` and
      canonical serialization remain open (tracked as tech debt, not silently
      dropped) — M002 is not being marked fully Done for that reason; see
      Feature Completion below.

## Pending Milestones (in dependency order)
- [ ] M003: Storage Layer (`dataforge-storage`) — ContentStore/DocumentStore, atomic write-ahead commit, mmap read (`05_CORE_ENGINE.md` §3–5)
- [ ] M004: Command Log (`dataforge-command-log`) — append-only, gap-free sequence numbers (`05_CORE_ENGINE.md` §7, CORE-INVARIANT-003/009)
- [ ] M005: Infrastructure — Event Bus, Command Bus, Logging, Settings, Diagnostics (`02_ARCHITECTURE.md` §9/§10/§22/§23/§24)
- [ ] M006: Application Kernel + Workspace Manager + Project System skeleton (`02_ARCHITECTURE.md` §7/§19/§20, `12_PROJECT_SYSTEM.md`)
- [ ] M007: Operation Engine (`dataforge-operation-engine`) — `Operation` trait, registry, first Core operations (Base64, Hex, SHA-256) (`06_OPERATION_ENGINE.md`)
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
- Core Data Model (`core/data-model`): first-slice complete — `DataType`
  (+ compatibility matrix matching `06_OPERATION_ENGINE.md` §8.2 exactly),
  `CoreError` hierarchy, `DataSliceMetadata`, `DataSliceId`/`DocumentId`/
  `SnapshotId`; 17 unit tests + 1 property test, all passing.
  `DerivationRecord` and canonical serialization NOT yet implemented
  (TECH-DEBT-002, TECH-DEBT-001) — this is why M002 is "first slice", not "done"
- Storage Engine: 0% (crate stubbed only)
- Command Log: 0% (crate stubbed only)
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
- `dataforge_data_model::error::{CoreError, ValidationError, IntegrityViolation, CompatibilityIssue, StorageError, Conflict, BugId}`

## Implemented File Formats
- none yet (Storage Layer not implemented)

## Test Coverage (this workspace only; not yet measured with cargo-llvm-cov — TECH-DEBT-003)
- Unit tests: 34 across `common` (17) and `core/data-model` (16 unit + 1 property), all passing
- Integration tests: none yet (nothing crosses a crate boundary yet — there
  is nothing to integration-test until Storage depends on Data Model)
- Property tests: 1 (`dataforge_data_model::data_type` — `is_compatible` is
  reflexive for arbitrary text encodings)
- Doctests: 1 (the `define_instance_id!` macro example), passing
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
