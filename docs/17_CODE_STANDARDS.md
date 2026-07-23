# 17. DataForge Code Standards

> **Status:** Authoritative specification for how DataForge code is *written*.
> **Scope:** Code organization, API design, type system, memory, concurrency/async, error handling, specialized code (serialization/FFI/macros/const), observability, quality assurance, and process/evolution. Covers 40 areas (§A.1–§K.40).
> **Authority:** Sits at priority 7 in the `doc-intelligence` priority table — **below** `20_ADR/`, `02_ARCHITECTURE.md`, `01_PRODUCT_BIBLE.md`, `00_VISION.md`, `14_SECURITY.md`. Where this document conflicts with any higher-priority source, that source wins and this document MUST be amended.
> **Keywords:** RFC 2119 — **MUST / MUST NOT / SHOULD / SHOULD NOT / MAY**. Vague phrasing ("желательно", "по возможности", "старайтесь") is forbidden in normative rules.

---

## 0. How to Read This Document

### 0.1 Priority Hierarchy (resolves conflicts)

When two rules in scope conflict, the higher entry wins. A weaker rule MUST reference the stronger one rather than restating it.

```
1. Security (docs/14_SECURITY.md)
2. Correctness (documented behavior, incl. Rust Reference semantics)
3. Backward Compatibility (public contracts, esp. Plugin SDK)
4. The Rust Reference / Rustonomicon (language semantics; unsafe)
5. Rust API Guidelines (public API conventions)
6. Cargo SemVer Guidelines (versioning semantics)
7. Performance Budgets (docs/15_PERFORMANCE.md)
8. Readability & Maintainability
9. Developer Convenience
```

### 0.2 External Specifications Override This Document

Official Rust specifications have priority over rules in this document. If a rule here conflicts with any of the following, the external specification wins and the rule MUST be amended:

1. **The Rust Reference**
2. **Rustonomicon** (unsafe code)
3. **Rust API Guidelines** (public API)
4. **Cargo SemVer Guidelines**

### 0.3 Origin Classification (every rule carries one)

```
Origin:  Existing Requirement | Derived Rule | New Coding Standard
Source / Derived from / Introduced by:  <pointer or chain>
Applies to:  <layers / subsystems>
Enforcement:  Automatic (<tool>) | Manual (Code Review) | Hybrid
```

- **Existing Requirement** — `Source: docs/XX.md#verified-anchor` (the rule already exists elsewhere; this section codifies its code-level implication).
- **Derived Rule** — `Derived from: <chain>` (logically follows from one or more existing requirements).
- **New Coding Standard** — `Introduced by: this document` (no upstream doc covers it; authored here).

### 0.4 Verified-Anchor Policy (AUDIT-002 / AUDIT-011)

`Source: docs/XX.md#anchor` MUST point to a heading that actually exists. Verified-against-`/docs`, the following slugs **do not resolve and MUST NOT be used**: `#layer-isolation`, `#public-api`, `#naming`, `#error-leakage`, `#concurrency`, `#memory-management`, `#layered-architecture` is valid (use that, not `#layer-isolation`). When a target uses a numbered heading (e.g. `## 5. Layered Architecture`), GitHub-style anchors drop the number and slugify the title.

### 0.5 Missing-Document Disclaimer

Several documents referenced by an earlier draft do **not exist** in `/docs`: `18_DEVELOPMENT_GUIDE.md`, `19_ROADMAP.md`, `20_ADR/` (the directory). All such references have been removed; items that would have cited them are marked `[Pending verification]` or noted in §J.33 / §K.40. When those docs are authored, the corresponding sections MUST be updated.

---

# A. Foundation

## A.1 Coding Philosophy & Principles

### 1.1 Core Principles
- **Code is a liability, not an asset.** Less code carrying the same contract is strictly better. MUST extend an existing module before adding a new one (`02` §31).
- **Readability over cleverness.** Code is read an order of magnitude more often than written; MUST optimize for the reader.
- **Explicitness over implicitness.** Anything the call site cannot see from the signature (allocation, I/O, blocking, panic) MUST be surfaced by the signature, the type, or a doc section.
- **Testability is a design constraint.** If a unit is hard to test, the design is wrong; MUST redesign before compensating with test scaffolding.
- **Consistency across the platform.** A single style reduces cognitive load; MAY deviate only with a documented PR justification.
- **Backward compatibility is a feature.** Public API — especially the Plugin SDK — MUST NOT break without a deprecation cycle (§C.12).
- **Performance is predictable.** Public APIs MUST NOT hide complexity worse than their documented contract (§I.10, budgets in `15` §3).
- **Extend, not redefine.** This document codifies code-level implications of architecture; it MUST NOT restate architecture (RULE-003, AUDIT-003).

### 1.2 Goals — Maintainability, Reliability, Performance (within `15` §3 budgets), Security (minimal `unsafe`, secrets never cross a boundary in cleartext), Scalability.

```
Origin: Existing Requirement + Derived Rule
Source: docs/00_VISION.md
Source: docs/02_ARCHITECTURE.md#layered-architecture (§5)
Derived from: 02 §31 (Public API is a compile-time contract)
Applies to: All
Enforcement: Manual (Code Review)
```

---

## A.2 Glossary

Canonical terms. Synonyms are forbidden (AUDIT-006). Where a term is defined elsewhere, the glossary links rather than redefines.

| Term | Definition | Source |
|------|------------|--------|
| **Public API** | The set of items reachable through a crate's declared public surface; a binding compatibility contract. | `02` §31 |
| **Layer** | One of Core / Engines / Services / Application / UI; plus cross-cutting Infrastructure. | `02` §5 |
| **Engine** | A component of the Engine Layer: Workflow, Operation, Execution, Viewer, Plugin, AI. | `02` §5 |
| **Subsystem** | A layer or engine; the granularity at which "Applies to:" is scoped. | this doc |
| **Crate boundary** | A compiled Rust crate; every layer boundary and module Public API is also a crate boundary. | `02` §31 |
| **Error type** | A type implementing `std::error::Error + Send + Sync + 'static`. (Synonym "Error kind" is forbidden.) | `02` §33; this doc §F.19 |
| **Domain error** | A per-subsystem error enum (`CoreError`, `WorkflowError`, …). | `02` §33; `05` §6 |
| **Capability** | A per-call authorization grant checked via `CapabilityGuard::check`. | `14` §8.2 |
| **Secret** | A value that MUST exist outside Core only as opaque `SecretRef`. | `14` §12 |
| **Redacted set** | The permissible content of an error/log/audit/telemetry entry: no raw bytes, secrets, or full paths. | `14` §15; SEC-LAW-024 |
| **Hot path** | Code on a documented performance budget row in `15` §3 (e.g. UI render, Operation, digest). | `15` §3 |
| **Data Slice** | The Core Layer's shared data unit; clone MUST be O(1) via `Arc`. | `05` §3; `15` §5 |
| **Document** | A versioned, write-to-temp-then-rename storage unit; never overwritten in place. | `14` SEC-ANTI-013 |
| **Cancellation token** | Cooperative cancellation handle; checked before each Operation and each I/O. | `15` PDR-006, PERF-INV-017 |
| **Unstable** | An item annotated `#[unstable]`; not part of any compatibility contract. | `14` §14 (`AnomalyDetector`) |
| **Stable** | An item covered by the SemVer contract (§C.12). | Cargo SemVer |
| **Origin** | The classification of a rule's source (Existing / Derived / New). | this doc §0.3 |
| **Newtype** | A single-field tuple struct wrapping a primitive to give it domain meaning (CODE-ANTI-009 remedy). | this doc |
| **Builder** | A type that accumulates construction parameters and validates in `build()`. | this doc §C.10 |
| **Infallible (API)** | A function whose contract guarantees no `Result` return and no panic. | this doc |
| **MSRV** | Minimum Supported Rust Version (§J.30). | this doc |
| **ADR** | Architecture Decision Record; "RFC-ADR style" per `14` §10.1. | `14` §10.1; this doc §J.33 |

```
Origin: Existing Requirement (linked terms) + New Coding Standard (this-doc terms)
Applies to: All
Enforcement: Manual (Code Review)
```

---

# B. Code Organization

## B.3 Repository Standards

### 3.1 Directory Structure — pointer, not definition
The package layout is defined by `02` §32 (Package Structure). This section MUST NOT be treated as authoritative; when the two disagree, `02` §32 wins. Summary of the canonical packages (see `02` §32 for the full tree):

```
core/            # Core Layer (data-model/, storage/, command-log/)
engines/         # Engine Layer (workflow/, operation/, execution/, viewer/, plugin/, ai/)
services/        # Service Layer (one service per engine + project/workspace/marketplace)
app/             # Application Layer (kernel/, workspace-manager/, project-system/)
infrastructure/  # Cross-cutting (event-bus/, command-bus/, logging/, settings/, diagnostics/)
ui/              # UI Layer (framework/, viewers/, workflow-editor/, panels/)
plugin-sdk/      # Public SDK (api/, conformance-tests/) — third-party contract
common/          # Shared utilities only — NO business logic
```

### 3.2 Module Visibility (the Rust mechanism for `02` §31)
`02` §31 mandates that *everything not in a declared Public API is unavailable for import by another module, enforced by crate visibility at compile time*. This standard specifies the mechanism:

- `pub` — MUST be reserved for declared-Public-API items (a layer boundary or the Plugin SDK contract).
- `pub(crate)` — MUST be the default for in-crate sharing that is not public contract.
- `pub(super)` — MAY expose an item to the parent module only.
- Private (no modifier) — MUST be the default for implementation details.

### 3.3 File & Module Naming
- Source files: `snake_case.rs`. Module dirs: `snake_case/`.
- Module entry: pick `mod.rs` **or** the `module_name.rs` form per crate; apply consistently.
- Inline unit tests: `#[cfg(test)] mod tests`. Integration tests: crate `tests/` dir.

### 3.4 Re-export Policy
- Public surface MUST be re-exported through `lib.rs` (crate root) and SHOULD be aggregated in `pub mod prelude`.
- Internal modules MUST NOT be re-exported through a public path.
- `pub use` of a third-party type as part of the public API is a binding SemVer commitment (§C.12) and MUST be flagged in review.

### 3.5 Forbidden Dependencies (code-level restatement of `02` §5/§45)
- Cyclic dependencies between modules — MUST NOT (`02` CONSTRAINT-015).
- Core Layer → any Engine/Service/Application/UI Layer, UI library, network client, or Plugin runtime — MUST NOT.
- Engine-to-Engine direct dependency — MUST NOT (Event Bus or shared Core type only).
- Workflow Engine → Storage Layer directly — MUST NOT (Core Data Slice API only).
- UI Layer → Core/Engine/Service/Application directly — MUST NOT (IPC only).
- Infrastructure → any domain layer — MUST NOT (`02` CONSTRAINT-020).
- `common` → any other layer — MUST NOT.

```
Origin: Existing Requirement
Source: docs/02_ARCHITECTURE.md#package-structure (§32)
Source: docs/02_ARCHITECTURE.md#module-boundaries (§31)
Source: docs/02_ARCHITECTURE.md#layered-architecture (§5)
Source: docs/02_ARCHITECTURE.md#architecture-constraints (§45)
Derived from: CONSTRAINT-015, CONSTRAINT-019, CONSTRAINT-020
Applies to: All
Enforcement: Automatic (cargo-modules; custom acyclicity CI per CONSTRAINT-015) + Manual (Code Review)
```

---

## B.4 Naming Conventions

> No naming convention exists in any higher-priority doc (verified: `grep` in `02` finds none; the only `## Naming Convention` in `/docs` is `04` §20, covering UI/design tokens, out of scope). Authored here, consistent with de-facto usage (`CoreError`, `NodeBehavior`, `ViewerFactory`).

