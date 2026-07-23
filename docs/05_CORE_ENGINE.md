# DataForge — Core Foundation

**Документ:** `docs/05_CORE_ENGINE.md`  
**Статус:** Нормативная спецификация Core Layer и его стабильных контрактов.  
**Подчинение:** `00_VISION.md` → `01_PRODUCT_BIBLE.md` → `02_ARCHITECTURE.md` → `08_PLATFORM_GOVERNANCE.md`.  
**Не описывает:** Workflow/Operation/Execution runtime, UI, Viewer, Plugin runtime, AI, сетевые протоколы или OS-specific implementation.

---

## 0. Scope and ownership

Здесь слово **Core** означает строго `Core Layer` из `02_ARCHITECTURE.md`: Data Model, immutable Document/Storage primitives, Snapshot/History primitives и публичные contracts нижнего слоя. Core не является «владельцем всего состояния приложения» и не объединяет Engine Layer.

| Concern | Normative owner |
|---|---|
| DataSlice, content identity, Document, Snapshot, History primitive | Core Layer |
| Operation registry and invocation | Operation Engine |
| Graph, Node, validation and Workflow versioning | Workflow Engine |
| scheduling, pause/cancel/progress | Execution Engine |
| Command routing and Undo/Redo orchestration | Command Bus (Infrastructure) |
| Workspace/Session and Project application lifecycle | Application Layer |
| UI state and rendering | UI Layer |

Core exposes contracts; higher layers hold the concrete domain state they own. They may only create or change durable Core entities through a validated Command/commit protocol.

---

## 1. Core laws

CORE-LAW-001: Core never depends on UI or a UI framework.

CORE-LAW-002: Core has no Viewer-, layout- or presentation-specific type.

CORE-LAW-003: Core depends on Plugin capabilities only through stable contracts, never on a concrete Plugin or runtime.

CORE-LAW-004: Given the same canonical inputs and schema version, Core serialization, identity and recovery are deterministic.

CORE-LAW-005: Core owns canonical data and persistence primitives, not global mutable application state.

CORE-LAW-006: Every durable state change is initiated by a validated Command and recorded by the commit protocol; no backdoor mutation exists.

CORE-LAW-007: A committed Command has an append-only, inspectable audit record.

CORE-LAW-008: A reversible Command declares and preserves its inverse; irreversibility is explicit before Commit.

CORE-LAW-009: Public contracts return typed errors with stable machine-readable codes.

CORE-LAW-010: Resource lifetime is explicit and deterministic; file handles, mappings and buffers have one owner.

CORE-LAW-011: Core does not perform blocking work on the Renderer/UI thread.

CORE-LAW-012: Public Core contracts and document schemas obey semantic versioning and declared compatibility windows.

CORE-LAW-013: Internal indexes and representations never leak through public contracts.

CORE-LAW-014: Core contracts are platform-independent; platform adaptation is behind a lower implementation boundary.

CORE-LAW-015: Core is testable with in-memory/temporary storage and no network, UI or Plugin runtime.

CORE-LAW-016: Complexity, allocation class and streaming capability are declared by the owning Engine; Core preserves their inputs without hidden work.

CORE-LAW-017: Public Core APIs do not panic in production. Corrupt or hostile input produces a typed error or safe read-only state.

CORE-LAW-018: A committed `DataSlice` is never changed in place.

CORE-LAW-019: Storage I/O is asynchronous to callers and cancellable at safe boundaries; UI responsiveness is never traded for durability work.

CORE-LAW-020: Published Core records are immutable. Supersession creates a new record, not an edit.

CORE-LAW-021: Core publishes narrow contracts and data types, not implementation objects.

CORE-LAW-022: No global mutable state exists; mutation has an explicit owner and commit boundary.

CORE-LAW-023: Instance IDs for persisted entities are UUID v7. Capability IDs are defined by the owning Engine and may be deterministic.

CORE-LAW-024: Core remains small enough to be independently built, reviewed and tested; broad domain behavior belongs in an Engine or Plugin.

CORE-LAW-025: Breaking public contracts require a major version, migration/rollback decision and compatibility note.

---

## 2. Canonical data model

### 2.1 DataSlice

