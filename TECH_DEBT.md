# Technical Debt Register

Every compromise made during implementation is logged here at the moment
it's made, per the operator's Master Prompt. An item is removed only by
actually resolving it, not by editing the priority down.

---

### TECH-DEBT-001: Canonical serialization not yet implemented
- **Created:** Milestone 1/2
- **Milestone:** M002 Core Data Model
- **Reason:** `docs/08_PLATFORM_GOVERNANCE.md` §2.3 requires a *canonical*
  serialization (ordered map keys, normalized Unicode, single numeric
  representation) for anything feeding a digest, signature, or cache key.
  `serde_json`'s default behavior preserves struct field declaration order
  (deterministic for structs) but does **not** canonicalize map/HashMap key
  order, Unicode normalization, or numeric representation.
- **Impact:** `serde_json::to_vec`/`to_string` on any type in this workspace
  MUST NOT be used to compute a digest, signature, or cache key until this is
  resolved. No current code does this yet, so the impact today is zero, but
  the guard-rail doesn't exist yet either — nothing currently stops a future
  contributor from doing it wrong.
- **Priority:** High (blocks correct Storage/Command-Log implementation).
- **Owner:** whoever implements `core/storage` (Milestone 3).
- **Removal strategy:** implement a `dataforge_data_model::canonical` module
  (or a small dedicated crate) providing `to_canonical_bytes(&impl Serialize)
  -> Vec<u8>` with sorted keys and NFC-normalized strings, and make
  `ContentDigest::of` unreachable from arbitrary serializable data except
  through it.
- **Target phase:** Phase 1 (MVP), before Storage Layer is considered done.
- **Interest:** every day this is deferred, it's more likely something reaches
  for `serde_json` directly for a hash input "just this once."

---

### TECH-DEBT-002: `DerivationRecord` / provenance chain not yet modeled
- **Created:** Milestone 2
- **Milestone:** M002 Core Data Model
- **Reason:** `docs/05_CORE_ENGINE.md` §2.2 requires every derived `DataSlice`
  to carry a `DerivationRecord` (input digests, `OperationId`, canonical
  parameters, output digest, `ExecutionCapsule` reference). Modeling this
  correctly requires `OperationId` (owned by the not-yet-implemented
  Operation Engine) and `ExecutionCapsule` (`08_PLATFORM_GOVERNANCE.md` §2.2,
  which itself references Plugin SDK versions). Implementing a placeholder
  now risked getting the shape wrong and having to break it later.
- **Impact:** `DataSliceMetadata` in this milestone has no `derivation`
  field yet. No provenance chain exists yet — acceptable only because no
  Operation exists yet to produce a derived slice.
- **Priority:** High — this is required before Milestone 7 (Operation
  Engine) can be considered done, since OP-LAW-001..030 and
  CORE-INVARIANT-014 depend on it.
- **Owner:** whoever implements `engines/operation` (Milestone 7).
- **Removal strategy:** add `DerivationRecord` and `ExecutionCapsuleRef` to
  `core/data-model` once `OperationId` exists, then add the (non-optional)
  field to `DataSliceMetadata` for any slice whose `source` is derived.
- **Target phase:** Phase 1 (MVP).
- **Interest:** low right now (nothing depends on it yet); rises sharply
  once Operation Engine exists.

---

### TECH-DEBT-003: No `cargo-audit` / `cargo-deny` in this sandbox
- **Created:** Milestone 1
- **Milestone:** M001 Foundation
- **Reason:** Neither is available as an Ubuntu package in this sandbox's
  allow-listed repositories, and installing them via `cargo install` compiles
  from source (slow, and not verified this session). The CI workflow
  (`.github/workflows/ci.yml`) references them as commented-out steps rather
  than pretending they ran.
- **Impact:** Supply-chain gates from `docs/14_SECURITY.md` §16 and
  `docs/17_CODE_STANDARDS.md` §I.28.1/§J.31 are not yet enforced anywhere,
  local or CI.