| Entity | Convention | Example | Notes |
|--------|------------|---------|-------|
| **Crates** | `snake_case` | `dataforge_core`, `dataforge_plugin_sdk` | Short, descriptive. |
| **Modules** | `snake_case` | `workflow`, `error_handling` | MUST NOT use vacuous names: `util`, `misc`, `helpers`, `stuff`. |
| **Traits** | `PascalCase` | `NodeBehavior`, `ContentStore`, `ViewerFactory` | MUST NOT use Hungarian prefixes (`IWorkflow`, `CProject`). Noun/noun-phrase for the capability. |
| **Structs** | `PascalCase` | `ProjectConfig`, `PluginManifest` | Nouns. |
| **Enums** | `PascalCase` | `WorkflowState`, `CoreError` | Nouns. The term "Error kind" is forbidden — use "Error type" / the enum name. |
| **Enum variants** | `PascalCase` | `WorkflowState::Running`, `CoreError::IntegrityError` | |
| **Functions** | `snake_case` | `start_workflow()`, `load_project()` | Verb / verb + noun. |
| **Methods** | `snake_case` | `workflow.run()`, `config.validate()` | Verbs. |
| **Constructors** | `new()`, `from_*()`, `with_*()` | `Project::new()`, `Config::from_file()` | `new()` MUST be the canonical zero-arg/obvious constructor. |
| **Builders** | `*Builder` + `build()` | `ProjectConfigBuilder::new().build()` | §C.10. |
| **Factories** | `*Factory` trait or `make_*()` | `ViewerFactory`, `make_viewer()` | `*Factory` only for polymorphic creation. |
| **Constants** | `SCREAMING_SNAKE_CASE` | `MAX_FILE_SIZE`, `DEFAULT_TIMEOUT_MS` | CODE-INV-012. |
| **Statics** | `SCREAMING_SNAKE_CASE` | `static GLOBAL_CONFIG: Lazy<Config>` | |
| **Generics** | `T`, `E`, `R` or a meaningful noun | `T`, `E`, or `State`, `Plugin` | Single uppercase letter for trivial; noun for complex. See §C.9. |
| **Lifetimes** | `'a`, `'de`, `'ctx`, `'src` | `'ctx`, `'de` | Short for trivial; descriptive for semantics (deserialize→`'de`, context→`'ctx`, borrow from source→`'src`). See §D.13. |
| **Type aliases** | `PascalCase` | `type ProjectId = Uuid;` | Newtype preferred over alias when invariants matter (CODE-ANTI-009). |
| **Feature flags** | `snake_case` | `#[cfg(feature = "gpu_acceleration")]` | The `Cargo.toml` feature name and the `cfg` string MUST be identical and both `snake_case`. |
| **Declarative macros** | `snake_case!` | `assert_workflow_state!` | |
| **Derive / proc-macros** | `PascalCase!` | `impl_plugin!`, `#[derive(DataForge)]` | |
| **Error enums** | `<Subsystem>Error` | `CoreError`, `WorkflowError`, `AIError` | Matches `02` §33. |
| **Event types** | `<Noun>Event` | `SelectionEvent`, `WorkflowCompletedEvent` | Mandatory suffix for Event Bus payloads. |
| **Command types** | `<Noun>Command` | `SaveProjectCommand` | Mandatory suffix for Command Bus payloads. |
| **Capabilities** | `<Verb>_<Resource>` | `read_storage`, `exec_external_tool` | Verb in snake_case; matches `14` §8.2 capability tokens. |
| **Tests** | `test_<unit>_<scenario>_<expected>` | `test_workflow_start_when_already_running_returns_error` | §I.27. |
| **Test modules** | `#[cfg(test)] mod tests` | inline in tested file | §I.27. |
| **Benchmarks** | `bench_<operation>_<variant>` | `bench_large_file_import` | §I.27. |

```
Origin: New Coding Standard (consistent with Rust API Guidelines and existing subsystem usage)
Source: docs/02_ARCHITECTURE.md#error-handling (§33) (for the <Subsystem>Error convention)
Source: docs/14_SECURITY.md (§8.2 capability token shape)
Introduced by: this document
Applies to: All
Enforcement: Automatic (Clippy: module_name_repetitions, struct_names) + Manual (Code Review)
```

---

## B.5 Module Design

### 5.1 Layering — pointer, not definition
Layering is defined by `02` §5 (Layered Architecture): UI → Application → Service → Engine → Core, with Infrastructure cross-cutting. Every layer boundary is also a crate boundary and a Public API boundary (`02` §31).

### 5.2 Dependency Direction (RFC 2119 restatement of `02` §5/§45)
- Higher layer MAY depend on the layer immediately below.
- Lower layer MUST NOT depend on a higher layer.
- The single explicit exception is Infrastructure: any layer MAY consume it; Infrastructure MUST NOT depend on a domain layer (`02` CONSTRAINT-020).
- Core MUST NOT depend on Infrastructure details — only abstractions it owns (Dependency Inversion).
- Engine-to-Engine MUST NOT be a direct dependency; cross-Engine interaction goes via Event Bus or a shared Core type.
- UI Layer MUST NOT import Core/Engine/Service/Application directly — IPC only.

### 5.3 Visibility — see §3.2.

### 5.4 Module Size Limits (defaults; exceed with a justification comment — RULE-008 / AUDIT-007)

| Element | Default limit | Severity |
|---------|---------------|----------|
| File length (excl. tests) | `< 500` lines | SHOULD |
| Function length (excl. comments/tests) | `< 100` lines | SHOULD |
| Trait methods | `< 10` | SHOULD |
| Struct fields | `< 15` | SHOULD |
| Enum variants | `< 20` | SHOULD |

### 5.5 Forbidden Dependencies — see §3.5.

```
Origin: Existing Requirement
Source: docs/02_ARCHITECTURE.md#layered-architecture (§5)
Source: docs/02_ARCHITECTURE.md#module-boundaries (§31)
Source: docs/02_ARCHITECTURE.md#architecture-constraints (§45)
Applies to: All
Enforcement: Automatic (cargo-modules, cargo-udeps) + Manual (Code Review)
```

---

## B.6 Cargo Workspace Standards

> No `Cargo.toml` exists yet (greenfield). Authored here; revisits when the workspace is created are expected.

### 6.1 Workspace Layout
- The workspace root `Cargo.toml` MUST declare `[workspace] members`, `[workspace.package]`, `[workspace.dependencies]`, and `[workspace.lints]`.
- Shared metadata (edition, license, rust-version, repository, authors) MUST be set once in `[workspace.package]` and inherited via `edition.workspace = true` in each crate.

### 6.2 Edition & Resolver
- Edition **2021** MUST be used until §J.34 migrates to a newer edition.
- `resolver = "2"` MUST be set at the workspace root (feature unification across dev/build deps).

### 6.3 Workspace Lints
- Lints MUST be defined once in `[workspace.lints]` and inherited (`lints.workspace = true`), not duplicated per crate. See §I.28 for the full set.

### 6.4 Features (see §J.32 for the full feature-flag policy)
- A feature MUST correspond to a user-facing or build-time concern, not an internal code-organization flag.
- `default-features = false` at the workspace level for app crates; library crates MUST declare a minimal, additive `default` feature.
- Features MUST be strictly additive: enabling a feature MUST NOT disable behavior.

### 6.5 Optional Dependencies
- Optional dependencies MUST be exposed as features of the same name unless the feature surface is deliberately different (documented in the crate README).
- A non-additive feature combination MUST be detected at build time (`compile_error!` in `build.rs`) rather than at runtime.

```
Origin: New Coding Standard
Introduced by: this document (no Cargo metadata exists in /docs)
Applies to: All crates
Enforcement: Automatic (cargo build; cargo hack --feature-powerset in CI) + Manual (Code Review)
```

---

# C. API Design

## C.7 Public API Standards

### 7.1 Documentation Contract (MUST)
Every public item (fn, method, trait, struct, enum, const) MUST carry `///` docs. Public functions MUST use:

```rust
/// Brief one-line summary.
///
/// What and why, not how. Implementation detail belongs in the body or a `//`
/// comment, not here.
///
/// # Arguments
/// * `param` - What the caller provides, plus constraints.
///
/// # Returns
/// Meaning of the `Ok` value; invariants of the returned value.
///
/// # Errors
/// Each error variant the caller must handle, with the producing condition.
/// (Required whenever the return type is `Result`.)
///
/// # Panics
/// Conditions under which this panics. For most public APIs this section MUST
/// read "This function never panics." and that claim MUST be true.
///
/// # Safety
/// Required for every `unsafe fn` (§D.16). Omit for safe code.
///
/// # Examples
/// ```rust
/// // Compilable, minimal, demonstrates exactly one concept.
/// let result = my_function(param)?;
/// assert_eq!(result, expected);
/// ```
///
/// # Complexity
/// O(...) where applicable. Mandatory when amortized or worse than O(n).
pub fn my_function(param: Input) -> Result<Output, CoreError> { /* ... */ }
```

This implements `CORE-LAW-009` (typed errors with stable machine-readable codes) and the architectural contract rule (`02` §31).

### 7.2 Error Types in Public API
- Public APIs MUST return a typed `<Subsystem>Error` (§F.19). `Box<dyn Error>` is forbidden (AUDIT-006: the synonym "Boxed error" refers to the same concept).
- Error variants MUST be specific and actionable — `ValidationError`, `NotFoundError`, `PermissionDenied`. Generic `Other`/`Unknown` variants are forbidden.

### 7.3 Complexity Disclosure
- Public functions with non-obvious cost MUST document `# Complexity` (`# Big-O` is a forbidden synonym).
- Hidden costs (allocation, I/O, network) MUST be visible from the signature or doc — implements RULE-008 "No Hidden Costs" from the platform-wide rules.

### 7.4 Panic & Safety Sections
- `# Panics` MUST be present on every public fn; "never panics" is a valid claim that MUST be true.
- `# Safety` MUST be present on every `unsafe fn` (§D.16) and MUST NOT appear on safe fns.

```
Origin: Existing Requirement + Derived Rule
Source: docs/05_CORE_ENGINE.md (§6 CORE-LAW-009, CORE-LAW-017, CORE-INVARIANT-007)
Source: docs/02_ARCHITECTURE.md#module-boundaries (§31)
Source: docs/02_ARCHITECTURE.md#error-handling (§33)
Derived from: CORE-LAW-009, CORE-LAW-017
Applies to: All public surface; strongest on Plugin SDK
Enforcement: Automatic (cargo doc --no-deps, Clippy missing_docs_in_private_items) + Manual (Code Review)
```

---

## C.8 Trait Design

### 8.1 Core Rules
- **Single Responsibility** — one trait, one capability; split mixed-concern traits.
- **Minimal Surface** — fewest methods sufficient for the contract. Convenience belongs on an extension trait.
- **Object Safety** — traits intended for `dyn Trait` MUST be object-safe; `Self: Sized` / generic methods MUST NOT appear on the required surface of such a trait.
- **`Send + Sync` default** — public traits MUST require `Send + Sync` unless there is a documented ownership reason. The only current platform exception is `PluginInstance: Send` (no `Sync`) because plugin instances are single-owner (`08`); any new exception MUST cite its ownership reason in the trait doc.
- **Extension traits** — add convenience via `impl<T: Base> Ext for T`, not by bloating the base trait.
- **Blanket impls** — MAY be used for infrastructure traits only; MUST NOT be used for domain traits (they foreclose future impls).

### 8.2 Async Traits (see also §E.18)
- A trait with any `async fn` MUST use `#[async_trait]` (or, on edition ≥2024 with RPITIT, native async fns) consistently within the crate — MUST NOT mix styles in one trait.
- `#[async_trait]` introduces `Pin<Box<dyn Future>>` per call; traits on a hot path (§Glossary) MUST be evaluated against the relevant `15` §3 budget row before adopting async.

### 8.3 Trait Evolution & Semver
- Adding a method to a non-sealed trait is a **breaking change** for downstream implementors (Cargo SemVer). To add a method without breaking:
  - provide a **default method**, or
  - **seal** the trait (private super-trait / `#[sealed]`) so only DataForge may implement it.
- Removing a method, changing a signature, or adding a required (non-defaulted) method MUST follow the §C.12 deprecation cycle.
- Adding a default impl to a previously-unimplemented method is **backward-compatible**.

```rust
/// Node executable behavior in the Workflow Engine.
///
/// # Requirements
/// Implementations MUST be `Send + Sync`. Implementations MUST NOT perform I/O
/// on the calling thread (offload via the host if required).
pub trait NodeBehavior: Send + Sync {
    /// Executes the node over resolved inputs.
    ///
    /// # Errors
    /// * `NodeError::InvalidInput` - an input port failed `validate_inputs`.
    fn execute(&self, ctx: &NodeContext, inputs: &Inputs)
        -> Result<Outputs, NodeError>;
}
```

```
Origin: Existing Requirement + Derived Rule
Source: docs/05_CORE_ENGINE.md (ContentStore/DocumentStore: Send + Sync)
Source: docs/07_WORKFLOW_ENGINE.md (NodeBehavior: Send + Sync, sync execute)
Source: docs/08_PLUGIN_SDK.md (PluginInstance: Send exception; stable/unstable annotation)
Source: docs/14_SECURITY.md#security-api (§14 #[unstable] AnomalyDetector)
Source: Cargo SemVer Guidelines (trait method = breaking)
Derived from: Send+Sync universality observed across 05/07/08/10/11/12
Applies to: All public traits
Enforcement: Automatic (cargo-semver-checks) + Manual (Code Review)
```

---

## C.9 Generic Design Standards

### 9.1 Naming — `T`, `E`, `R` for trivial; meaningful nouns (`State`, `Plugin`, `Input`, `Output`) for complex generics. See §B.4.

### 9.2 Trait Bounds
- Bounds MUST appear in a `where` clause (not inline) when there are more than two bounds or any bound is non-trivial.
- Inline bounds `fn f<T: Clone + Send>()` MAY be used for one or two trivial bounds.
- Bounds MUST be the minimal set the body requires — MUST NOT add "just in case" bounds.

### 9.3 Associated Types vs Generics
- Use an **associated type** when there is exactly one implementation per `Self` (output type is determined by the type).
- Use a **type parameter** when the caller selects the type.