`DataSlice` is an immutable typed view of bytes. It consists of `DataSliceId` (UUID v7), `content_digest` (BLAKE3), byte length, `DataType`, encoding/MIME metadata, source/provenance reference and optional `DerivationRecord`. The payload can be memory-mapped or content-addressed on disk; this is an implementation detail and never changes its identity contract.

Read-only shared ownership is allowed. A mutable staging buffer is permitted only before it is committed as a *new* DataSlice. Borrowed/mapped storage is read-only; an Operation never receives a writable view of an existing DataSlice.

### 2.2 Provenance and derivation

Core stores provenance as an append-only DAG of immutable records. A derived result records all input digest, operation reference, canonical parameters, output digest and `ExecutionCapsule` reference required by `08_PLATFORM_GOVERNANCE.md` §2. A missing dependency is a `NotReproducible` condition, not an invitation to silently substitute the latest implementation.

### 2.3 Document and Snapshot

`Document` is one self-validating, versioned persistent entity. Its identity is content-addressed; its schema version and integrity digest are verified before exposure to higher layers. `Snapshot` is an immutable, content-addressed root that references a consistent set of Documents and an optional parent Snapshot. Parent references are acyclic.

Snapshot contains no transient UI state, network credentials, raw secret or cache. Domain-specific state is serialized by its owning Engine through Core Document contracts.

---

## 3. Public contracts

The following contracts are normative in intent; concrete syntax belongs to Technical Specs.

```rust
trait ContentStore: Send + Sync {
    async fn read(&self, id: ContentDigest, range: ByteRange) -> Result<ByteView, CoreError>;
    async fn stage(&self, source: ByteStream, metadata: DataMetadata) -> Result<StagedSlice, CoreError>;
    async fn commit(&self, staged: StagedSlice, derivation: Option<DerivationRecord>)
        -> Result<DataSliceRef, CoreError>;
}

trait DocumentStore: Send + Sync {
    async fn read(&self, id: DocumentId) -> Result<VerifiedDocument, CoreError>;
    async fn commit(&self, draft: StagedDocument, expected_parent: Option<SnapshotId>)
        -> Result<CommitReceipt, CoreError>;
    async fn open_read_only(&self, id: DocumentId, reason: IntegrityFailure)
        -> Result<VerifiedDocument, CoreError>;
}

struct ExecutionCapsuleRef { id: ContentDigest }
struct CommitReceipt {
    command_id: CommandId,
    snapshot_id: SnapshotId,
    committed_at: UtcTimestamp,
}
```

Contracts do not expose filesystem paths, raw file handles, mutable buffers or implementation-specific error types. All externally supplied data is size- and schema-validated before parsing.

---

## 4. Durability and crash recovery

The authoritative commit sequence is defined in `08_PLATFORM_GOVERNANCE.md` §4. Core implements it as a durable write-ahead protocol:

1. validate command preconditions and staged Documents;
2. write immutable temporary content and flush it;
3. atomically publish the verified Document/Snapshot;
4. append and flush the `committed` Command record;
5. only then return success to the caller/UI.

Recovery starts from the latest verified Snapshot, inspects the append-only Command Log and replays only committed records. A prepared record without a committed marker is never presented as completed. Any digest, schema or parent-chain mismatch opens the affected entity read-only and emits an explainable integrity error.

Migrations are explicit, idempotent transformations from one schema version to another. They retain the original until the new Document has been validated, and are covered by golden migration and rollback fixtures.

---

## 5. Memory, concurrency and performance

Core owns the lifetime of memory mappings, cache entries and storage descriptors. Mapped source files are read-only. Large data is accessed through ranges/streams; Renderer receives only a viewport-sized projection through IPC.

Core permits concurrent reads of immutable data and serializes commits per Project/Snapshot lineage. It uses no lock across an await, process boundary or callback. A single writer transaction has an expected parent Snapshot/digest, preventing lost updates and making concurrent conflicts explicit.

Cache eviction may discard a materialized payload but never its provenance or committed identity. A cache miss recomputes only through the owner Engine and produces the same result/provenance rules as a non-cached run.

All performance claims must name their workload profile. Core's hard UI-facing requirement is non-blocking access; content hashing, migration, fsync and large I/O run outside the Renderer thread with progress and cancellation surfaced by higher layers.

---

## 6. Errors, security and privacy

