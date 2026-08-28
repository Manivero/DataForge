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