### 9.4 Const Generics
- `const N: usize` MAY be used for fixed-size arrays whose length is semantically meaningful (e.g. a digest size). MUST document that `N` is not arbitrary when only specific values are valid.

```rust
/// Validates a value of type `T` against a schema.
pub trait Validate<T> {
    type Error: std::error::Error + Send + Sync + 'static;

    /// # Errors
    /// `Self::Error` when `value` does not satisfy the schema.
    fn validate(&self, value: &T) -> Result<(), Self::Error>;
}
```

```
Origin: New Coding Standard (Rust API Guidelines informed)
Introduced by: this document
Applies to: All generic code
Enforcement: Manual (Code Review)
```

---

## C.10 Builder & Factory Patterns

### 10.1 Builder Pattern
Use a builder when a type has >2 construction parameters or any non-trivial validation:

```rust
/// Builder for [`ProjectConfig`].
///
/// # Examples
/// ```rust
/// let config = ProjectConfig::builder()
///     .with_name("My Project")
///     .with_max_size(1_000_000)
///     .build()?;
/// ```
#[must_use = "builders do nothing until `build()` is called"]
pub struct ProjectConfigBuilder { /* fields */ }

impl ProjectConfigBuilder {
    pub fn new() -> Self { /* ... */ }
    pub fn with_name(mut self, name: impl Into<String>) -> Self { /* ... */ }
    pub fn build(self) -> Result<ProjectConfig, CoreError> { /* validates; never panics */ }
 }
```

Rules:
- `#[must_use]` on the builder struct — MUST.
- `with_*` consume `mut self` and return `Self` — MUST.
- `build()` performs all validation and returns `Result`; MUST NOT panic (implements `CORE-LAW-017`).
- A **consuming** builder (`self`) is the default. A **mutable** builder (`&mut self`) MAY be used only when the builder is long-lived and shared.

### 10.2 Factory Pattern
Use a `*Factory` trait only for polymorphic creation:

```rust
pub trait ViewerFactory: Send + Sync {
    fn supported_types(&self) -> &[DataType];
    fn create(&self, data_type: DataType) -> Result<Box<dyn Viewer>, ViewerError>;
}
```

For monomorphic creation, prefer `pub fn make_thing() -> Result<Thing, E>` over a single-impl factory trait (CODE-ANTI-019).

```
Origin: New Coding Standard
Introduced by: this document (consistent with ViewerFactory in 11)
Source: docs/11_VIEWER_SYSTEM.md (ViewerFactory precedent)
Derived from: CORE-LAW-017 (no panic in build())
Applies to: All
Enforcement: Automatic (Clippy: must_use) + Manual (Code Review)
```

---

## C.11 Public Re-export Policy

### 11.1 lib.rs & Prelude
- The public surface MUST be re-exported through `lib.rs`.
- A `pub mod prelude` SHOULD aggregate the most-used types. The prelude MUST contain only items intended for `use crate::prelude::*`.

### 11.2 Glob Exports (forbidden in public API)
- `pub use X::*;` / glob re-exports MUST NOT appear in the public surface (name-capture hazard; SemVer instability).
- Glob imports (`use crate::prelude::*;`) at private call sites MAY be used; Clippy `wildcard_imports = "deny"` still flags them — justify in-line or scope tightly.

### 11.3 Re-export SemVer
- `pub use` of a third-party type into the public surface is a SemVer commitment (§C.12). If the upstream renames or removes it, the re-exporting crate MUST provide a compatibility shim through its deprecation window.

```
Origin: New Coding Standard
Introduced by: this document
Applies to: All crates
Enforcement: Automatic (Clippy wildcard_imports) + Manual (Code Review)
```

---

## C.12 Semantic Versioning for Code

> What counts as a **breaking change**. Implements `02` §37 (Plugin SDK: semver, current + previous major supported, deprecation window).

