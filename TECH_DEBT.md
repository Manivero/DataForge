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

### TECH-DEBT-007: One commit = one Document = one Snapshot
- **Created:** Milestone 3
- **Reason:** See `SnapshotRecord`'s module doc. Building atomic
  multi-Document commits without a real multi-Document caller risked
  guessing the wrong batching API.
- **Impact:** CORE-INVARIANT-024 holds trivially today (every Snapshot has
  exactly one Document), not because multi-Document atomicity was proven.
- **Priority:** High before Project System (Milestone 6). **Removal
  strategy:** change `commit` to accept `Vec<StagedDocument>` — the
  temp-then-rename-then-log sequence generalizes directly.
  **Target phase:** Milestone 6.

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