- **Priority:** High before any dependency beyond this milestone's short
  list is added.
- **Owner:** whoever sets up real CI infra (GitHub Actions has network
  access this sandbox doesn't; `cargo-audit`/`cargo-deny` install cleanly
  there).
- **Removal strategy:** uncomment the CI steps once verified in an
  environment with `crates.io` + compile access to those two tools (this
  sandbox has `crates.io` access, so `cargo install cargo-audit cargo-deny`
  is expected to work — just not verified in this session due to time).
- **Target phase:** Phase 1 (MVP), before first external contributor PR.
- **Interest:** low today (dependency count is tiny and hand-reviewed).

---

### TECH-DEBT-004: `cargo clippy -D warnings` — verify-every-session reminder
- **Created:** Milestone 1/2
- **Milestone:** M001/M002
- **Reason:** `docs/17_CODE_STANDARDS.md` §L.14 requires
  `cargo clippy --all-targets -- -D warnings` as a blocking PR gate.
  **Update, end of this session:** re-ran with `-D warnings` after fixing
  what plain `cargo clippy` flagged, and it is clean (0 warnings) — verified,
  not assumed. Left as a standing reminder rather than deleted, because the
  next session adding code must re-verify this before assuming it still
  holds; it is not a one-time fact.
- **Impact:** none currently — verified clean at the end of Milestone 2.
- **Priority:** Low (was Medium; downgraded since verified).
- **Owner:** every future session, as part of its own self-review step.
- **Removal strategy:** N/A — this is a recurring check, not a one-time fix;
  it stays in the register as a process reminder.
- **Target phase:** ongoing / every milestone.
- **Interest:** low.

---