```text
CoreError
├── ValidationError       # schema/type/size/precondition
├── IntegrityError        # digest, signature, parent chain or corruption
├── CompatibilityError    # unsupported schema or missing dependency
├── StorageError          # typed I/O failure, no raw path/secret leakage
├── ConflictError         # expected parent/current state differs
├── Cancelled
└── InternalError         # stable bug id; no user payload
```

Error messages, logs, crash data and telemetry never contain raw DataSlice bytes, secret values, full user paths or unrestricted Plugin payload. Integrity failures are not auto-repaired. Core validates hostile documents defensively: maximum nesting, declared size, schema, canonical serialization and digest are checked before allocating unbounded memory or invoking a parser.

Secrets are represented only by opaque `SecretRef`; resolution is a capability-gated responsibility outside Core. Core serializes neither secret values nor OS environment values.

---

## 7. Core invariants

CORE-INVARIANT-001: A published Snapshot references a consistent, validated set of Documents.

CORE-INVARIANT-002: Persisted instance IDs are globally unique UUID v7 values.

CORE-INVARIANT-003: Command sequence numbers are strictly monotonic and gap-free per Project lineage.

CORE-INVARIANT-004: An Operation or Viewer cannot mutate an input DataSlice.

CORE-INVARIANT-005: Core recovery of the same committed log and Snapshot is deterministic.

CORE-INVARIANT-006: Recovery never acknowledges a state different from its last committed receipt.

CORE-INVARIANT-007: Public APIs return typed errors; production panics do not cross the Core boundary.

CORE-INVARIANT-008: Resource ownership is explicit and release is deterministic.

CORE-INVARIANT-009: Command and provenance logs are append-only.

CORE-INVARIANT-010: Event ordering is guaranteed only where the owning Event Bus topic declares it; Core never invents a global order across topics.

CORE-INVARIANT-011: A Command has one durable commit path and is serialized by its Project lineage.

CORE-INVARIANT-012: Snapshot parent references are acyclic.

CORE-INVARIANT-013: Every committed DataSlice has immutable content and a verified digest.

CORE-INVARIANT-014: A capability may not be silently substituted by a different implementation digest.

CORE-INVARIANT-015: Undo/redo uses new logged Commands; history is never rewritten.

CORE-INVARIANT-016: A superseded immutable record remains auditable.

CORE-INVARIANT-017: Cancellation is one-way and does not publish partial output as complete.

CORE-INVARIANT-018: Storage writers publish atomically or not at all.

CORE-INVARIANT-019: Configuration resolution is deterministic, scoped and is owned by Infrastructure, not a Project-local hidden layer.

CORE-INVARIANT-020: A memory-mapped user-data region is read-only.

CORE-INVARIANT-021: Core errors contain no secret or raw user content.

CORE-INVARIANT-022: A failed storage write leaves no valid partially written Document.

CORE-INVARIANT-023: Content and schema validation occur before an entity is executable.

CORE-INVARIANT-024: A multi-Document commit is all-or-nothing from the perspective of its Snapshot.

CORE-INVARIANT-025: Cache eviction cannot remove provenance or change observable output semantics.

---

## 8. Testing and governance

Required Core tests: content identity/canonicalization; property tests for immutability and parent acyclicity; fault injection at every commit step; crash-recovery replay; corruption and hostile-input fuzzing; migration forward/rollback fixtures; concurrent commit conflict tests; range/memory pressure tests; architecture-boundary checks.

Adding a Core field, contract or schema requires an RFC/ADR as defined by `08_PLATFORM_GOVERNANCE.md` §1. A public change requires compatibility matrix, migration, fixture updates and documentation in the same change. Domain logic that can live in an Engine or Plugin is rejected from Core.

---

## 9. Quality gates

1. Core owns only the entities and contracts allocated to Core Layer by `02_ARCHITECTURE.md`.
2. Every committed DataSlice, Document and Snapshot has a verified immutable identity.
3. A Command cannot be reported successful before its durable commit receipt exists.
4. Recovery, migration and corruption handling have automated evidence.
5. No public Core contract leaks UI, Plugin runtime, filesystem implementation, raw secret or mutable buffer.
6. All security, portability and release criteria in `08_PLATFORM_GOVERNANCE.md` remain satisfied.