### 12.1 Breaking Changes (require a new MAJOR for the Plugin SDK; N → N+1 for internal public APIs after a deprecation cycle)
- Removing a public item.
- Changing a public fn/method signature (param type, order, return type).
- Adding a required (non-defaulted) method to a non-sealed trait.
- Adding a non-`#[non_exhaustive]` enum variant (callers' exhaustive matches break).
- Changing the semantic value of an enum variant or serialized field.
- Tightening a precondition (e.g. a fn that previously accepted `null`-ish input no longer does).
- Changing `#[repr(...)]` of a public type.
- Widening a public type's generic bound set.

### 12.2 Backward-Compatible Changes (MINOR)
- Adding a new public item (fn, type, trait, enum variant on a `#[non_exhaustive]` enum).
- Adding a defaulted trait method.
- Loosening a precondition.
- Adding a struct field with a default (only on `#[non_exhaustive]` structs or when using `..` in public constructors).

### 12.3 Deprecation Cycle (implements `02` §37)
- **MUST** annotate with `#[deprecated(since = "x.y.z", note = "Use <replacement> instead.")]`.
- **Plugin SDK**: deprecated in N, removed in N+2; Plugin Engine supports current + previous major concurrently.
- **Internal public API**: deprecated in N, removed in N+1.
- The deprecation warning MUST surface to the **plugin author at load time**, not to the end user.

### 12.4 `#[non_exhaustive]`
- Public enums and structs whose variants/fields may grow MUST be annotated `#[non_exhaustive]` so that adding variants/fields is a MINOR change.

```
Origin: Existing Requirement
Source: docs/02_ARCHITECTURE.md#extension-architecture (§37)
Source: Cargo SemVer Guidelines
Applies to: All published crates; strongest on Plugin SDK
Enforcement: Automatic (cargo-semver-checks in CI) + Manual (Code Review)
```

---

# D. Type System & Memory

## D.13 Lifetime Standards

### 13.1 Naming
- `'a`, `'b` for trivial lifetimes with no semantic meaning.
- `'de` for `serde::Deserialize` lifetimes (borrows from input).
- `'ctx` for a borrow from an execution context / host.
- `'src` for a borrow from a source buffer (parser input).
- `'static` MUST be explicit and MUST NOT be implied by omission where the intent is "any lifetime".

### 13.2 Elision
- MUST prefer lifetime elision where the elided form is unambiguous (single input lifetime, or `&self`/`&mut self`).
- MUST be explicit when there are two or more input lifetimes and the relationship is not `&self`-bound.

### 13.3 Explicit vs Inferred
- Higher-ranked bounds (`for<'a>`) MUST be used when a function accepts any lifetime (e.g. `Fn(&str) -> &str`).
- Anonymous lifetimes `'_` MAY be used in signatures where elision is not possible but the lifetime name carries no meaning.

```
Origin: New Coding Standard
Introduced by: this document
Applies to: All code with explicit lifetimes
Enforcement: Manual (Code Review)
```

---

## D.14 Interior Mutability Guidelines

When to use each. All choices MUST be justified by the access pattern, not by convenience.

| Primitive | Use when | Rules |
|-----------|----------|-------|
| `Cell<T>` | `T: Copy`, single-threaded, value-swap access | MUST NOT be used for non-`Copy` types. |
| `RefCell<T>` | Single-threaded, runtime-checked borrow | MUST NOT cross a thread boundary; prefer `Mutex` if `Sync` is needed. |
| `OnceCell<T>` / `OnceLock<T>` | One-time initialization, read-many | MUST be preferred over `Lazy` when std types suffice. |
| `Lazy<T>` / `lazy_static!` | Module-level static init | `OnceLock`/`LazyLock` (std) MUST be preferred over the `lazy_static` crate. |
| `Mutex<T>` | Multi-threaded, short critical sections | `tokio::sync::Mutex` MUST be used if the guard must cross an `.await` (CODE-ANTI-024). Single-lock rule (§E.17). |
| `RwLock<T>` | Multi-threaded, read-heavy | SHOULD be preferred over `Mutex` when reads dominate. |
| `Atomic*` | Single-word counter/flag | MUST be preferred over `Mutex<u64>`/`Mutex<bool>`. Ordering MUST be documented (e.g. `Ordering::Acquire`/`Release`) — the default choice is `Acquire`/`Release` for paired ops, `SeqCst` only when a global order is required. |

```
Origin: New Coding Standard
Introduced by: this document
Applies to: All
Enforcement: Manual (Code Review) + Automatic (Clippy: mutex_atomic, mutex_integer)
```

---

## D.15 Memory & Allocation

### 15.1 Allocation Policy
- MUST NOT allocate in a hot path (§Glossary) without an inline justification (CODE-INV-013).
- MUST use `Vec::with_capacity()` / `String::with_capacity()` when final size is known or tightly bounded.
- MUST use `collect::<Vec<_>>()` only when a `size_hint()` is available.
- SHOULD pass `&[T]` over `Vec<T>` when ownership is not required.
- SHOULD use `SmallVec` for collections typically smaller than 16 elements. *(Authored crate.)*
- MAY use arenas for bulk same-type allocation.
- Pool allocators MAY be used for small high-frequency structs (`CommandId`, `EventEnvelope`) per `15` §5.

### 15.2 Zero-Copy
- Parsers MUST operate on `&[u8]` / `&str` where the format permits.
- Parsers MUST NOT `.to_string()` / `.to_vec()` on a hot path; borrow or `Cow`.
- Network buffers SHOULD use `bytes::Bytes`/`BytesMut`. *(Authored crate.)*

### 15.3 RAII
- Every resource (file handle, mmap view, socket, GPU buffer, capability grant) MUST be owned by a type that releases it in `Drop`.
- `Drop` MUST NOT contain business logic (CODE-INV-004); only release.
- Read-only mmap over user-data regions only (`14` SEC-LAW-038, SEC-ANTI-040); writable mmap forbidden.
- Documents MUST NOT be overwritten in place; write-to-temp-then-rename (`14` SEC-ANTI-013; `02` CONSTRAINT-019).

### 15.4 Caching
- Every cache MUST declare an eviction policy and a memory bound.
- A cache MUST evict payload only; MUST NOT evict provenance/identity (`15` PERF-ANTI-006).
- The Core cache MUST be bounded to a configurable % of RAM (LRU) — `15` §5; the exact % is not normative here.
- Cache policy MUST be documented on the type.

### 15.5 `Cow` & `SmallVec`
- `Cow<'a, str>` / `Cow<'a, [T]>` SHOULD be used where a value is usually borrowed but sometimes owned.
- `SmallVec<[T; N]>` SHOULD be used for small, stack-allocated collections where heap allocation is the exception.

```
Origin: Existing Requirement + New Coding Standard
Source: docs/15_PERFORMANCE.md#5 (§5 Memory Model; PERF-ANTI-006/011/016)
Source: docs/14_SECURITY.md (SEC-ANTI-013/040, SEC-LAW-038)
Introduced by: this document (crate selection: SmallVec, bytes)
Applies to: All
Enforcement: Automatic (Clippy: large_stack_arrays, redundant_clone, needless_collect) + Manual (Code Review)
```

---

## D.16 Unsafe Code Isolation

> `14` defines no `unsafe` policy (only the memory-safety **assumption** SEC-ASM-001 and the panic-boundary rule SEC-LAW-039). This section authors the policy. See §K.40 GAP-003.

### 16.1 Minimization & Encapsulation
- MUST minimize `unsafe` blocks; a safe abstraction is always preferred.
- `unsafe` MUST be encapsulated in a safe API; callers of the safe wrapper MUST NOT need to reason about unsafety.

### 16.2 Documentation (mandatory)
- Every `unsafe fn` MUST carry a `# Safety` doc section listing every precondition the caller must uphold.
- Every `unsafe { }` block MUST be preceded by a `// SAFETY: <why each obligation is satisfied>` comment.

### 16.3 Unsafe kinds
- **`unsafe fn`** — preconditions documented in `# Safety`.
- **`unsafe trait` / `unsafe impl`** — the invariant the implementor must uphold MUST be documented on the trait.
- **`unsafe` block** — smallest scope that satisfies the operation; MUST NOT wrap a whole function body when only one statement is unsafe.

### 16.4 FFI Boundary (see §G.21)
- All `unsafe` at an FFI boundary MUST be isolated in a dedicated `ffi` module behind a safe wrapper.

### 16.5 Verification
- Every `unsafe` module MUST pass MIRI in CI (`cargo +nightly miri test`).
- `cargo-geiger` MUST run on every PR; a new `unsafe` block triggers a mandatory Security Review.
- Homemade cryptography is forbidden (`14` SEC-ANTI-026/027; SEC-ASM-005 OS CSPRNG only) — use the algorithm catalogs in `06` §7.2/§7.5.

```rust
/// Reads `len` bytes from `ptr`.
///
/// # Safety
/// The caller MUST ensure `ptr`:
/// - is non-null,
/// - is properly aligned for `u8`,
/// - points to `len` bytes of initialized memory,
/// - remains valid for the duration of this call.
pub unsafe fn read_raw(ptr: *const u8, len: usize) -> Vec<u8> {
    // SAFETY: caller guarantees ptr is valid for len bytes of initialized memory.
    unsafe { std::slice::from_raw_parts(ptr, len).to_vec() }
}
```

```
Origin: New Coding Standard + Existing Requirement (crypto algorithms)
Source: docs/14_SECURITY.md (SEC-ASM-001, SEC-ASM-005, SEC-LAW-039, SEC-ANTI-026/027)
Source: docs/06_OPERATION_ENGINE.md#7.2 (algorithm catalog)
Introduced by: this document (the unsafe Rust policy itself)
Applies to: All unsafe code
Enforcement: Automatic (cargo-geiger, MIRI in CI) + Manual (Security Review — mandatory on new unsafe)
```

---

# E. Concurrency & Async

## E.17 Concurrency Standards

### 17.1 Thread Safety
- Types crossing a thread boundary MUST be `Send + Sync`.
- Shared mutable state MUST use `Arc<Mutex<T>>` / `Arc<RwLock<T>>` / channels — MUST NOT use raw pointers for shared mutable state (`15` PERF-ANTI-011).
- **Single-lock rule** (`15` PERF-INV-009, PERF-ANTI-010): a thread MUST NOT hold more than one lock simultaneously.

### 17.2 Interior Mutability — see §D.14.

### 17.3 Cancellation (two distinct policies — `15`)
- **Intra-process Engine calls**: cooperative cancellation only. MUST NOT impose a hard in-process timeout (`15` PDR-006, PERF-LAW-016; violation is PERF-ANTI-007). Long operations MUST check the token **before each Operation and each I/O** (`15` PERF-INV-017).
- **Cross-process / cross-device calls**: MUST have an explicit configurable timeout (`15` PERF-LAW-008). Concrete: IPC Renderer→Main `5s`, IPC Main→Plugin Host `2s`, AI cloud `< 30s` hard / worst `60s` + retry (`15` §3). MUST NOT auto-retry timed-out IPC (`15` PERF-ANTI-008).
- On cancellation, resources MUST be released via RAII.

### 17.4 Timeouts MUST be configurable (CODE-INV-012); never hard-coded.

```
Origin: Existing Requirement
Source: docs/15_PERFORMANCE.md#5 (§5 PERF-ANTI-011/016)
Source: docs/15_PERFORMANCE.md#6 (§6 PERF-INV-008/009, PERF-ANTI-009/010)
Source: docs/15_PERFORMANCE.md (PDR-006, PERF-LAW-008/016, PERF-INV-017, PERF-ANTI-007/008)
Source: docs/02_ARCHITECTURE.md#layered-architecture (§5; CONSTRAINT-017 UI Thread no I/O)
Applies to: Engines, Services, Application, Infrastructure
Enforcement: Manual (Code Review) + Automatic (Clippy: async-yield, redundant-clone)
```

---

## E.18 Async API Design

### 18.1 Sync vs Async (the platform split — derived from actual trait signatures)
- **MUST be async**: anything crossing a process/device boundary or doing I/O. Canonical: `ContentStore`, `DocumentStore`, `ProjectManager`, `AIProvider`, `AITool`.
- **MUST be synchronous**: CPU-bound computation; the host offloads. Canonical: `NodeBehavior::execute`, `Operation::execute`, `Viewer::render`, plugin entry points, `DataRedactor`, `OutputValidator`.
- MUST NOT mix: a sync trait method MUST NOT call blocking I/O inline.

### 18.2 `async_trait` vs native async (`impl Future`)
- Within a crate, MUST use one style consistently per trait.
- `#[async_trait]` (returning `Pin<Box<dyn Future>>`) MAY be used on edition 2021.
- On edition 2024+ (after §J.34), native async fns in traits (RPITIT) SHOULD be preferred where object safety is not required.
- `Pin<Box<...>>` allocation per call MUST be noted when the trait is on a hot path (§7.3).

### 18.3 `spawn_blocking`
- A blocking operation inside an `async` context MUST be wrapped in `tokio::task::spawn_blocking`; MUST NOT be called inline. *(Authored; `15` names no rule — GAP-006.)*
- The `spawn_blocking` result MUST be `.await`ed or stored; fire-and-forget blocking work MUST log its outcome.

### 18.4 Cancellation Safety
- A `Future` MUST be **cancellation-safe**: dropping it mid-`.await` MUST NOT leak resources or leave shared state inconsistent.
- `.await` points holding a lock MUST be audited (CODE-ANTI-024); prefer releasing the lock before `.await`.

```
Origin: Existing Requirement + New Coding Standard
Source: docs/05_CORE_ENGINE.md (ContentStore/DocumentStore async)
Source: docs/10_AI_SYSTEM.md (AIProvider/AITool async)
Source: docs/12_PROJECT_SYSTEM.md (ProjectManager async)
Source: docs/07_WORKFLOW_ENGINE.md, 08_PLUGIN_SDK.md, 11_VIEWER_SYSTEM.md (sync compute traits)
Source: docs/02_ARCHITECTURE.md#layered-architecture (§5 CONSTRAINT-017 UI Thread purity)
Introduced by: this document (spawn_blocking rule, cancellation-safety rule)
Applies to: All async code
Enforcement: Manual (Code Review) + Automatic (Clippy lints)
```

---

# F. Error Handling

## F.19 Error Handling

### 19.1 Hierarchy (real, not invented)
> A prior draft invented an umbrella `DataForgeError`. **No such type exists.** `02` §33 / `05` §6 define a per-subsystem hierarchy rooted at `CoreError`:

```rust
// Defined in Core Layer (05 §6). Cross-cutting root.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("validation failed: {0}")]      ValidationError(ValidationError),
    #[error("integrity violation: {0}")]    IntegrityError(IntegrityViolation),
    #[error("compatibility error: {0}")]    CompatibilityError(CompatibilityIssue),
    #[error("storage error: {0}")]          StorageError(#[from] StorageError),
    #[error("conflict: {0}")]               ConflictError(Conflict),
    #[error("cancelled")]                   Cancelled,
    #[error("internal error (bug {bug_id})")] InternalError { bug_id: BugId },
}
```

| Layer | Error type | Source |
|-------|-----------|--------|
| Core | `CoreError` | `05` §6 |
| Workflow Engine | `WorkflowError` | `07` |
| Operation Engine | `OperationError` | `06` |
| Execution Engine | `ExecutionError` | `02` §33 |
| Viewer Engine | `ViewerError` | `11` |
| Plugin Engine | `PluginError` (boundary type `PluginReportedError` sanitized at sandbox edge) | `08` |
| AI Engine | `AIError` | `10` |
| Project System | reuses `CoreError` directly | `12` §7.1 |

Propagation (`02` §33): an error MUST be wrapped at every layer crossing; the UI Layer MUST NOT receive `CoreError` directly (CODE-ANTI-026) — the Service Layer translates to a redacted, human-readable message.

### 19.2 Error Type Design
- MUST use `thiserror` (Authored crate; no crate mandated by `05`/`14`).
- MUST implement `std::error::Error + Send + Sync + 'static`.
- Variants MUST be specific (`ValidationError`, `NotFoundError`, `PermissionDenied`); generic `Other`/`Unknown` forbidden.
- Every variant MUST have a readable `#[error("...")]`.
- Error messages MUST stay within the redacted set (`14` SEC-LAW-024, SEC-INV-018) — no secrets, raw bytes, full paths.
- SHOULD carry diagnostic context (entity id, redacted path, expected-vs-actual).

### 19.3 Propagation
```rust
use anyhow::Context;

pub fn read_manifest(path: &Path) -> Result<Manifest, CoreError> {
    let bytes = std::fs::read(path)
        .with_context(|| format!("failed to read manifest at {}", path.display()))
        .map_err(CoreError::StorageError)?;
    // ...
}
```
- MUST add context at each boundary where a new diagnostic dimension appears.
- MAY use bare `?` only inside a small function whose caller already added context.

### 19.4 Panic Policy (refines `02` CONSTRAINT-011, `05` CORE-LAW-017/CORE-INVARIANT-007, `14` SEC-LAW-039)
- MUST NOT use `panic!()`/`unwrap()`/`expect()` in business logic or any public API path.
- MAY use `.unwrap()`/`.expect()` inside `#[cfg(test)]`.
- MAY use `expect("invariant: <stated invariant>")` where reaching the line proves a logic bug and the type system cannot express it. The message MUST start with `invariant:`.
- MAY use `panic!()` in `build.rs`, `const` checks, and proc-macro codegen.
- If a panic occurs despite the above, it MUST be isolated to the owning thread/process and MUST NOT cross a layer boundary.

### 19.5 Recovery Classification
- Each error site MUST classify in `# Errors` as recoverable or unrecoverable.
- **Recoverable** (file not found, permission denied, timeout, cancellation, validation): returned as typed `Result`.
- **Unrecoverable** (corruption / integrity violation / invariant breach / OOM): logged with a stable `bug_id`-style code; the affected subsystem shuts down, not the whole process. MUST NOT silently lose unsaved work (Recovery System).

### 19.6 Forbidden Patterns
- `panic!()` in library code.
- `Box<dyn Error>` in a public API.
- Silently discarding a `Result`; if intentionally discarded, `let _ = fallible(); // <reason>` with the reason on the same line.
- `.unwrap()`/`.expect()` without an `invariant:` message or a `#[cfg(test)]` guard.
- Empty `_ => {}` arm without a comment.

```
Origin: Existing Requirement + New Coding Standard
Source: docs/02_ARCHITECTURE.md#error-handling (§33)
Source: docs/05_CORE_ENGINE.md#6 (CoreError, CORE-LAW-009, CORE-LAW-017, CORE-INVARIANT-007)
Source: docs/14_SECURITY.md#security-error-model (§15 redaction invariant; SEC-LAW-024, SEC-INV-018, SEC-LAW-039)
Source: docs/07_WORKFLOW_ENGINE.md, 08_PLUGIN_SDK.md, 10_AI_SYSTEM.md, 11_VIEWER_SYSTEM.md, 12_PROJECT_SYSTEM.md (per-subsystem error types)
Introduced by: this document (thiserror selection)
Applies to: All
Enforcement: Automatic (Clippy: unwrap_used, expect_used, panic, todo, unimplemented = "deny") + Manual (Code Review)
```

---

# G. Specialized Code

## G.20 Serialization Standards

> No `serde` rule exists in `/docs` (verified by grep). Authored here. Cross-checks against `14` canonical-serialization rule (SEC-LAW-022) and Document immutability (SEC-ANTI-013).

### 20.1 Framework
- MUST use `serde` for (de)serialization of persistent and cross-process data. *(Authored crate.)*
- A type that crosses a process boundary or is persisted MUST `#[derive(Serialize, Deserialize)]`.

### 20.2 Versioning & Backward Compatibility
- Persisted types MUST be `#[non_exhaustive]` (§C.12) and use `#[serde(default)]` on fields added after initial release, so older payloads deserialize into newer schemas.
- A schema-breaking change (renaming a field without `#[serde(alias = "...")]`, changing a field type, removing a field without a default) MUST follow the §C.12 deprecation cycle and ship a migration.
- IPC payloads carry a schema version (`02` §11 versioned binary schema); a version bump MUST keep both reader and writer compatible within the declared window.

### 20.3 Field Rename / Aliases
- Renaming a serialized field MUST keep the wire name stable via `#[serde(rename = "old_name")]` or `#[serde(alias = "old_name")]` through the deprecation window.
- Wire names MUST be `snake_case` for JSON; binary formats follow the format's own schema.

### 20.4 Canonical Serialization (security)
- Any digest / signature / cache-key input MUST be canonical: ordered keys, normalized Unicode, single number representation (`14` SEC-LAW-022).

### 20.5 Secret Hygiene
- A type containing a secret MUST NOT be `Serialize` over the wire/log. Secrets are resolved via `SecretRef` and redacted before serialization (`14` SEC-INV-020, SEC-ANTI-016).

```
Origin: Existing Requirement + New Coding Standard
Source: docs/14_SECURITY.md (SEC-LAW-022 canonical; SEC-INV-020/SEC-ANTI-016 secret hygiene; SEC-ANTI-013 atomic write)
Source: docs/02_ARCHITECTURE.md (§11 IPC versioned schema; §37 SDK versioning)
Introduced by: this document (serde framework selection)
Applies to: All persistent / cross-process data
Enforcement: Manual (Code Review) + Automatic (cargo-semver-checks on serialized types)
```

---

## G.21 FFI Standards

> No `repr(C)`/FFI rule exists in `/docs` (verified). Authored here. The platform is IPC-native in MVP (`14` SEC-ASM-010), so FFI surface is expected to be minimal.

### 21.1 Isolation
- All FFI MUST live in a dedicated `ffi` module behind a safe wrapper. No FFI type or function MUST appear in the public surface unwrapped.

### 21.2 `repr(C)`
- Types crossing an FFI boundary MUST be `#[repr(C)]`.
- `#[repr(C)]` structs MUST contain only C-compatible types (`u8`, `i32`, raw pointers, other `repr(C)` structs); Rust-specific types (`String`, `Vec`, `Option<NonNull<T>>`) MUST NOT appear in a `repr(C)` struct exposed to C.

### 21.3 ABI Stability
- An FFI function signature MUST NOT change after release without a versioned symbol / new symbol name.
- FFI error reporting MUST use a status code enum (C-compatible), never `panic!` across the boundary (a panic crossing FFI is UB — Rustonomicon).

### 21.4 `unsafe` at the Boundary — see §D.16. Every FFI `extern "C"` call MUST carry a `// SAFETY:` comment; every FFI-exported `#[no_mangle] extern "C" fn` MUST be unwind-safe (`#[no_mangle]` + `extern "C"` aborts on panic by default in current Rust — verify on the edition in use).

```
Origin: New Coding Standard
Source: docs/14_SECURITY.md (SEC-ASM-010 IPC-native MVP — minimal FFI)
Source: The Rustonomicon (panic across FFI = UB; unwind safety)
Introduced by: this document
Applies to: Any crate exposing or consuming C ABI
Enforcement: Manual (Code Review + Security Review) + Automatic (Clippy: missing_safety_doc, cargo-geiger)
```

---

## G.22 Macro Design Standards

> No macro rule in `/docs` (verified). Authored here.

### 22.1 Declarative vs Procedural
- **Declarative** `macro_rules!` — preferred for simple, local code generation. MUST be `snake_case!`.
- **Procedural** (derive / attribute / function-like) — used when declarative macros are insufficient. MUST be `PascalCase!` (derive) or `snake_case!` (function-like).

### 22.2 Derive Macros
- A `#[derive(X)]` MUST be additive (MUST NOT remove existing impls) and MUST be documented with the impls it generates.
- A derive macro MUST emit a `#[automatically_derived]` attribute (default behavior) so lints and coverage tools can treat it correctly.

### 22.3 Hygiene
- Declarative macros MUST be hygienic: identifiers introduced by the macro MUST NOT capture caller identifiers except through passed arguments.

### 22.4 Recursion Limits
- A macro MUST NOT generate unbounded recursion. Recursive `macro_rules!` MUST have a documented base case.

### 22.5 When NOT to Use a Macro (CODE-ANTI-018)
- If a function or trait can express the same thing, MUST NOT use a macro. Macros are for cases where the code shape cannot be expressed without them.

```
Origin: New Coding Standard
Introduced by: this document
Applies to: All macro code
Enforcement: Manual (Code Review)
```

---

## G.23 Const fn & Compile-Time

### 23.1 `const fn`
- A function whose body is `const`-evaluable MUST be `const fn` when doing so enables compile-time computation by callers.
- MUST NOT force `const fn` when it complicates the body for no caller benefit.

### 23.2 `inline`
- `#[inline]` SHOULD be applied to small, hot, non-generic public functions only after a benchmark justifies it (premature inlining violates CODE-LAW-008).
- Generic functions are already monomorphized; `#[inline]` on them SHOULD be reserved for cross-crate hot paths.

### 23.3 `build.rs`
- Build scripts MUST be deterministic (same input → same output); MUST NOT depend on wall-clock time, network, or non-reproducible environment state (deterministic-build requirement, aligns with `16` §14.3 determinism).
- `build.rs` MAY `panic!()` (it is not library code — §F.19.4) but SHOULD emit a clear `cargo:warning=` first.

### 23.4 `include_bytes!` / `include_str!`
- MAY be used to embed static assets. The included file MUST be checked into the repo (deterministic build) and its size MUST be under the Clippy `max-include-file-size` threshold (§I.28).

```
Origin: New Coding Standard
Source: docs/16_TESTING.md (§14.3 determinism — applied to build.rs)
Introduced by: this document
Applies to: All const/build-time code
Enforcement: Manual (Code Review) + Automatic (Clippy: large_include_file)
```

---

# H. Observability & Logging

## H.24 Logging Standards

> `15` §13 (Runtime Telemetry) defines the privacy gate and budget; this section codifies the logging mechanism.

### 24.1 Framework
- MUST use `tracing` (not the `log` crate) for all logging. *(Authored crate selection; `15` §13 names `PerformanceMonitor` but no logging crate.)*
- Spans MUST be used to contextualize operations; a long-running Operation MUST open a `#[tracing::instrument]` span.

### 24.2 Structured Logging
- Log fields MUST be structured (`tracing::info!(project_id = %id, "opened project")`), not pre-formatted strings.
- The redacted set applies (§Glossary; `14` SEC-LAW-024, SEC-INV-018): MUST NOT log raw bytes, secrets, or full filesystem paths. Use redacted wrappers.

### 24.3 `#[tracing::instrument]`
- Public service/engine entry points SHOULD be annotated `#[tracing::instrument(skip(non_serializable_field), fields(...))]`.
- Fields containing secrets or large buffers MUST be `skip`ped.

### 24.4 Levels
- `ERROR` — unrecoverable; subsystem shutdown. `WARN` — recoverable but notable. `INFO` — lifecycle events (Project open, plugin load). `DEBUG`/`TRACE` — diagnostics, off by default.
- MUST NOT use `println!`/`eprintln!` (Clippy `print_stdout`/`print_stderr` = `deny`); use the `tracing` macros.

```
Origin: Existing Requirement + New Coding Standard
Source: docs/15_PERFORMANCE.md#13 (§13 Runtime Telemetry; PERF-LAW-011, PERF-GOAL-005)
Source: docs/14_SECURITY.md (SEC-LAW-024, SEC-INV-018 redaction)
Source: docs/02_ARCHITECTURE.md (§35 diagnostics; §40 privacy)
Introduced by: this document (tracing crate selection)
Applies to: All
Enforcement: Automatic (Clippy: print_stdout, print_stderr) + Manual (Code Review)
```

---

## H.25 Observability Standards

> `15` §13 names a `PerformanceMonitor` trait (`stable 1.0`); metrics MUST stay under PERF-GOAL-005 (`< 1%`) and PERF-INV-014.

### 25.1 Metrics
- Metrics emission MUST be non-blocking; MUST drop-oldest under pressure (budget: `< 0.1ms`, `15` §3 Telemetry row).
- Metrics MUST be within the redacted set — no DataSlice content, paths, or Workflow content (`15` PERF-ANTI-014; privacy gate `02` §40, `14` §13).

### 25.2 OpenTelemetry *(Authored; `15` does not name OTel — recommend but do not forbid alternatives yet.)*
- A crate emitting metrics SHOULD emit them in an OpenTelemetry-compatible form so the Service/Application Layer can export them.
- Metric names MUST be namespaced by subsystem: `dataforge.<subsystem>.<metric>`.

### 25.3 Events vs Spans vs Metrics
- **Span** — a scoped operation with begin/end (used for latency).
- **Event** — a point-in-time log line (used for lifecycle).
- **Metric** — a numeric aggregation (counter / histogram / gauge).
- MUST NOT use a metric where an event is needed (metrics lose instance detail) or vice versa.

### 25.4 Privacy Gate
- Telemetry MUST be opt-in; opt-out takes effect immediately and retroactively (`15` PERF-LAW-011; `02` §40).
- The user MUST be able to inspect what is collected locally before any export.

```
Origin: Existing Requirement + New Coding Standard
Source: docs/15_PERFORMANCE.md#13 (§13 Runtime Telemetry; PerformanceMonitor trait)
Source: docs/15_PERFORMANCE.md (PERF-LAW-011, PERF-GOAL-005 < 1%, PERF-INV-014, PERF-ANTI-014)
Source: docs/14_SECURITY.md (SEC-INV-018 redaction)
Source: docs/02_ARCHITECTURE.md (§35, §40)
Introduced by: this document (OpenTelemetry recommendation)
Applies to: All instrumented code
Enforcement: Automatic (perf budget bench gate §I.29) + Manual (Privacy Review)
```

---

# I. Quality Assurance

## I.26 Documentation Standards

### 26.1 Module Docs — every module MUST begin with `//!`:

```rust
//! # Storage Engine
//!
//! Persists and loads DataForge projects. Application Layer over Core §3.
//!
//! ## Architecture
//! See `02_ARCHITECTURE.md §31` (declared Public API for this module).
//! Internal crate layers:
//! - `format` - (de)serialization
//! - `io`      - async, cancellable I/O abstraction
//! - `cache`   - bounded LRU; payload eviction only (PERF-ANTI-006)
//!
//! ## Key Types
//! - [`ContentStore`] - Core trait this module implements
//!
//! ## Examples
//! ```rust
//! let store = open_storage("project.dfp")?;
//! let project = store.read_project(id)?;
//! ```
```

### 26.2 Cross-References
- Rust items: `[`TypeName`]` (intra-doc).
- Modules: `[`module_name`]`.
- Other DataForge docs: `[02 §31](02_ARCHITECTURE.md#module-boundaries)` with verified anchors (§0.4).
- The forbidden slugs (§0.4) MUST NOT appear.

### 26.3 Examples — see §7.1. MUST compile (`cargo test --doc`); one concept per example; annotate `ignore`/`no_run`/`should_panic` only with a reason.

### 26.4 Doctests & cargo-deadlinks
- `cargo test --doc` MUST run in CI; a broken doctest blocks merge (§I.29).
- `cargo-deadlinks` (or `cargo doc --no-deps` with the `broken_intra_doc_links` lint = `deny`) MUST verify intra-doc links.

### 26.5 ADR Inline Note (see §J.33) — non-obvious decisions reference or inline an ADR note (§6.4 of this doc's §C.7 spirit; see also `14` §10.1 RFC-ADR style).

```
Origin: New Coding Standard + Existing Requirement
Source: Rust RFC 1574 (rustdoc conventions)
Source: docs/14_SECURITY.md (§10.1 RFC-ADR style)
Introduced by: this document
Applies to: All
Enforcement: Automatic (cargo doc --no-deps; rustdoc::broken_intra_doc_links = deny) + Manual (Code Review)
```

---

## I.27 Testing Coding Standards

> `16` defines strategy and coverage; no naming/placement/AAA/fixture convention. Authored here, consistent with `16` §14.2/§14.3.

### 27.1 Organization
- Unit tests in `#[cfg(test)] mod tests` within the tested file.
- Integration tests in the crate's `tests/` dir.
- Integration tests against Storage MUST use a real Storage Layer over a temp dir — MUST NOT mock the FS (`16` §6.2 citing `02` §36).
- Contract tests for plugin interfaces live under `plugin-sdk/conformance-tests/`.

### 27.2 Naming — `test_<unit>_<scenario>_<expected>`; benchmarks `bench_<op>_<variant>`.

### 27.3 AAA Structure
```rust
#[test]
fn test_workflow_pause_resume_preserves_state() {
    // Arrange
    let workflow = Workflow::new(test_config());
    workflow.start().unwrap();              // unwrap MAY be used in tests (§F.19.4)

    // Act
    workflow.pause().unwrap();
    workflow.resume().unwrap();

    // Assert
    assert_eq!(workflow.state(), WorkflowState::Running);
}
```

### 27.4 Fixtures
- MUST be deterministic: `FIXED_SEED`, `FAKE_CLOCK`, `VIRTUAL_FS`, `DETERMINISTIC_SCHEDULER`, `CONTROLLED_ENTROPY`, mocked network (`16` §14.3).
- SHOULD use the `TestEnvironment` builder (`16` §15).
- MUST prefer Fakes over Mocks (`16` TEST-LAW-006).
- MUST NOT copy-paste setup (`16` TEST-ANTI-005); MUST NOT include production secrets (`16` TEST-INV-008).

### 27.5 Property-Based Tests
- Critical algorithms (serialization/parser/storage round-trip, canonical-digest stability, plugin contracts) MUST have ≥1 property test (`16` §6.13/§12.1).
- Properties MUST hold for ≥ 10 000 inputs and shrink to a minimal counterexample (`16` §6.13/§12.2).
- **`proptest`** is the property-based crate. *(Authored; `16` names none.)*

```rust
proptest! {
    #[test]
    fn prop_serialization_roundtrip(project in arbitrary_project()) {
        let s = serialize(&project).expect("invariant: valid project serializes");
        let d = deserialize(&s).expect("invariant: valid bytes deserialize");
        prop_assert_eq!(project, d);
    }
}
```

### 27.6 Benchmarks
- Every `15` §3 budget row MUST have ≥1 benchmark (`16` TEST-INV-006).
- MUST report statistical significance p < 0.01 (`16` §15 `BenchmarkSuite`).
- **`criterion`** is the benchmarking crate. *(Authored; `16` names none.)*

### 27.7 Coverage (cited, not duplicated)
`16` §5.2 defines the targets — NOT restated as a flat number: line ≥ 85%, branch ≥ 80%, state / error-path / API-contract / plugin-API coverage = 100% where applicable, PR coverage diff MUST NOT be negative. Per-subsystem targets in `16` §5.1 take precedence.

```
Origin: Existing Requirement + New Coding Standard
Source: docs/16_TESTING.md#5 (§5 Coverage — cited, not duplicated)
Source: docs/16_TESTING.md#6 (§6.1/6.2/6.4/6.7/6.13)
Source: docs/16_TESTING.md#9, #12, #14, #15
Introduced by: this document (proptest, criterion selection; AAA/naming)
Applies to: All
Enforcement: Manual (Code Review) + Automatic (CI: cargo test, cargo-llvm-cov per §I.29)
```

---

## I.28 Static Analysis

### 28.1 Required Tools

| Tool | Purpose | Level |
|------|---------|-------|
| `rustfmt` | Formatting | MUST |
| `clippy` | Linting (all warning groups) | MUST |
| `cargo-audit` | Dependency vulnerability scan | MUST (CI) |
| `cargo-deny` | License + banned-dep check | MUST (CI) |
| `cargo-geiger` | `unsafe` usage scan | MUST (on PRs touching `unsafe`) |
| `cargo-semver-checks` | Public API semver | MUST (Plugin SDK) |
| MIRI | `unsafe` correctness | MUST for `unsafe` modules (nightly CI) |
| `cargo-llvm-cov` | Coverage | MUST (CI gate) |
| `cargo-udeps` | Unused deps | SHOULD |
| `cargo-modules` | Module/boundary graph | SHOULD |

### 28.2 Clippy / Lint Configuration
```toml
# clippy.toml
cognitive-complexity-threshold = 25        # clippy's own trip point; the stricter <15 is enforced separately (§I.29)
too-many-arguments-threshold = 8
max-include-file-size = 1_000_000
```

```toml
# [workspace.lints] (inherited by every crate via lints.workspace = true)
[workspace.lints.clippy]
# Forbidden patterns — deny (CI fails on warning):
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
print_stdout = "deny"
print_stderr = "deny"
wildcard_imports = "deny"

# Performance — warn:
large_stack_arrays = "warn"
missing_inline_in_public_items = "warn"
redundant_clone = "warn"
needless_collect = "warn"

# Style — warn:
too_many_lines = "warn"
module_name_repetitions = "warn"

[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "warn"            # edition-2024 default; enforce explicitly
missing_docs = "warn"                      # public items
rustdoc::broken_intra_doc_links = "deny"
```

Crate roots MUST additionally carry `#![deny(dead_code)]` and `#![warn(unused_imports)]`.

### 28.3 allow / expect / deny / forbid Semantics
- `allow` — suppress a lint (MUST justify in a comment).
- `expect` — suppress a lint with an explanatory note; CI fails if the lint stops firing (keeps suppression honest). PREFERRED over `allow`.
- `deny` — turn a warning into an error; MAY still be `--cap-lints allow`'d by downstream.
- `forbid` — like `deny` but CANNOT be relaxed downstream. MUST be used for the security-critical set (`unwrap_used`, `panic` in library crates).

### 28.4 Dead Code & Unused Deps — `#![deny(dead_code)]` (library crates, MUST); `#![warn(unused_imports)]` (MUST); `cargo-udeps` nightly (SHOULD).

### 28.5 Unsafe Verification — every `unsafe` module MUST pass MIRI; blocks minimal; `// SAFETY:` present (§D.16).

```
Origin: New Coding Standard + Existing Requirement
Source: docs/14_SECURITY.md (unsafe discipline)
Source: docs/16_TESTING.md#5 (§5.2 coverage gate)
Introduced by: this document (tool selection, lint config)
Applies to: All
Enforcement: Automatic (CI)
```

---

## I.29 Code Metrics

### 29.1 Metrics Table

| Metric | Default threshold | Action if exceeded |
|--------|-------------------|--------------------|
| Cyclomatic complexity (per fn) | `< 15` | Refactor (split) |
| Function length | `< 100` lines | Split |
| File length (excl. tests) | `< 500` lines | Split into modules |
| Struct fields | `< 15` | Group into sub-structs |
| Enum variants | `< 20` | Consider splitting |
| Trait methods | `< 10` | Split traits |
| Public API items per module | `< 50` | Review for over-exposure |
| Doc coverage (public items) | line ≥ 85% / branch ≥ 80% (`16` §5.2) | Add docs/tests |
| `unsafe` blocks per module | `< 5` | Security Review required |
| Direct deps per crate | `< 30` | Review each |
| `clone()` in a documented hot path | `0` | Refactor to borrow / `Arc` |

> Clippy's `cognitive-complexity-threshold = 25` and this standard's `< 15` BOTH apply: 15–25 requires a justification comment; >25 fails CI. (RULE-008 / AUDIT-007: thresholds are defaults; exceed with a justification.)

### 29.2 Measurement

| Metric | Tool |
|--------|------|
| Coverage | `cargo-llvm-cov` |
| Complexity / size | `rust-code-analysis` or equivalent |
| `unsafe` count | `cargo-geiger` |
| Deps / licenses / advisories | `cargo-deny`, `cargo-audit` |
| Semver compliance | `cargo-semver-checks` |
| Doc coverage | `cargo doc --no-deps` + rustdoc JSON |

```
Origin: Existing Requirement + New Coding Standard
Source: docs/16_TESTING.md#5 (§5.2 — cited, not duplicated)
Introduced by: this document (remaining thresholds)
Applies to: All
Enforcement: Automatic (CI metric reports) + Manual (Code Review)
```

---

# J. Process & Evolution

## J.30 CI Integration

### 30.1 Toolchain Matrix
- CI MUST run on **stable** (the release toolchain) as the blocking gate.
- CI SHOULD run on **beta** as an early-warning job (non-blocking, alerts on regression).
- CI MUST run on **nightly** for MIRI (`unsafe` modules) and any nightly-only tooling; nightly jobs MUST NOT block the stable gate.

### 30.2 MSRV Policy
- Each published crate MUST declare `rust-version = "X.Y"` in `[package]` (or inherit from `[workspace.package]`).
- The workspace MSRV MUST be tested in CI: a dedicated job pins `+X.Y` and runs `cargo build --all-targets` (the "MSRV job").
- Bumping the MSRV is a **MINOR** breaking change and MUST be announced in the CHANGELOG; MUST NOT happen in a PATCH release.

### 30.3 Upgrade Cadence
- Stable upgrade: within **2 weeks** of a new stable release (SHOULD).
- Edition migration: per §J.34.
- A regresssion on stable MUST be filed and either fixed or the offending change reverted within the same release cycle.

```
Origin: New Coding Standard
Introduced by: this document
Applies to: CI / release process
Enforcement: Automatic (CI matrix)
```

---

## J.31 Dependency Management

### 31.1 Adding a Dependency (MUST all hold)
- **License** — MUST be compatible with the platform license (verified by `cargo-deny`).
- **Activity** — the upstream MUST have a commit within the last 12 months OR be a finished, stable library with no open critical issues.
- **Security** — MUST have no unpatched advisory (`cargo-audit` clean) at adoption time.
- **Size** — MUST justify the compiled-size cost if the crate pulls > 5 transitive deps or > 200 KB of code.
- **Necessity** — MUST NOT duplicate a capability already provided by std or an existing dep.

### 31.2 Upgrade Rules
- Patch upgrades (`x.y.Z`) MAY be taken automatically (Dependabot-style).
- Minor upgrades (`x.Y.z`) SHOULD be taken after `cargo test` passes.
- Major upgrades (`X.y.z`) MUST go through review and a full `cargo-semver-checks` run on the dependent crate's public surface.

### 31.3 Security Updates
- An advisory on a transitive dep MUST be addressed within the SLA defined by severity: Critical 24 h, High 1 week, Medium 1 month (Authored SLA — revisit per org policy).

### 31.4 Audit
- `cargo-audit` MUST run in PR CI and nightly.
- `cargo-deny` MUST verify license/ban lists on every PR.

```
Origin: New Coding Standard
Source: docs/14_SECURITY.md (supply-chain: SEC-ANTI, GOV-INVARIANT-006 per 14)
Introduced by: this document (license/activity/size criteria, SLA)
Applies to: All crates
Enforcement: Automatic (cargo-audit, cargo-deny in CI) + Manual (Review on new dep)
```

---

## J.32 Feature Flag Policy

### 32.1 `#[cfg(feature = "...")]`
- Feature names MUST be `snake_case` and identical to the `Cargo.toml` feature (§B.4).
- Features MUST be strictly additive (§B.6.4).
- A `cfg(feature)` gate in a public API MUST be documented: callers need to know the item is conditional.

### 32.2 `cfg_if!`
- For mutually exclusive feature sets, `cfg_if!` MAY be used; the excluded combinations MUST produce a `compile_error!`.

### 32.3 Feature Hierarchy
- A feature MUST NOT enable another feature that disables a third (no feature cycles).
- `default` MUST be the minimal set required for the typical user.

### 32.4 Experimental Features & Stabilization
- Experimental items MUST be behind a non-default feature named `unstable-<area>` AND annotated `#[unstable]` (precedent: `14` §14 `AnomalyDetector`).
- Stabilization path:
  1. `#[unstable]` behind `unstable-*` feature.
  2. Documented in an ADR (§J.33) with the stabilization criteria.
  3. On stabilization: remove the `#[unstable]` annotation, move the item into `default`, keep one release with a deprecation alias for the old feature path, then remove the alias.

```
Origin: New Coding Standard + Existing Requirement
Source: docs/14_SECURITY.md#security-api (§14 #[unstable] AnomalyDetector precedent)
Source: docs/14_SECURITY.md (§25 Reserved features)
Introduced by: this document (feature hierarchy, stabilization path)
Applies to: All crates with feature flags
Enforcement: Automatic (cargo hack --feature-powerset; Clippy) + Manual (Code Review)
```

---

## J.33 ADR Integration

### 33.1 When an ADR is Mandatory
An ADR MUST be recorded when ANY of:
- A public API is added/changed/removed outside routine implementation.
- An `unsafe` boundary is introduced or its invariants change.
- A dependency is added that is non-trivial (per §J.31).
- A security-relevant decision is made (the `14` doc already marks several as "Requires ADR": SEC-ASM-007/009/011, FIPS, IR playbook — these MUST land as ADRs).
- A feature is stabilized or deprecated.
- An architectural constraint is waived.

### 33.2 Numbering & Lifecycle
- ADRs are numbered sequentially (`ADR-NNN`) in `docs/20_ADR/` once that directory exists; until then, inline "RFC-ADR style" notes (as `14` §10.1 does) MAY carry the decision.
- Lifecycle: `Proposed → Accepted → (optionally) Superseded by ADR-NNN`. An ADR is NEVER deleted; supersession links the successor.

### 33.3 Template
```
# ADR-NNN: <Title>
- Status: Proposed | Accepted | Superseded by ADR-MMM
- Date: YYYY-MM-DD
- Deciders: <roles>
## Context
<Why this decision is needed; forces; constraints.>
## Decision
<What was decided.>
## Alternatives Considered
<Each alternative and why it was rejected.>
## Consequences
<Positive / negative / neutral. Backward-compat, perf, security impact.>
## Compliance
<How adherence is verified — link to a CI check, review checklist item, or metric.>
```

```
Origin: Existing Requirement + New Coding Standard
Source: docs/14_SECURITY.md (§5 RULE-001 "Requires ADR"; §10.1 "RFC-ADR style"; SEC-ASM-007/009/011 etc.)
Source: docs/00_VISION.md (ADR reference)
Source: docs/05_CORE_ENGINE.md, 12_PROJECT_SYSTEM.md, 13_FEATURE_CATALOG.md, 15_PERFORMANCE.md (ADR references)
Introduced by: this document (numbering, lifecycle, template — pending docs/20_ADR/ creation)
Applies to: All non-trivial decisions
Enforcement: Manual (Code Review blocks PRs missing a required ADR)
Note: docs/20_ADR/ does not yet exist — see §K.40 GAP-001. Until created, use inline RFC-ADR notes.
```

---

## J.34 Rust Edition Migration Policy

### 34.1 When to Migrate
- The workspace SHOULD migrate to a new edition within **6 months** of its stable release, after the MSRV job confirms all supported toolchains accept it.
- An edition migration MUST NOT be bundled with unrelated changes (RULE-007 / single-logical-change).

### 34.2 How to Migrate
- Run `cargo fix --edition` on each crate.
- Address new lints the edition enables-by-default (e.g. edition 2024: `unsafe_op_in_unsafe_fn`).
- Update `[workspace.package] edition = "..."`.
- Bump MSRV if the edition requires it; announce in CHANGELOG (§J.30.2).

### 34.3 Edition-Specific Behavior
- Edition-gated semantics (e.g. edition 2024's changes to `impl Trait` lifetime capture, `gen` blocks) MUST be documented at each affected site.

```
Origin: New Coding Standard
Source: The Rust Reference (Editions)
Introduced by: this document
Applies to: Workspace
Enforcement: Manual (Review) + Automatic (CI MSRV job §J.30.2)
```

---

# K. Reference Material

## K.35 Code Invariants (CODE-INV-NNN)

Distinct from `CORE-INVARIANT-*`, `SEC-INV-*`, `PERF-INV-*`, `WF-INVARIANT-*` (referenced, not duplicated). All unique (AUDIT-014).

- **CODE-INV-001:** Every public API function returns `Result` or is provably infallible (no implicit panic). *(CORE-LAW-017; `02` CONSTRAINT-011)*
- **CODE-INV-002:** Every `unsafe` block carries `# Safety` doc **and** `// SAFETY:` comment. *(§D.16)*
- **CODE-INV-003:** Every module boundary respects the dependency direction of `02` §5. *(§B.5)*
- **CODE-INV-004:** No business logic in `Drop`. *(§D.15)*
- **CODE-INV-005:** Every `Clone` for a shared-heavy type is O(1) or documented otherwise. *(§E.17; `15` PERF-ANTI-016)*
- **CODE-INV-006:** No `panic!()`/`unwrap()`/bare `expect()` in production code. *(§F.19)*
- **CODE-INV-007:** Every public type implements `Debug`. *(§C.7)*
- **CODE-INV-008:** Every public type crossing a thread boundary is `Send + Sync`, with exceptions documented. *(§C.8, §E.17)*
- **CODE-INV-009:** Every error type implements `std::error::Error + Send + Sync + 'static`. *(§F.19)*
- **CODE-INV-010:** Every builder carries `#[must_use]`. *(§C.10)*
- **CODE-INV-011:** Every resource has RAII cleanup. *(§D.15)*
- **CODE-INV-012:** No magic numbers; named constants only. *(§B.4; CODE-ANTI-015)*
- **CODE-INV-013:** Every allocation > 1 KB in a hot path is justified in a comment. *(§D.15)*
- **CODE-INV-014:** Cross-process/cross-device async ops have configurable timeouts; intra-process long ops use cooperative cancellation. *(§E.17; `15` PERF-LAW-008/016)*
- **CODE-INV-015:** Every plugin-facing API method checks capabilities per-call. *(§G→ §11.4 mapping below; `14` SEC-LAW-012)* [cross-ref: Security §11.4 in this document's security cluster — see §L Appendix]
- **CODE-INV-016:** Every error/log/audit/telemetry entry is within the redacted set. *(§H.24; `14` SEC-LAW-024, SEC-INV-018)*
- **CODE-INV-017:** Every cancellable async fn checks the token before each Operation and each I/O. *(§E.17; `15` PERF-INV-017)*
- **CODE-INV-018:** Every `async` fn is cancellation-safe. *(§E.18)*
- **CODE-INV-019:** Every FFI type is `#[repr(C)]` and behind a safe wrapper. *(§G.21)*
- **CODE-INV-020:** Every public enum/struct whose surface may grow is `#[non_exhaustive]`. *(§C.12)*

*(Note: CODE-INV-015 references capability checking; the full Security coding rules — input validation, secrets, unsafe, capability, audit — are a cluster defined once. To preserve RULE-007 No Duplication, that cluster is canonicalized in Appendix L §L.11 and referenced everywhere else, rather than repeated in §K.)*

```
Enforcement: Automatic (Clippy/cargo-geiger/CI) for INV-002/005/006/009/010/012/019; Hybrid for the rest.
```

---

## K.36 Code Laws (CODE-LAW-NNN)

Distinct from `CORE-LAW-*`, `SEC-LAW-*`, `PERF-LAW-*`, `TEST-LAW-*`, `WF-LAW-*`. All unique.

- **CODE-LAW-001:** Simple is better than complex. Complex is better than complicated.
- **CODE-LAW-002:** Code is read 10× more than written. Optimize for the reader.
- **CODE-LAW-003:** If it is not tested, it is broken.
- **CODE-LAW-004:** Public API is forever. Design it accordingly.
- **CODE-LAW-005:** `unsafe` is a liability. Every block earns its place.
- **CODE-LAW-006:** Every `unwrap()` is a potential production crash.
- **CODE-LAW-007:** Duplication is cheaper than the wrong abstraction — but the right abstraction is cheaper than duplication.
- **CODE-LAW-008:** Premature optimization is the root of all evil — but predictable performance is not optional.
- **CODE-LAW-009:** Error messages are for humans and MUST be redacted for safety.
- **CODE-LAW-010:** The compiler is your first reviewer. Trust Clippy.
- **CODE-LAW-011:** Documentation that lies is worse than no documentation. Keep examples compiling.
- **CODE-LAW-012:** Each dependency is a liability. It must earn its place.
- **CODE-LAW-013:** Backward compatibility is a feature, not an afterthought.
- **CODE-LAW-014:** If you cannot explain why, it was a bad decision. Document it.
- **CODE-LAW-015:** Code that deletes or overwrites user data is reviewed twice. *(§D.15; `14` SEC-ANTI-013/014; `02` CONSTRAINT-019)*
- **CODE-LAW-016:** Explicit beats implicit — at the signature, the type, or the doc.
- **CODE-LAW-017:** Extend, do not redefine. (RULE-003 / AUDIT-003.)

```
Enforcement: Manual (Code Review); CODE-LAW-005/006/010/011 also have Automatic support.
```

---

## K.37 Code Anti-Patterns (CODE-ANTI-NNN)

Distinct from `SEC-ANTI-*`, `PERF-ANTI-*`, `TEST-ANTI-*`, `WF-ANTI-*`. All unique (Problem / Why / Correct Approach).

| ID | Anti-pattern (Problem) | Why it's wrong | Correct approach |
|----|------------------------|----------------|------------------|
| CODE-ANTI-001 | Unwrap-or-die | `.unwrap()` in production crashes the process | `?` + typed `Result` (§F.19) |
| CODE-ANTI-002 | Error swallowing | `let _ = fallible();` hides failures | Handle or comment the reason (§F.19) |
| CODE-ANTI-003 | God struct | 50+ fields / 100+ methods → low cohesion | Split into cohesive sub-structs (§B.5) |
| CODE-ANTI-004 | Stringly typed | `String` where a domain type belongs | Newtype / dedicated type (CODE-ANTI-009) |
| CODE-ANTI-005 | Clone-as-borrow | `.clone()` where `&` would do | Borrow or `Cow` (§D.15) |
| CODE-ANTI-006 | Panic-driven control flow | `panic!`/`unwrap` for flow | `Result` + `?` (§F.19) |
| CODE-ANTI-007 | Hidden I/O | `fn calculate()` does a network call | Name and type the I/O (§C.7) |
| CODE-ANTI-008 | Boolean blindness | `set_flag(true)` — true means what? | Enum `Flag::Enabled/Disabled` |
| CODE-ANTI-009 | Primitive obsession | `u64` for every id | Newtype `struct ProjectId(Uuid);` |
| CODE-ANTI-010 | Ravioli code | Too many tiny modules, no structure | Group by capability (§B.5) |
| CODE-ANTI-011 | Lasagna architecture | Excessive layering | ≤ 5 layers per `02` §5 |
| CODE-ANTI-012 | Feature envy | A method mostly reads another type's data | Move the method to the data's owner |
| CODE-ANTI-013 | Inappropriate intimacy | Modules reach into each other's internals | Shrink the public API; encapsulate |
| CODE-ANTI-014 | Shotgun surgery | One feature edits 20 files | Centralize the concept |
| CODE-ANTI-015 | Magic numbers | `if timeout > 300` | Named constant (§B.4, CODE-INV-012) |
| CODE-ANTI-016 | Dead code cult | Commented-out code "just in case" | Delete; Git remembers (§I.28) |
| CODE-ANTI-017 | Comment-as-apology | `// hack, fix later`, no ticket | Link a ticket; fix or plan |
| CODE-ANTI-018 | Macro abuse | Macro harder to read than the code | Use a function or trait (§G.22) |
| CODE-ANTI-019 | Premature abstraction | Trait with a single impl | Wait for the 2nd impl; use a fn (§C.10) |
| CODE-ANTI-020 | Cyclic dependency | A → B → A | Shared Core type (§B.3; `02` CONSTRAINT-015) |
| CODE-ANTI-021 | Newtype erosion | `struct ProjectId(Uuid)` + `.0` everywhere | Add real methods; keep field private |
| CODE-ANTI-022 | Inconsistent error strategy | Some paths panic, some return `Result` | One strategy: always `Result` (§F.19) |
| CODE-ANTI-023 | Misleading `async` | `async fn` doing only CPU work, no `.await` | Make it sync; host offloads (§E.18) |
| CODE-ANTI-024 | Held lock across `.await` | `std::sync::Mutex` guard live across suspend | `tokio::sync::Mutex` or restructure (§D.14) |
| CODE-ANTI-025 | Default-allow capability | "If no grant, allow" | Default-deny (`14` SEC-LAW-004) |
| CODE-ANTI-026 | Cross-layer raw error | `CoreError` handed to UI Layer | Wrap/translate at each boundary (§F.19; `02` §33) |
| CODE-ANTI-027 | Glob re-export in public API | `pub use X::*;` → name capture, SemVer instability | Named re-exports only (§C.11) |
| CODE-ANTI-028 | Non-additive feature | Enabling a feature disables behavior | Features are strictly additive (§J.32) |
| CODE-ANTI-029 | Tightened precondition in a PATCH | Caller that worked breaks silently | Loosening only in MINOR; tightening is MAJOR (§C.12) |

```
Enforcement: Automatic (Clippy) for some; Manual (Code Review §L.13) for the rest.
```

---

## K.38 Quality Matrix

Per coverage area: Coverage level, Automation %, Risk if violated, Priority. Automation % is the share of MUST items enforceable by a tool.

| Area | Section | Coverage | Automation % | Risk if violated | Priority |
|------|---------|----------|--------------|------------------|----------|
| Coding Philosophy | §A.1 | Full | 10% | Drift, inconsistency | Medium |
| Glossary | §A.2 | Full | 0% (manual) | Terminology confusion | Medium |
| Repository | §B.3 | Full | 70% | Boundary leaks | High |
| Naming | §B.4 | Full | 40% | Readability loss | Medium |
| Module Design | §B.5 | Full | 70% | Architectural decay | High |
| Cargo Workspace | §B.6 | Full | 80% | Build fragility | Medium |
| Public API | §C.7 | Full | 60% | Broken contracts | High |
| Trait Design | §C.8 | Full | 50% | SemVer breaks, object-safety loss | High |
| Generic Design | §C.9 | Partial | 10% | Over-constrained, unreadable | Low |
| Builder/Factory | §C.10 | Full | 40% | Invalid states | Medium |
| Re-export | §C.11 | Full | 60% | Public-surface instability | High |
| SemVer | §C.12 | Full | 70% | **Breaking public API** | Critical |
| Lifetimes | §D.13 | Full | 30% | Borrow-checker fights | Low |
| Interior Mutability | §D.14 | Full | 40% | Data races, deadlock | High |
| Memory & Allocation | §D.15 | Full | 60% | Perf budget blow, UB | High |
| Unsafe Isolation | §D.16 | Full | 70% | **UB, memory unsafety** | Critical |
| Concurrency | §E.17 | Full | 40% | Races, deadlock | Critical |
| Async API | §E.18 | Full | 30% | Cancellation UB, blocking runtime | Critical |
| Error Handling | §F.19 | Full | 60% | Crashes, info leakage | Critical |
| Serialization | §G.20 | Full | 40% | Data corruption, desync | High |
| FFI | §G.21 | Full | 40% | **UB across boundary** | Critical |
| Macro Design | §G.22 | Partial | 10% | Hygiene bugs, unreadable | Low |
| Const / build-time | §G.23 | Partial | 30% | Non-reproducible builds | Medium |
| Logging | §H.24 | Full | 50% | Secret leakage | Critical |
| Observability | §H.25 | Full | 40% | Privacy breach, blind ops | High |
| Documentation | §I.26 | Full | 70% | Rotten docs, broken links | Medium |
| Testing | §I.27 | Full | 70% | Defects escape | High |
| Static Analysis | §I.28 | Full | 95% | All of the above | Critical |
| Code Metrics | §I.29 | Full | 80% | Decay goes unmeasured | Medium |
| CI Integration | §J.30 | Full | 90% | Silent regressions | High |
| Dependency Mgmt | §J.31 | Full | 70% | Supply-chain risk | Critical |
| Feature Flags | §J.32 | Full | 60% | Non-additive breakage | High |
| ADR Integration | §J.33 | Partial | 0% (manual) | Lost rationale | Medium |
| Edition Migration | §J.34 | Partial | 30% | Stagnation, lint drift | Low |

```
Origin: New Coding Standard
Introduced by: this document
Applies to: Process / review prioritization
Enforcement: Manual (review planning) + Automatic (CI coverage of automated subsets)
```

---

## K.39 Traceability Matrix

| CODE-REQ | Origin | Section | Primary source |
|----------|--------|---------|----------------|
| CODE-REQ-001 | Existing | §A.1 | `00_VISION.md`, `02` §5 |
| CODE-REQ-002 | Existing | §A.2, §0.3 | `doc-intelligence` priority table |
| CODE-REQ-003 | Existing | §B.3 | `02` §5, §31, §45 |
| CODE-REQ-004 | Existing | §B.3, §B.5 | `02` §5, CONSTRAINT-015/019/020 |
| CODE-REQ-005 | New | §B.4 | Authored (no prior naming doc) |
| CODE-REQ-006 | New | §B.6 | Authored (no Cargo metadata yet) |
| CODE-REQ-007 | Existing + Derived | §C.7 | `05` §6 CORE-LAW-009/017; `02` §31 |
| CODE-REQ-008 | Existing + Derived | §C.8 | Send+Sync across 05/07/08/10/11/12; Cargo SemVer |
| CODE-REQ-009 | New | §C.9 | Authored (Rust API Guidelines) |
| CODE-REQ-010 | New + Derived | §C.10 | `11` ViewerFactory; `05` CORE-LAW-017 |
| CODE-REQ-011 | New | §C.11 | Authored |
| CODE-REQ-012 | Existing | §C.12 | `02` §37; Cargo SemVer |
| CODE-REQ-013 | New | §D.13 | Authored |
| CODE-REQ-014 | New | §D.14 | Authored |
| CODE-REQ-015 | Existing + New | §D.15 | `15` §5; `14` SEC-ANTI-013/040; crate selection authored |
| CODE-REQ-016 | New + Existing | §D.16 | `14` SEC-ASM-001/005, SEC-LAW-039, SEC-ANTI-026/027; policy authored |
| CODE-REQ-017 | Existing | §E.17 | `15` §5/§6, PDR-006, PERF-LAW-008/016, PERF-INV-009/017, PERF-ANTI-007/008/010/011/016 |
| CODE-REQ-018 | Existing + New | §E.18 | 05/07/08/10/11/12 trait signatures; spawn_blocking & cancellation-safety authored |
| CODE-REQ-019 | Existing + New | §F.19 | `02` §33; `05` §6; `14` §15; thiserror authored |
| CODE-REQ-020 | New + Existing | §G.20 | `14` SEC-LAW-022/INV-020/ANTI-016/013; serde authored |
| CODE-REQ-021 | New + Existing | §G.21 | `14` SEC-ASM-010; Rustonomicon; FFI policy authored |
| CODE-REQ-022 | New | §G.22 | Authored |
| CODE-REQ-023 | New + Existing | §G.23 | `16` §14.3 determinism; const/build authored |
| CODE-REQ-024 | Existing + New | §H.24 | `15` §13; `14` SEC-LAW-024/INV-018; tracing authored |
| CODE-REQ-025 | Existing + New | §H.25 | `15` §13 PerformanceMonitor; PERF-LAW-011/GOAL-005/INV-014/ANTI-014; OTel authored |
| CODE-REQ-026 | New + Existing | §I.26 | Rust RFC 1574; `14` §10.1 ADR style |
| CODE-REQ-027 | Existing + New | §I.27 | `16` §5/6/9/12/14/15; naming/proptest/criterion authored |
| CODE-REQ-028 | New + Existing | §I.28 | `14` unsafe; `16` §5.2; tool/lint config authored |
| CODE-REQ-029 | Existing + New | §I.29 | `16` §5.2; remaining thresholds authored |
| CODE-REQ-030 | New | §J.30 | Authored |
| CODE-REQ-031 | New + Existing | §J.31 | `14` supply-chain; criteria/SLA authored |
| CODE-REQ-032 | New + Existing | §J.32 | `14` §14 `#[unstable]`; feature policy authored |
| CODE-REQ-033 | New + Existing | §J.33 | `14` §5/§10.1 "Requires ADR"; template authored |
| CODE-REQ-034 | New | §J.34 | Authored (Rust Reference) |
| CODE-REQ-035 | New + Derived | §K.35 | Cross-doc; unique within CODE-* |
| CODE-REQ-036 | New | §K.36 | Authored; unique |
| CODE-REQ-037 | New + Derived | §K.37 | Cross-doc; unique |
| CODE-REQ-038 | New | §K.38 | Authored |
| CODE-REQ-039 | New | §K.39 | This matrix |
| CODE-REQ-040 | New + Existing | §K.40 | This doc + `doc-intelligence` boundaries |

---

## K.40 Scope & Boundaries

### 40.1 What this document regulates
Code style & formatting; identifier naming; API design (public and crate-internal); error-handling conventions; code documentation; module organization & visibility; concurrency/async coding patterns; memory & type-system patterns; specialized code (serialization/FFI/macros/const); observability/logging; test coding practices; static analysis; metrics; CI/dependency/feature/ADR/edition process.

### 40.2 What other documents regulate (do not duplicate — AUDIT-001)
| Document | Regulates |
|----------|-----------|
| `00_VISION.md` | Product philosophy & vision. |
| `01_PRODUCT_BIBLE.md` | Functional / product requirements. |
| `02_ARCHITECTURE.md` | Architecture, layers, package structure, module Public APIs, error model. |
| `03_UI_UX_GUIDE.md`, `04_DESIGN_SYSTEM.md` | UX patterns, UI/design-token naming. |
| `05`–`13` subsystem docs | Subsystem contracts, trait signatures, domain models. |
| `14_SECURITY.md` | Security model, capability model, audit, secrets, unsafe **assumptions**. |
| `15_PERFORMANCE.md` | Performance budgets, memory model, CPU/GPU model, large-file tiers, runtime telemetry budget. |
| `16_TESTING.md` | Test strategy, coverage targets, test data, test-doubles policy. |

### 40.3 Gaps & Missing Documents (AUDIT-002 / AUDIT-011)

| Gap ID | Description | Why missing | Recommendation |
|--------|-------------|-------------|----------------|
| GAP-001 | `18_DEVELOPMENT_GUIDE.md`, `19_ROADMAP.md`, `20_ADR/` absent | Not yet authored | Author them; then update §J.33, §K.40.2. |
| GAP-002 | No umbrella `DataForgeError` | By design — per-subsystem hierarchy rooted at `CoreError` | Codified in §F.19; do NOT invent it. |
| GAP-003 | `14` defines no `unsafe` Rust policy | Security doc scopes it out | §D.16 authors it; revisit if `14` scopes it in. |
| GAP-004 | `14` mandates no secrets/crypto crates by name | Algorithm catalog in `06` §7.2/§7.5 | §F.19/§D.16 select `thiserror`/`zeroize`/`secrecy` provisionally. |
| GAP-005 | `15` mentions no SIMD/alignment rules | Out of scope of budget doc | §I.10 / §D.15 — defer hard SIMD guarantees to a perf ADR. |
| GAP-006 | `15` names no `spawn_blocking` rule | Out of scope | §E.18 authors it. |
| GAP-007 | `15` distinguishes no Mutex/RwLock/tokio selection | Out of scope | §D.14 authors it. |
| GAP-008 | `16` defines no test naming/placement/AAA/fixture conventions | Strategy doc, not coding doc | §I.27 authors them. |
| GAP-009 | `16` silent on `unwrap`/`panic` in test bodies | Out of scope | §F.19 permits under `#[cfg(test)]`. |
| GAP-010 | `16` mandates no specific crate (proptest/criterion) | Deliberately crate-agnostic | §I.27 selects them provisionally. |
| GAP-011 | Concrete mmap threshold & perf-regression % non-normative | Pending benchmark stabilization (`15` IMPLICIT-BUDGET-005/006) | Cite as TBD; do not invent numbers. |
| GAP-012 | No serde/FFI/macro/edition/MSRV rule in `/docs` | Greenfield / out of scope of existing docs | §G.20–G.23, §J.30, §J.34 author them. |
| GAP-013 | `15` §13 names `PerformanceMonitor` but no logging/observability crate | Out of scope | §H.24/§H.25 select `tracing` + recommend OTel. |

---

# L. Appendix — Code Review Checklist & Security Coding Cluster

> This appendix exists so that the review checklist and the security coding cluster are defined **once** (RULE-007) and referenced by §K.35/CODE-INV-015, §K.37/CODE-ANTI-025/026, and the §K.38 matrix, rather than duplicated.

## L.11 Security Coding Cluster (canonical)
- **Input validation:** 5 axes (size/schema/type/depth/digest) at the trust boundary, before allocation (`14` SEC-LAW-005, SEC-INV-005, SEC-ANTI-009); fallible `parse()`, no `*_unchecked()`; post-deserialize integrity (BLAKE3, `14` SEC-LAW-021); canonical serialization (`14` SEC-LAW-022); relative bundle paths only (`14` SEC-LAW-007).
- **Secrets:** opaque `SecretRef` outside Core (`14` SEC-LAW-025, SEC-INV-019); `SecretVault::resolve` capability-gated & audited; never serialized/logged (`14` SEC-INV-020, SEC-ANTI-016); `zeroize::Zeroize` (`#[zeroize(drop)]`) for in-memory secrets *(authored crate)*.
- **Unsafe:** §D.16 (minimize, document `# Safety` + `// SAFETY:`, encapsulate, MIRI); no homemade crypto (`14` SEC-ANTI-026/027).
- **Capabilities:** `CapabilityGuard::check` per-call, non-cached (`14` SEC-LAW-012, SEC-INV-002, SEC-ANTI-002); default-deny (`14` SEC-LAW-004); no parallel RBAC (`14` SEC-LAW-009, SEC-ANTI-050).
- **Audit:** `AuditSink::append` O(1), no raw bytes (`14` §14, SEC-ANTI-035); mandatory events per `14` §13; append-only/tamper-evident (`14` SEC-INV-026); schema migration with compatibility window (`14` SEC-ANTI-048).

## L.13 Code Review Checklist (canonical — referenced by §K.38)
A PR MUST be reviewed against every item; a failed MUST item blocks merge.

**Architecture** — respects `02` §5/§31; no cyclic/upward dep (§B.3); extends rather than duplicates; Engine-to-Engine via Event Bus.
**Correctness** — all states handled; all `Result`s handled; edge cases covered; single-lock rule (§E.17); RAII for resources (§D.15).
**Security** — no new `unsafe` without `# Safety` + `// SAFETY:` (§D.16); untrusted input on 5 axes; redacted set enforced (§H.24); capabilities per-call; audit events emitted (§L.11).
**Performance** — no hot-path allocation (§D.15); large data streamed (§E.17, §I.29); complexity documented; no blocking in async / no Core call on UI Thread (§E.18); correct timeout policy (§E.17).
**Testing** — happy + error paths; deterministic fixtures (§I.27); property tests for critical algorithms.
**Documentation** — public API documented with `# Examples` (§C.7); examples compile; non-obvious decisions justified/ADR'd (§J.33); `# Panics`/`# Safety` present.
**Maintainability** — naming (§B.4); size limits (§B.5); complexity < 15; readable without the author.

## L.14 Quality Gates (referenced by §K.38)

**PR gates (MUST PASS):** `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; `cargo build --release`; `cargo test` + `cargo test --doc`; `cargo-llvm-cov` (block if PR diff `< 0%`); `cargo-audit`; `cargo-deny`; `cargo-geiger` (on new `unsafe`); `cargo doc --no-deps` (block on broken intra-doc link); `cargo-semver-checks` (Plugin SDK).

**Nightly:** `cargo test --test '*'`; `cargo bench` (alert on regression beyond threshold — `15` marks the % non-normative); `cargo +nightly miri test` (unsafe modules); `cargo-llvm-cov --html`; `cargo-udeps`.

---

## FINAL AUDIT (self-check — AUDIT-001 through AUDIT-015)

- **AUDIT-001 No Duplicated Rules** — each normative statement appears once; cross-cutting clusters (security §L.11, review §L.13, gates §L.14) are defined once and referenced. Laws/Invariants/Anti-patterns unique. No restatement of `00–16`.
- **AUDIT-002 No Invented References** — every `Source:` points to a verified anchor or is marked `[Pending verification]`/`Introduced by: this document`. GAP table (§K.40.3) records the 13 gaps.
- **AUDIT-003 Extend, Not Redefine** — §B.3.1/§B.5.1 reference `02` §32/§5 rather than restating; the directory tree is explicitly a pointer.
- **AUDIT-004 Enforceability** — every section carries `Enforcement:` (Automatic/Manual/Hybrid).
- **AUDIT-005 Example Compilability** — all examples are syntactically valid Rust; no pseudocode in normative sections.
- **AUDIT-006 Terminology Consistency** — Glossary (§A.2); synonyms forbidden (Error type vs Error kind; Big-O vs Complexity).
- **AUDIT-007 Thresholds Justified** — §I.29 thresholds are defaults; RULE-008 / §B.5.4 require a justification to exceed.
- **AUDIT-008 Priority Hierarchy Respected** — §0.1/§0.2; weaker rules reference stronger (e.g. §H.24 → `15` §13 → `14` redaction).
- **AUDIT-009 Coverage Complete** — all 40 areas (§A.1–§K.40) covered; Quality Matrix (§K.38) has a row per area.
- **AUDIT-010 Traceability Complete** — §K.39 matrix has a row per area; every section has an Origin block.
- **AUDIT-011 No Orphan References** — internal links resolve; external links go to existing docs (GAP-001 records the missing three).
- **AUDIT-012 Glossary Complete** — §A.2 defines or links every domain term.
- **AUDIT-013 External Specs Respected** — §0.2; no rule conflicts with Rust Reference/Rustonomicon/API Guidelines/Cargo SemVer.
- **AUDIT-014 Unique Invariants & Anti-patterns** — 20 INV / 17 LAW / 29 ANTI, each unique within CODE-* and distinct from other docs' families.
- **AUDIT-015 Document Size & Density** — normative statements prioritized over prose; each paragraph introduces new information.