### TECH-DEBT-005: Directory `fsync` after rename is best-effort, not fail-closed
- **Created:** Milestone 3
- **Reason:** POSIX durability of `rename()` technically also requires
  `fsync`ing the containing directory. `core/storage::io_util::fsync_dir_best_effort`
  attempts this but swallows failure, since (a) the primary durability step
  (file `sync_data()` + rename) already succeeded, and (b) this is
  unverified on Windows (directories can't be opened as files the same way).
- **Impact:** A crash in the narrow window after rename but before the
  directory entry is durable could theoretically lose a just-published
  file, on a platform where directory-fsync silently fails. Low likelihood
  on ext4/XFS; unverified on Windows.
- **Priority:** Medium. **Owner:** whoever does the Windows compatibility
  pass. **Target phase:** Phase 1 (MVP) exit.

- **Update (Milestone 6c, DECISION-019):** the durable-write path now lives in
  exactly one place (`sealed::write_atomically`), so fixing directory fsync
  there fixes Documents, Snapshot records and Workspace state together.
---

### TECH-DEBT-006: `ContentStore::stage` is buffer-based, not streaming
- **Created:** Milestone 3
- **Reason:** See `DECISION_LOG.md` DECISION-009.
- **Impact:** Staging requires holding the whole blob in memory as `&[u8]`.
  Fine for typical Operation outputs; conflicts with GOAL-008 once
  something stages a multi-gigabyte result. The *read* path already
  satisfies GOAL-008 via mmap — this debt is write-side only.
- **Priority:** High before Operation Engine (Milestone 7) produces large
  outputs. **Owner:** whoever implements Operation Engine streaming.
  **Target phase:** Milestone 7.

---

### TECH-DEBT-007: One commit = one Document = one Snapshot — **RESOLVED (Milestone 6a)**
- **Created:** Milestone 3. **Resolved:** Milestone 6a.
- **Original reason:** Building atomic multi-Document commits without a real
  multi-Document caller risked guessing the wrong batching API.
- **Original impact:** CORE-INVARIANT-024 held trivially (every Snapshot had
  exactly one Document), not because multi-Document atomicity was proven.
- **Resolution:** `DocumentStore::commit_snapshot(SnapshotContents, expected_parent)`
  commits any number of newly staged Documents *plus* already-committed
  Documents carried over by id (structural sharing between Snapshots) as one
  Snapshot. The old single-Document `commit` is now a thin wrapper over it
  (one durable commit path, CORE-INVARIANT-011). `DocumentStore::read_snapshot`
  was added so a caller can enumerate a Snapshot's Documents. Atomicity is now
  *proven*, not trivial: fault-injection tests fail the Command Log at the
  `prepare` step and at the `committed` marker (the exact crash window, with
  Documents and Snapshot record already on disk) and assert no visible
  Snapshot, an unmoved in-memory HEAD, orphan files that stay invisible
  across a restart, and recovery on the next commit; validation failures are
  shown to write nothing at all. See DECISION-016. Two mutation checks
  (HEAD advanced before the marker; carried-over existence check removed)
  were confirmed to be caught by those tests.
- **Left over (not this debt):** each new Document is fsynced individually
  (N fsyncs for N Documents). Correct, but a batched-fsync optimization is
  worth revisiting if `docs/15_PERFORMANCE.md`'s atomic-commit budget
  (< 50 ms typical) is missed by multi-Document Project saves — measure
  first (no benchmark exists yet).

---

**Update to TECH-DEBT-001, Milestone 3:** partially narrowed, not resolved.
`dataforge_storage::document_store` has a passing test confirming
`serde_json::Value::Object` is BTreeMap-backed by default in this workspace
(no `preserve_order` feature enabled anywhere), so JSON object key order is
already deterministic, and struct field order is deterministic via serde
derive regardless. The new workspace-wide `disallowed_types` clippy lint
(bans `HashMap`/`HashSet`) closes the other realistic source of
non-determinism with tooling, not just convention. Genuinely remaining:
Unicode NFC normalization. Downgraded from High to Medium priority.

---

### TECH-DEBT-008: `Project::open` verifies every Document eagerly

- **Created:** Milestone 6b
- **Reason:** The entity index is derived from Snapshot membership
  (DECISION-018), so open reads and digest-verifies every Document the HEAD
  Snapshot references (O(n) reads and hashes). PRJ-LAW-034 wants open to work
  from the manifest without loading everything.
- **Impact:** Open latency grows with entity count. Fine for the skeleton and
  small projects; unmeasured against the (implicit, `15` §23) Project-open
  budget. `Project::history` is likewise an unbounded walk.
- **Priority:** Medium
- **Removal Strategy:** Measure first. Then add a structural verify mode
  (existence + manifest only) with full verification on demand, and a
  *derived, deletable* index cache stored outside the Bundle
  (PRJ-LAW-019/021) so it can never become a second source of truth.
- **Target Phase:** After M006d, before Beta-scale projects.

---

### TECH-DEBT-009: No writer exclusion on a Bundle

- **Created:** Milestone 6b
- **Reason:** `LocalDocumentStore` detects conflicts against *its own*
  in-memory HEAD, rebuilt from the log at open. Two `Project` handles on one
  Bundle (two windows, two app instances) each track HEAD independently and
  both succeed, **forking the history** recorded in the shared Command Log.
  `12` §8 defers multi-writer; PRJ-LAW-020 requires read-only access to stay
  possible alongside one writer.
- **Impact:** Single-user desktop makes this unlikely, but two app instances on
  one Bundle is realistic. The failure is silent history divergence.
- **Priority:** Medium (High if multiple Renderer windows ever get separate
  handles instead of sharing the Main Process's).
- **Removal Strategy:** (1) **Requirement on M006d:** the Kernel holds exactly
  one `Project` handle per Bundle and hands out access to it — this closes the
  in-process case. (2) Cross-process: an OS advisory file lock taken when a
  handle opens for writing, released on drop (OS locks vanish with the
  process, avoiding stale-PID-file logic); read-only handles do not lock.
- **Target Phase:** (1) M006d; (2) before any release that can run two
  instances.

- **Update (Milestone 6c):** the same gap applies to Workspaces. A second *live*
  instance opening one Workspace is indistinguishable from a crash (the
  shutdown marker reads `InProgress`) and would report
  `PreviousSession::Crashed`. An OS advisory lock would fix both: lock held ⇒
  another live instance; lock free but marker `InProgress` ⇒ genuine crash.
  **Requirement on M006d:** one handle per Workspace as well as per Bundle.
---

### TECH-DEBT-010: Document envelope does not bind its own `DocumentId`

- **Created:** Milestone 6b (found while designing integrity checks)
- **Reason:** `DocumentEnvelope` carries `{schema_version, content_digest,
  payload}` but not the Document's id, and `SnapshotRecord` lists ids without
  digests. Renaming or swapping two Document files therefore passes every Core
  check — each file is internally valid. Project `open` cannot detect it
  either (the index is derived from the Documents' own contents, so it stays
  self-consistent). Only a read *after* open notices, via the entity-identity
  check in `read_entity` (covered by a test).
- **Impact:** Accidental misfiling (bad restore/copy) can silently present the
  wrong content. This is **not** a defence against a malicious filesystem
  writer — the digest is recomputable; tamper-evidence there needs the
  signing in `14` §10.
- **Priority:** Medium
- **Removal Strategy:** Preferred: make `SnapshotRecord` store
  `(DocumentId, content_digest)` pairs and verify on read, binding content to
  the Snapshot (a Merkle-style root; also detects substitution). Requires a
  Core schema bump with migration and golden fixtures (`08` §4.2).
  Alternative: put the id in the envelope and verify it.
- **Target Phase:** Before Plugin/Marketplace work depends on Bundle integrity.

---

### TECH-DEBT-011: `FaultyLog`/`FlakyLog` test double is duplicated

- **Created:** Milestone 6b
- **Reason:** The same fault-injecting `CommandLog` wrapper now exists in
  `core/storage` tests and `services/project-service` tests (test-only code is
  not exported across crates).
- **Impact:** Minor; two copies to keep in sync with the trait.
- **Priority:** Low
- **Removal Strategy:** Extract into a `dataforge-test-support` dev-only crate
  when a third crate needs it (rule of three).
- **Target Phase:** Opportunistic.

---

### TECH-DEBT-012: Core `io_err` discards the `io::ErrorKind`; services re-implemented it

- **Created:** Milestone 6c
- **Reason:** `dataforge-storage`'s private `io_err` maps every I/O failure to
  `StorageError::Io { reason: <context> }`, losing whether it was permission
  denied, out of space, etc. `project-service` and `workspace-service` each wrote
  their own kind-preserving mapping (`NotFound` / `PermissionDenied` / `Io` with
  the kind name — never the OS path text).
- **Impact:** Two copies of a small mapping that should agree; errors raised
  inside the Core are less diagnosable than the same failure raised by a service.
- **Priority:** Low
- **Removal Strategy:** Promote the kind-preserving mapping into the Core (a
  public helper next to `StorageError`) and delete the copies; adjust any Core
  test that asserts on the current reason strings.
- **Target Phase:** Opportunistic; before the Kernel (M006d) adds a third copy.

---

### TECH-DEBT-013: Section size is unbounded

- **Created:** Milestone 6c
- **Reason:** `Workspace::checkpoint` accepts any `serde_json::Value`, and
  `open` reads every section into memory. `05 §6` asks that externally supplied
  data be size-validated *before* parsing; a buggy or hostile writer could make
  a section huge, and a hand-edited Workspace folder could plant one.
- **Impact:** Memory growth and slow opens from interface state, which should
  never be able to hurt startup. Not data loss.
- **Priority:** Low (single-user desktop; the writer is our own UI).
- **Removal Strategy:** Enforce a per-section byte cap on write, and refuse to
  read files above a cap at restore (reporting `SectionUnreadable`), with the
  limits as named constants.
- **Target Phase:** With the first UI section writer.

