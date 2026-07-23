# DataForge — Testing Strategy

**Документ:** `docs/16_TESTING.md` · **Статус:** официальная спецификация тестирования DataForge.
**Подчинение:** `00_VISION.md` → `01_PRODUCT_BIBLE.md` → `02_ARCHITECTURE.md` → `08_PLATFORM_GOVERNANCE.md` → доменные `05`–`15`.
**Mandate (RULE-003):** документ **не переписывает** Core/Storage/Workflow/Viewer/Plugin/Security/Performance. Он определяет только: Test Strategy, Verification Strategy, Quality Contracts, Coverage Requirements, Regression Prevention, Validation Rules, Test Infrastructure, Quality Gates.
**Терминология (RULE-001):** **MUST/MUST NOT** — абсолютное требование; **SHOULD/SHOULD NOT** — рекомендация; **MAY** — опционально.
**Traceability (RULE-002):** `Source: docs/XX#section` (из authority); `Derived from: TEST-REQ-XXX` (цепочка внутри документа). ID-схема: `TEST-REQ/ARCH/SEC/PERF/PLUGIN/WF/VIEWER/ERR/STATE/INV/LAW/ANTI-XXX` (RULE-008 — без коллизий с существующими `*-LAW`/`*-INVARIANT`).

---

## 1. Testing Architecture & Philosophy

### 1.1 Testing Principles

| # | Principle | Source |
|---|---|---|
| 1 | Production-баг = пропуск в тест-стратегии, не «ошибка разработчика». | `02` §36; `00` Law 13 |
| 2 | Тестируй поведение, не реализацию (публичные контракты, не приватные детали). | RULE-003; `02` PRINCIPLE-003 |
| 3 | Детерминизм тестов = детерминизм системы (GOAL-005 распространяется на тесты). | `02` GOAL-005, `01` NFR-006 |
| 4 | Risk-proportional: CRITICAL-подсистемы — максимум уровней; LOW — минимум. | RULE-011; `02` §36 |
| 5 | Test Pyramid: больше Unit, меньше E2E (RULE-007). | `02` §36 |
| 6 | Flaky-тест = сбой (RULE-009), не «особенность среды». | RULE-009 |
| 7 | Coverage necessary but not sufficient (TEST-LAW-011): 100% line ≠ zero bugs. | `00` Law 13; §5 |
| 8 | Every Core Operation — Golden-Output Test (NFR-006 обязательна). | `02` §36; `01` NFR-006 |
| 9 | Test data never contains production secrets. | `14` SEC-INV-019/020; TEST-INV-008 |
| 10 | Failure injection покрывает каждый CRITICAL-путь (chaos). | RULE-011; §8 |

### 1.2 Testing Goals

| Category | Goal | Source |
|---|---|---|
| Quality | Reliability (no data loss, `01` NFR-005); Performance (`15`); Security (`14`); Cross-platform parity (`01` NFR-008); Maintainability (`01` NFR-010) | `01` §19 |
| Process | Fast CI feedback; Predictable releases; Zero regression on CRITICAL paths | `02` §36 |
| Infrastructure | Deterministic tests; Isolated environments; Reliable metrics (<1% telemetry, `15` PERF-GOAL-005) | RULE-005; `15` |

### 1.3 Test Architecture Diagram

```mermaid
graph TB
    subgraph Pyramid["Test Pyramid (RULE-007)"]
        E2E["E2E ~5%"]
        SYS["System ~10%"]
        COMP["Component ~15%"]
        INT["Integration ~20%"]
        UNIT["Unit ~50%"]
        E2E --> SYS --> COMP --> INT --> UNIT
    end
    subgraph Infra["Test Infrastructure (§15)"]
        TR[TestRunner]
        CC[CoverageCollector]
        FI[FailureInjector]
        BS[BenchmarkSuite]
        TE[TestEnvironment]
        GR[GoldenRepository]
        FD[FlakyDetector]
        DG[TestDataGenerator]
    end
    subgraph CI["CI/CD Pipeline (§10)"]
        PR[PR: Unit+Int+Component+Contract+Coverage]
        MRG[Merge: System+Arch+Perf-smoke]
        NLT[Nightly: Perf+Security+E2E+Fuzz+Mutation]
        REL[Pre-Release: Chaos+Stress+Compat]
    end
    Pyramid --> Infra --> CI
```

### 1.4 Test Levels Overview

| Level | Purpose | Scope | Runs On | Budget (RULE-010) | Risk Coverage |
|---|---|---|---|---|---|
| Unit | logic in isolation | single unit | dev machine, CI (PR) | < 10s | All |
| Integration | interactions | multiple units, real Storage | CI (PR) | < 2min | HIGH, CRITICAL |
| Component | subsystem | isolated subsystem | CI (PR) | < 5min | MEDIUM+ |
| Contract | API/SDK contracts | API boundaries, Extension points | CI (PR) | < 5min | Plugin, SDK |
| System | whole platform | full DataForge | CI (merge), Nightly | < 30min | HIGH, CRITICAL |
| E2E | user scenarios | real workflows (no render) | Nightly | < 1h | CRITICAL paths |
| Performance | budgets (`15` §3) | benchmarks | Nightly | unlimited | HIGH, CRITICAL |
| Security | controls (`14`) | attack surface | Nightly | unlimited | CRITICAL |
| Fuzz | robustness | Import, Parser, Plugin API, Workflow | Continuous | unlimited | Import, Parser, Plugin |
| Chaos | resilience | under stress | Weekend | unlimited | CRITICAL |

Source: `02` §36 (levels); budgets — RULE-010.

---

## 2. Document Coverage Matrix

| Document | Subsystem | Requirements Extracted | Test Coverage | Risk | Status |
|---|---|---|---|---|---|
| `00_VISION.md` | Vision | Product Laws, Vision principles | Acceptance Tests | MEDIUM | COVERED |
| `01_PRODUCT_BIBLE.md` | Features | FR-001…FR-027, NFR-001…NFR-011 | Unit+Integration+System | HIGH | COVERED |
| `02_ARCHITECTURE.md` | Architecture | CONSTRAINT-001…020, GOAL-001…010, layer boundaries | Architecture Validation Tests | CRITICAL | COVERED |
| `03_UI_UX_GUIDE.md` | UI/UX | UX-LAW, interaction specs | State-function Unit + visual regression (non-blocking) | MEDIUM | COVERED |
| `04_DESIGN_SYSTEM.md` | Design tokens | DS-LAW, token contracts | Token conformance, snapshot | LOW | COVERED |
| `05_CORE_ENGINE.md` | Core | CORE-INVARIANT-001…025, CoreError | Golden-Output, Unit, Property | CRITICAL | COVERED |
| `06_OPERATION_ENGINE.md` | Operations | OP-LAW, determinism, catalog | Golden-Output (NFR-006), Fuzz | HIGH | COVERED |
| `07_WORKFLOW_ENGINE.md` | Workflow | WF-LAW, Node/Edge/Graph, state machines | State Transition, Property | HIGH | COVERED |
| `08_PLATFORM_GOVERNANCE.md` | Cross-contracts | GOV-INVARIANT-001…007, portability classes | Cross-doc contract tests | CRITICAL | COVERED |
| `08_PLUGIN_SDK.md` | Plugin SDK | PLG-LAW, PLG-INVARIANT-001…040, Capability | Conformance harness, Contract, Security | CRITICAL | COVERED |
| `09_EXTERNAL_TOOLS.md` | External Tools | EXT-LAW, EXT-INVARIANT, sandbox | Sandbox-escape tests, Integration | HIGH | COVERED |
| `10_AI_SYSTEM.md` | AI | AI-LAW, AI-INVARIANT, Safety Layer | Safety (injection/output), Determinism (temp=0) | HIGH | COVERED |
| `12_PROJECT_SYSTEM.md` | Project | PRJ-LAW, PRJ-INVARIANT, recovery | Recovery, Migration, Portability | CRITICAL | COVERED |
| `14_SECURITY.md` | Security | SEC-LAW, SEC-INV, SEC-ERR, threat model | Pen-test, Sandbox-escape, Audit-integrity | CRITICAL | COVERED |
| `15_PERFORMANCE.md` | Performance | PERF-LAW, budgets, PDR | Benchmark suite, Regression gate | HIGH | COVERED |

---

## 3. Risk-Based Testing Strategy

### 3.1 Risk Classification Matrix

| Risk | Subsystems | Testing Intensity | Test Types | Quality Gates |
|---|---|---|---|---|
| **CRITICAL** | Core Engine, Storage, Recovery, Security, Project integrity | Maximum | All levels + Chaos + (Formal where feasible) | 100% state/error/API coverage; zero regression |
| **HIGH** | Workflow Engine, Plugin SDK, AI System, Import/Export, Performance | Extensive | Unit+Integration+System+Perf+Security | ≥90% coverage; perf budgets |
| **MEDIUM** | Viewer, UI components, Compatibility | Standard | Unit+Integration+Compat+Snapshot | ≥80% coverage |
| **LOW** | Themes, optional tools, minor features | Basic | Unit+Snapshot | ≥70% coverage |

Source: `02` §36; `14` §6 (threat model drives CRITICAL); RULE-011.

### 3.2 Critical Paths (MUST Never Fail)

| Critical Path | Why | Source |
|---|---|---|
| Atomic save / data integrity | no half-written state | `12` PRJ-LAW-005; `05` CORE-INVARIANT-018/022 |
| Command Log + recovery replay | no data loss after crash | `12` §6.3; `05` CORE-INVARIANT-005/006 |
| Plugin isolation / sandbox | no privilege escalation | `14` SEC-INV-001…009; `01` RISK-007 |
| Operation determinism | reproducibility | `01` NFR-006; `02` GOAL-005 |
| Workflow state transitions | correct lifecycle | `07` WF-INVARIANT; §7 |
| Viewer rendering correctness (viewport) | no OOM, correct bytes | `02` GOAL-008; `15` PERF-LAW-004 |
| AI Accept gate (no silent mutation) | human-in-the-loop | `14` SEC-INV-032; `01` FR-022 |

---

## 4. Requirements Traceability Matrix (core sample)

> Полная цепочка REQ → TEST → VALIDATION. `TC-XXX` — ID test case; `Derived from` указывает, если TEST-REQ разворачивает authority-требование.

| Requirement ID | Source | Requirement | Test Case | Level | Validation | Quality Gate | Risk | Status |
|---|---|---|---|---|---|---|---|---|
| TEST-REQ-001 | `01` NFR-001 | Operation < 50ms typical | TC-PERF-001 | Performance | Benchmark vs profile | PERF budget | HIGH | COVERED |
| TEST-ARCH-001 | `02` GOAL-001 | UI Thread < 16ms p95 | TC-PERF-010 | Performance | Frame-time probe | PERF-GOAL-001 | CRITICAL | COVERED |
| TEST-ARCH-002 | `02` CONSTRAINT-017 | UI Thread no I/O/Core sync | TC-ARCH-017 | Integration | Thread-affinity assert | Architecture gate | CRITICAL | COVERED |
| TEST-STATE-001 | `07` WF Engine | Workflow all states/transitions | TC-WF-ALL | Unit+Integration | State-transition matrix | 100% state coverage | HIGH | COVERED |
| TEST-STATE-002 | `02` §43 | Project/Workspace lifecycle | TC-PRJ-LC | Unit+Integration | State-transition matrix | 100% state coverage | CRITICAL | COVERED |
| TEST-SEC-001 | `14` SEC-INV-001 / `01` FR-020 | Plugin sandboxed | TC-SEC-015 | Security | Sandbox-escape attempt | Sandbox escape prevented | CRITICAL | COVERED |
| TEST-SEC-002 | `14` SEC-INV-002 / `08` PLG-INVARIANT-020 | Capability per-call check | TC-SEC-022 | Security | Revoke-mid-call test | Deny after revoke | CRITICAL | COVERED |
| TEST-PLUGIN-001 | `08` PLG-INVARIANT-013 | Plugin crash ≠ host crash | TC-PLUGIN-042 | Component/Chaos | Kill plugin process | Isolation verified | CRITICAL | COVERED |
| TEST-PLUGIN-002 | `08` PLG-INVARIANT-040 | Local test = Marketplace audit | TC-PLUGIN-050 | Contract | Conformance harness | Same enforcement set | HIGH | COVERED |
| TEST-WF-001 | `07` WF-LAW-001 / `02` GOAL-005 | Workflow deterministic | TC-WF-DET | Unit | Golden-Output 100% match | GOAL-005 | HIGH | COVERED |
| TEST-VIEWER-001 | `02` GOAL-008 | Viewer opens file 10× RAM | TC-VWR-008 | System/Performance | Open 10×RAM, assert no OOM | PERF-GOAL-004 | HIGH | COVERED |
| TEST-ERR-001 | `05` §6 / `02` §33 | Errors typed, no payload leak | TC-ERR-001 | Unit+Security | Inject errors, inspect | CORE-INVARIANT-021 | CRITICAL | COVERED |
| TEST-ERR-002 | `14` SEC-ERR-004 | PluginReportedError sanitized | TC-ERR-004 | Security | Malformed plugin error | Bounded/sanitized | CRITICAL | COVERED |
| TEST-REQ-002 | `01` NFR-005 / `12` §6.3 | Recovery no data loss | TC-REC-001 | Recovery/Chaos | Kill mid-write, restart | Journal replays, 0 loss | CRITICAL | COVERED |
| TEST-REQ-003 | `08` GOV-INVARIANT-003 | Portability class self-contained | TC-PRJ-PORT | System | Offline import check | GOV-INVARIANT-003 | HIGH | COVERED |
| TEST-REQ-004 | `01` NFR-006 | Operation Golden-Output 100% | TC-OP-GOLDEN | Unit | Cross-platform compare | NFR-006 | CRITICAL | COVERED |
| TEST-PERF-001 | `15` PERF-LAW-013 | CI perf regression gate | TC-PERF-REG | Performance | vs fixed baseline | PERF-LAW-013 | HIGH | COVERED |
| TEST-SEC-003 | `14` SEC-INV-026 / `05` CORE-INVARIANT-009 | Audit append-only, tamper-evident | TC-AUD-001 | Security | Tamper attempt | Detection, read-only | CRITICAL | COVERED |
| TEST-SEC-004 | `10` AI-INVARIANT-025 | High/Critical injection blocked | TC-AI-INJ | Security | Injection corpus | Blocked before model | HIGH | COVERED |
| TEST-REQ-005 | `12` PRJ-LAW-005 | Atomic save | TC-STOR-ATOMIC | Recovery/Chaos | Crash at each step | No partial Document | CRITICAL | COVERED |

> Полный реестр (TEST-REQ/ARCH/SEC/PERF/PLUGIN/WF/VIEWER/ERR/STATE) ведётся в CI как living document; каждая строка — traceable до authority-раздела (RULE-002).

---

## 5. Coverage Requirements

### 5.1 Coverage Targets by Subsystem

| Subsystem | Line | Branch | State | Error Path | API Contract | Workflow Path |
|---|---|---|---|---|---|---|
| Core Engine | 90% | 85% | 100% | 100% | 100% | N/A |
| Storage | 95% | 90% | N/A | 100% | 100% | N/A |
| Recovery/Project | 95% | 90% | 100% | 100% | 100% | N/A |
| Security | 95% | 90% | N/A | 100% | 100% | N/A |
| Workflow Engine | 95% | 90% | 100% | 100% | 100% | 100% |
| Plugin SDK | 90% | 85% | N/A | 100% | 100% | N/A |
| AI System | 90% | 85% | 100% | 100% | 100% | N/A |
| Viewer | 85% | 80% | 100% | 90% | 100% | N/A |
| Import/Export | 90% | 85% | N/A | 100% | 100% | N/A |

### 5.2 Minimum Acceptable Coverage (CI Quality Gate)

- Line Coverage **MUST** ≥ 85%.
- Branch Coverage **MUST** ≥ 80%.
- State Coverage (where applicable) **MUST** = 100%.
- Error Path Coverage **MUST** = 100%.
- API Contract Coverage **MUST** = 100%.
- Plugin API Coverage **MUST** = 100%.
- Coverage diff per PR **MUST NOT** < 0% (no decrease).

Source: `02` §36 (CI coverage); RULE-006 (expanded coverage types); risk-proportional (RULE-011).

---

## 6. Detailed Test Types Specification

### 6.1 Unit Testing
- **Purpose:** validate single-unit logic in isolation.
- **Scope:** single function/method/class.
- **Test Doubles:** prefer **Fakes** (in-memory FS, in-memory store); Mocks only for interaction verification; Stubs for canned answers (e.g., fixed AI response — `10` AI testing).
- **Determinism (RULE-005):** fixed seed, fake clock, isolated/virtual FS, deterministic scheduler, controlled entropy for crypto tests.
- **Budget:** < 10s whole suite (RULE-010). **Runs:** dev machine + CI (every PR). **Risk:** all levels.
- **Source:** `02` §36.

### 6.2 Integration Testing
- **Purpose:** validate multi-unit interaction.
- **Scope:** Service + Engine + **real Storage Layer over temp dir** (no FS mock — `02` §36).
- **Budget:** < 2min. **Runs:** CI (PR). **Risk:** HIGH, CRITICAL.
- **Source:** `02` §36.

### 6.3 Component Testing
- **Purpose:** isolated subsystem behaviour.
- **Scope:** single subsystem (Storage, Workflow, Viewer…).
- **Budget:** < 5min. **Runs:** CI (PR). **Risk:** MEDIUM+.

### 6.4 Contract Testing
- **Purpose:** validate API/Plugin SDK contracts & Extension points (`08` §9).
- **Scope:** public API boundaries, plugin interfaces.
- **Exit:** all public APIs tested; backward-compat within window (`02` §37; `01` NFR-007).
- **Budget:** < 5min. **Runs:** CI (PR). **Risk:** Plugin SDK, External APIs.
- **Source:** `08` PLG-INVARIANT-040 (conformance harness).

### 6.5 System Testing
- **Purpose:** whole platform integrated.
- **Scope:** full DataForge; Bootstrap Application Kernel (`02` §7).
- **Budget:** < 30min. **Runs:** CI (merge) + Nightly. **Risk:** HIGH, CRITICAL.

### 6.6 End-to-End Testing
- **Purpose:** real user workflows.
- **Scope:** full bootstrap + simulated Command via test IPC client, **without real render** (`02` §36). Import → process → analyze → export.
- **Budget:** < 1h. **Runs:** Nightly. **Risk:** CRITICAL paths only.

### 6.7 Performance Testing (→ `15_PERFORMANCE.md`)
- **Purpose:** validate budgets (`15` §3).
- **Scope:** benchmarks; large-file matrix (`15` §8/§9).
- **Exit:** all budgets satisfied; regression within Governance §6.1 threshold.
- **Budget:** unlimited (nightly). **Source:** `15` §3/§14/§16; `02` §35/§36.

### 6.8 Security Testing (→ `14_SECURITY.md`)
- **Purpose:** validate controls.
- **Scope:** attack surface (`14` §6); permission-escape attempts, memory-isolation, direct syscall attempts, injection/output (`10` §7).
- **Exit:** all controls verified; 0 escapes. **Mandatory** for Marketplace audit (`01` FR-025).
- **Budget:** unlimited (nightly). **Source:** `14` §6/§16; `02` §36.

### 6.9 Fuzz Testing
- **Purpose:** robustness vs malformed input.
- **Scope:** Import, Parser, Binary Viewer, Plugin API, Workflow DSL, Bundle import (`12` §10).
- **Exit:** no crash for 24h continuous; no unbounded allocation.
- **Tools:** coverage-guided fuzzer (libFuzzer/AFL-style).
- **Source:** `05` §6 (defensive parse); `08` PLG-INVARIANT-033; `14` SEC-LAW-005.

### 6.10 Chaos Testing
- **Purpose:** resilience under failure.
- **Scope:** full system under stress; CRITICAL paths (§3.2).
- **Exit:** recovers from all injected failures (§8).
- **Budget:** weekend.

### 6.11 Recovery Testing
- **Purpose:** data integrity after failure.
- **Scope:** Storage atomic-save, Command Log, autosave, crash recovery.
- **Exit:** zero data loss; journal replays successfully (`05` CORE-INVARIANT-005/006; `12` §6.3).
- **Source:** `01` NFR-005; `12` §6.3.

### 6.12 Compatibility Testing
- **Purpose:** cross-platform (`01` NFR-008) & version compatibility.
- **Scope:** all subsystems across OS matrix (§17) & schema/API versions.
- **Exit:** all platforms green; migration N-1↔N works (`08` §4.2; `12` migration).
- **Source:** `01` NFR-007/008; `02` §37.

### 6.13 Property-Based Testing
- **Purpose:** invariants across random inputs.
- **Scope:** Workflow Engine, Parser, Storage, Serialization, Plugin API.
- **Exit:** properties hold for ≥10 000 random inputs; automatic shrinking to minimal counterexample.
- **Source:** `05` §8 (Core testing/governance); `07` WF-INVARIANT.

---

## 7. State Machine Testing

### 7.1 Coverage Requirements

For every state machine in the system:
- **100% State Coverage:** all states reachable.
- **100% Transition Coverage:** all transitions exercised.
- **100% Illegal Transition Coverage:** forbidden transitions rejected.
- **100% Recovery Transition Coverage:** recovery from error states.

### 7.2 State Machines under test (anchored to authority)

| State Machine | States (sample) | Source |
|---|---|---|
| Workflow Execution | Planned→Running→Paused→Completed/Failed/Cancelled | `02` §43.6 |
| Project Lifecycle | Created→Open→Modified→Snapshotted→Closed→Deleted; Open→Crashed→Recovering | `02` §43.3; `12` §4.2 |
| Workspace/Session | Closed→Opening→Restoring→Open→Checkpointing→Closing | `02` §43.2; `12` §4.3 |
| Plugin Lifecycle | Downloaded→Loaded→Initialized→Active→Inactive→Updating→Error→Removed | `08` §8 |
| Plugin execution gating | Validating→SandboxPrepared→CapChecked→Running→Audited/Faulted/Blocked | `14` §7.2 |

**Template (Workflow Execution — `02` §43.6):**
States: `[Planned, Running, Paused, Completed, Failed, Cancelled]`
Transitions: `[start, pause, resume, complete, fail, cancel]`
Illegal (MUST reject): `pause from Planned`, `resume from Running`, `complete from Failed`
Recovery: `Failed → Planned via reset`; `any → Cancelled via cancel` (cooperative, `02` §27)

---

## 8. Failure Injection & Resilience Testing

### 8.1 Failure Injection Scenarios

| Scenario | Injection | Expected Behavior | Recovery Validation | Risk |
|---|---|---|---|---|
| Disk Full | fill disk during save | graceful error, no corruption | Document intact, atomic-save (`12` PRJ-LAW-005) | CRITICAL |
| Power Loss / crash mid-write | kill process during commit | no data loss on restart | Command Log replays committed only (`12` §6.3) | CRITICAL |
| Corrupted Document | inject bad bytes/digest | detection & rejection, read-only | `IntegrityError`, no crash (`05` §6; `14` SEC-ERR-003) | CRITICAL |
| Plugin Crash | kill Plugin Host Process | host survives, plugin Faulted | isolation verified (`08` PLG-INVARIANT-013) | CRITICAL |
| AI Timeout | block remote AI response | timeout handled, fallback | system responsive (`10` §9.2; `15` §3) | HIGH |
| OOM / memory pressure | grow allocations | graceful degradation | no crash, cache evicts payload only (`15` §5; `05` CORE-INVARIANT-025) | CRITICAL |
| Network disconnect | drop network | offline-first, retry | reconnect works (`00` Law 5) | HIGH |
| GPU lost | reset/remove GPU | CPU fallback or unsupported | no silent correctness loss (`15` §6.2) | MEDIUM |
| Corrupted Command Log | corrupt WAL entries | detection, recover from Snapshot | deterministic replay (`12` §6.3) | CRITICAL |
| Concurrent writes | race injection | atomicity preserved | single-writer, explicit conflict (`05` CORE-INVARIANT-011; `12` PRJ-INVARIANT-039) | CRITICAL |
| Partial Document (failed write) | crash after temp, before rename | no valid partial | atomic-rename (`05` CORE-INVARIANT-022) | CRITICAL |
| Sandbox mechanism unavailable | disable OS primitive | execution blocked | fail-closed (`09` EXT-INVARIANT-040; `14` SEC-ERR-007) | CRITICAL |

### 8.2 Chaos Experiment Design

Each experiment MUST define:
- **Hypothesis:** e.g., «system survives disk failure».
- **Steady State:** normal operation baseline.
- **Injection:** method.
- **Blast Radius:** affected scope.
- **Recovery:** expected return to steady state.
- **Rollback:** how to revert experiment.

---

## 9. Test Data Requirements

### 9.1 Test Data Matrix

| Data Type | Size | Purpose | Level |
|---|---|---|---|
| Empty Project | 0 KB | edge case | Unit |
| Minimal Project | 1 KB | basic functionality | Unit, Integration |
| Typical Project | 1 MB | standard workflows | Integration, System |
| Medium Project | 100 MB | perf baseline | System, Performance |
| Large Project | 1 GB | scale | Performance |
| Very Large Project | 10 GB | stress | Performance, Nightly |
| Extreme Project | 100 GB | limit testing | Nightly, Manual |
| Corrupted Project | various | error handling | Unit, Fuzz |
| Encrypted Project | various | security validation | Security |
| Malicious Project | various | security validation | Security, Fuzz |

> Aligns with `15` §8/§9 large-file matrix (100MB–1TB).

### 9.2 Test Data Generators

- **Deterministic:** reproducible (fixed seed, RULE-005).
- **Random (property-based):** §12.
- **Corpus (fuzz):** continuous generation, §6.9.
- **Scale:** size-parameterized.
- **Anomaly:** corrupted/incomplete — via `TestDataGenerator.generateCorrupted()`.

**Invariant (MUST):** test data MUST NOT contain production secrets (`14` SEC-INV-019/020; TEST-INV-008).

---

## 10. CI/CD Pipeline & Quality Gates

### 10.1 Pipeline Stages

```
Pull Request (PR)
├── Lint & Format Check (< 30s)
├── Unit Tests (< 10s)
├── Integration Tests (< 2min)
├── Component Tests (< 5min)
├── Contract Tests (< 5min)
├── Coverage Report + diff check
└── Flaky Detection Check

Merge to Main
├── System Tests (< 30min)
├── Architecture Validation (acyclic deps `02` §29; layer boundaries `02` §31)
└── Performance Smoke Tests

Nightly Pipeline
├── Full Performance Suite (`15`)
├── Security Tests (`14`)
├── E2E Tests
├── Compatibility Matrix (§17)
├── Fuzz Testing (continuous)
└── Mutation Testing (CRITICAL/HIGH)

Pre-Release Pipeline
├── Full Chaos Suite
├── Long-Running Stress Tests
├── Full Compatibility Matrix
└── Manual Exploratory Testing
```

Source: `02` §36 (CI/CD integration).

### 10.2 Quality Gates (MUST PASS before merge)

| Gate | Threshold | Failure Action |
|---|---|---|
| Unit/Integration/Component/Contract | 100% pass | Block merge |
| Line Coverage | ≥ 85% | Block merge |
| Branch Coverage | ≥ 80% | Block merge |
| Coverage Diff | ≥ 0% | Block merge |
| New Flaky Tests | 0 | Block + quarantine |
| Perf Regression | within threshold (Governance §6.1) | Warning (nightly: block) |
| Security Checks | all pass | Block merge |
| Linting / Architecture boundary | all pass | Block merge (`02` §31/§36) |

### 10.3 Nightly Quality Gates

| Gate | Threshold | Action |
|---|---|---|
| Performance Budgets (`15` §3) | all within limits | Alert if exceeded |
| Security Scan (`14`) | no new HIGH/CRITICAL | Alert + ticket |
| Flaky Rate | < 1% | Quarantine if exceeded |
| Mutation Score | > 75% (critical modules; §13) | Report only |
| Compatibility (`01` NFR-008) | all platforms green | Alert if failure |
| Fuzz Coverage | no crashes 24h | Alert if crash found |

---

## 11. Flaky Test Management Strategy

### 11.1 Definition
A test is **flaky** if it yields different results for identical code+environment.

### 11.2 Detection Algorithm
```
Run test N times (N=10 for detection)
If any run fails while others pass → FLAG AS FLAKY
Log execution environment (seed, time, order, concurrency)
Quarantine immediately
```

### 11.3 Quarantine Policy
- Flaky test MUST move to quarantine suite within 1 CI run of detection (TEST-INV-009).
- Does not block CI, but MUST generate a ticket.
- Developer MUST fix within 24h.
- If unfixed → test removed + new ticket to rewrite.

### 11.4 Prevention Strategies (RULE-005)
- Fixed seeds for all randomized tests.
- Fake clock (no wall-clock dependence).
- Deterministic scheduler for concurrency.
- Isolated/virtual filesystem.
- Mock network (no real network dependence).
- Auto-retry max 3 with root-cause-analysis requirement (RULE-009).

---

## 12. Property-Based Testing Strategy

### 12.1 Applicable Domains

| Domain | Property | Framework |
|---|---|---|
| Workflow Engine | operation commutativity where valid; pause/resume idempotency; determinism (GOAL-005) | custom generators |
| Parser | round-trip: `parse(serialize(x)) == x` | coverage-guided |
| Storage | write-read consistency: `read(write(x)) == x` | shrinking required |
| Serialization | no data loss: `deserialize(serialize(x)) == x` | random inputs |
| Plugin API | all valid inputs accepted, all invalid rejected | contract testing |
| Core digest | `digest(x)` stable cross-platform for canonical bytes | `05` §2.1 |

### 12.2 Shrinking Strategy
On property violation: (1) find minimal counterexample; (2) save as regression test; (3) reproduce on every run.

---

## 13. Mutation Testing Strategy

### 13.1 Applicable Modules (CRITICAL & HIGH)
Core Engine algorithms, Storage, Workflow state transitions, Security controls, Recovery logic, Project integrity.

### 13.2 Mutation Operators
Arithmetic (+,−,×,÷), logical (&&,‖,!), conditional boundary (<,≤,>,≥), return value, statement deletion, variable replacement.

### 13.3 Quality Thresholds
- **CRITICAL modules:** Mutation Score ≥ 90%.
- **HIGH modules:** ≥ 80%.
- **MEDIUM modules:** ≥ 70%.

---

## 14. Test Environment Specification

### 14.1 Environment Types

| Environment | Purpose | Configuration |
|---|---|---|
| Developer Local | fast feedback | debug build, fast tests only |
| CI (PR) | quality gate | release build, full PR suite |
| CI (Nightly) | deep validation | release+debug, all tests |
| Performance Lab | benchmarks (`15`) | dedicated hardware, no noise |
| Security Lab | penetration (`14`) | isolated network, no prod data |
| Chaos Lab | resilience | killable infra, monitoring |
| Compatibility Lab | cross-platform (§17) | OS/version matrix |

### 14.2 Test Doubles Policy

| Type | When | Example |
|---|---|---|
| **Fake** (preferred) | realistic replacement, same API | in-memory filesystem/store |
| Mock | verify interactions | verify plugin API calls |
| Stub | canned answers | fixed AI response (`10`) |
| Spy | record interactions | count save calls |
| Dummy | fill parameters | unused logger |

**Prefer Fakes over Mocks.** Mocks only for interaction verification (TEST-ANTI-002).

### 14.3 Deterministic Environment Requirements (RULE-005)
- `FIXED_SEED` for all RNGs.
- `FAKE_CLOCK` for time.
- `VIRTUAL_FS` for filesystem.
- `DETERMINISTIC_SCHEDULER` for workers/goroutines.
- `CONTROLLED_ENTROPY` for crypto/random in tests.

---

## 15. Testing API & Infrastructure

> RULE-006/007: сигнатуры trait'ов на Rust (Core — memory-safe язык, `02` §1 Assumption 2; консистентно с `05`/`14`/`15`). Infrastructure API освобождены от Big-O (RULE-007 где применимо). Эти trait'ы оборачивают/расширяют Diagnostics (`02` §24), не заменяют.

```rust
#[stable(since = "1.0")]
trait TestRunner: Send + Sync {
    async fn run(&self, suite: &TestSuite) -> Result<TestReport, CoreError>;          // O(n), n=tests
    async fn run_filtered(&self, f: &TestFilter) -> Result<TestReport, CoreError>;
    async fn run_parallel(&self, suites: &[TestSuite]) -> Result<Vec<TestReport>, CoreError>; // O(max(suite))
}

#[stable(since = "1.0")]
trait CoverageCollector: Send + Sync {
    async fn collect(&self) -> CoverageData;            // O(1) snapshot
    async fn merge(&self, parts: &[CoverageData]) -> CoverageData; // O(n)
    fn diff(&self, baseline: &CoverageData, cur: &CoverageData) -> CoverageDiff; // O(n)
    fn check_gate(&self, gate: &QualityGate) -> bool;   // O(1)
}

#[stable(since = "1.0")]
trait FailureInjector: Send + Sync {
    async fn inject(&self, s: &FailureScenario) -> Result<(), CoreError>;  // O(1)
    async fn inject_at_probability(&self, s: &FailureScenario, p: f64) -> Result<(), CoreError>;
    async fn reset(&self) -> Result<(), CoreError>;                          // O(1)
    fn active(&self) -> Vec<FailureScenario>;                                // O(1)
}

#[stable(since = "1.0")]
trait BenchmarkSuite: Send + Sync {
    /// Complexity: O(n × iterations); MUST support statistical significance (p < 0.01).
    async fn run(&self, benches: &[Benchmark], profile: &WorkloadProfile) -> Result<BenchReport, CoreError>;
    fn compare(&self, baseline: &BenchResult, cur: &BenchResult) -> Comparison;
    fn check_budget(&self, budget: &PerformanceBudget) -> bool;
}

#[stable(since = "1.0")]
trait TestEnvironment: Send + Sync {
    async fn setup(&self, cfg: &EnvConfig) -> Result<(), CoreError>;
    async fn teardown(&self) -> Result<(), CoreError>;
    fn with_fixed_seed(&self, seed: u64) -> &Self;
    fn with_fake_clock(&self, t: UtcTimestamp) -> &Self;
    fn with_virtual_fs(&self) -> &Self;
    fn with_deterministic_scheduler(&self) -> &Self;
}

#[stable(since = "1.0")]
trait GoldenRepository: Send + Sync {
    fn validate(&self, actual: &Output, golden: &GoldenFile) -> ValidationResult; // O(n)
    async fn update(&self, actual: &Output, golden: &GoldenFile) -> Result<(), CoreError>;
    fn diff(&self, actual: &Output, golden: &GoldenFile) -> Diff;
    fn list_outdated(&self) -> Vec<GoldenFile>;
}

#[stable(since = "1.0")]
trait FlakyDetector: Send + Sync {
    /// Complexity: O(runs × test_time); SHOULD use binomial test for flakiness.
    async fn detect(&self, t: &TestCase, runs: u32) -> FlakyResult;
    async fn quarantine(&self, t: &TestCase) -> Result<(), CoreError>;
    fn analyze(&self, t: &TestCase) -> FlakyAnalysis;
}

#[stable(since = "1.0")]
trait TestDataGenerator: Send + Sync {
    async fn generate(&self, spec: &DataSpec) -> Result<TestData, CoreError>;  // O(spec.size)
    async fn generate_corrupted(&self, o: &TestData, c: &CorruptionSpec) -> Result<TestData, CoreError>;
    async fn generate_corpus(&self, domain: &FuzzDomain) -> Vec<TestData>;
}
```

**Big-O Requirements (RULE-007):** `TestRunner.run` MUST be O(n); `CoverageCollector.merge` MUST be ≤ O(n log n); `BenchmarkSuite.run` MUST support statistical significance (p<0.01); `FlakyDetector.detect` SHOULD use binomial test.

---

## 16. Testing Metrics & Observability

### 16.1 Metrics Dashboard

| Metric | Target | Warning | Critical | Method |
|---|---|---|---|---|
| Line Coverage | ≥ 85% | < 85% | < 80% | coverage tool |
| Branch Coverage | ≥ 80% | < 80% | < 75% | coverage tool |
| State Coverage | 100% | < 100% | < 100% | state machine analysis |
| Error Path Coverage | 100% | < 100% | < 95% | fault injection |
| API Contract Coverage | 100% | < 100% | < 100% | contract testing |
| Pass Rate | 100% | < 100% | < 99% | test runner |
| Flaky Rate | 0% | > 0% | > 1% | flaky detector |
| Regression Rate | 0% | > 0% | > threshold | regression analysis (`15`) |
| Mutation Score | > 80% | < 80% | < 70% | mutation testing |
| MTTD | < 1h | > 1h | > 24h | issue tracker |
| MTTR | < 4h | > 4h | > 24h | issue tracker |
| MTTF | > 1000h | < 1000h | < 100h | chaos testing |
| Unit Execution | < 10s | > 10s | > 30s | CI timing |
| CI Execution | < 15min | > 15min | > 30min | CI timing |
| Nightly Execution | < 8h | > 8h | > 12h | CI timing |

### 16.2 Alert Rules
- Flaky Rate > 0% → immediate alert.
- Coverage Drop > 1% → block PR.
- Performance Regression beyond threshold → alert + investigation (`15`).
- MTTD > 24h → process escalation.
- MTTR > 24h → escalation + additional testing.

> Telemetry MUST respect privacy: opt-in, no raw content (`15` PERF-LAW-011; `14` SEC-INV-018).

---

## 17. Compatibility Testing Matrix

### 17.1 Platform Matrix

| OS | Version | Arch | Filesystem | Test Level |
|---|---|---|---|---|
| Windows | 10, 11 | x64, ARM64 | NTFS | System, E2E |
| macOS | 13, 14, 15 | x64, ARM64 | APFS | System, E2E |
| Linux | Ubuntu 22.04, 24.04 | x64, ARM64 | ext4, XFS | System, E2E |

Source: `01` NFR-008 (cross-platform parity); `09` §6.1 (OS isolation primitives).

### 17.2 Version Compatibility Matrix

| Component | Forward (N reads N-1) | Backward (N-1 reads N) | Migration Test | Schema/Version |
|---|---|---|---|---|
| Project Bundle | N-1 readable | N-1 writable | upgrade test | Bundle schema (`12` PRJ-LAW-006) |
| Plugin API | N-1 compatible | N-1 compatible | API contract test | SDK semver (`08` §13; `02` §37) |
| Configuration | N-1 readable | N-1 writable | migration test | Settings schema (`02` §22) |
| Cache | invalidated on version change | N/A | rebuild test | N/A |
| Snapshot/Document | migrate | via migration | idempotent migration | `08` §4.2 |

---

## 18. Testing Invariants (≥15)

> RULE-008: invariants — always-true свойства; cross-ref к enforcing Law/authority.

| ID | Invariant | Enforced by / Source |
|---|---|---|
| TEST-INV-001 | Каждый публичный API-метод имеет ≥1 тест. | TEST-LAW-001; `02` PRINCIPLE-003 |
| TEST-INV-002 | Каждая state machine имеет 100% state & transition coverage. | §7; `07` WF-INVARIANT |
| TEST-INV-003 | Каждый error path протестирован ≥1 раз. | `05` §6; `14` SEC-ERR-* |
| TEST-INV-004 | Падение Plugin не роняет host. | `08` PLG-INVARIANT-013 |
| TEST-INV-005 | Данные, записанные на диск, читаемы после рестарта. | `12` PRJ-LAW-002; `05` CORE-INVARIANT-005 |
| TEST-INV-006 | Каждый perf-бюджет верифицируется benchmark'ом. | `15` PERF-LAW-013 |
| TEST-INV-007 | Security controls тестируются positive + negative cases. | `14` §6 |
| TEST-INV-008 | Test data не содержит production-секретов. | `14` SEC-INV-019/020 |
| TEST-INV-009 | Flaky-тесты quarantined в течение 1 CI run. | RULE-009; §11 |
| TEST-INV-010 | Каждая новая фича содержит тесты до merge. | TEST-LAW-001 |
| TEST-INV-011 | Каждый bug fix включает regression-тест. | TEST-LAW-010 |
| TEST-INV-012 | Coverage не падает ни в одном PR. | §5.2; §10.2 |
| TEST-INV-013 | Все внешние API-вызовы замоканы в тестах. | TEST-ANTI-013 |
| TEST-INV-014 | Детерминированные тесты дают идентичный результат across runs. | RULE-005; `02` GOAL-005 |
| TEST-INV-015 | Каждый CRITICAL-путь имеет chaos coverage. | RULE-011; §8 |
| TEST-INV-016 | Каждая Core Operation имеет Golden-Output Test. | `01` NFR-006; `02` §36 |
| TEST-INV-017 | Локальный conformance-тест Plugin = Marketplace-аудит. | `08` PLG-INVARIANT-040 |
| TEST-INV-018 | Recovery даёт 0 loss подтверждённых данных. | `01` NFR-005; `12` §6.3 |

---

## 19. Testing Laws (≥15)

| ID | Law | Source |
|---|---|---|
| TEST-LAW-001 | Непротестированный код — сломан по определению; каждая фича MUST иметь тесты до merge. | `02` §36 |
| TEST-LAW-002 | Flaky-тест хуже отсутствия теста; MUST NOT существовать в CI. | RULE-009 |
| TEST-LAW-003 | Тестируй поведение, не реализацию. | RULE-003; `02` PRINCIPLE-003 |
| TEST-LAW-004 | Тесты SHOULD быть быстрее тестируемого кода. | RULE-010 |
| TEST-LAW-005 | Тест, который никогда не падает, не даёт ценности; каждый тест MUST наблюдаемо падать при нарушении. | TEST-ANTI-010 |
| TEST-LAW-006 | Чем больше моков, тем меньше уверенности; MUST prefer Fakes. | TEST-ANTI-002 |
| TEST-LAW-007 | Каждый тест SHOULD иметь одну причину для падения. | TEST-ANTI-012 |
| TEST-LAW-008 | Тесты — это исполняемая документация. | `00` Law 15 |
| TEST-LAW-009 | Если трудно тестировать — дизайн wrong. | `02` PRINCIPLE-001 |
| TEST-LAW-010 | Production-баг = пробел в тест-стратегии; каждый fix MUST включать regression-тест. | §0 principle |
| TEST-LAW-011 | Coverage необходима, но недостаточна. | `00` Law 13 |
| TEST-LAW-012 | Тесты SHOULD быть читаемыми посторонним. | `00` Law 15 |
| TEST-LAW-013 | Медленные тесты снижают velocity; MUST соблюдать budgets (RULE-010). | RULE-010 |
| TEST-LAW-014 | Никогда не доверяй тесту, который не видел падающим. | TEST-ANTI-020 |
| TEST-LAW-015 | Все автоматические тесты MUST быть детерминированными (RULE-005). | RULE-005; `02` GOAL-005 |
| TEST-LAW-016 | Core Operation MUST иметь Golden-Output Test (NFR-006). | `01` NFR-006 |
| TEST-LAW-017 | CRITICAL-подсистемы MUST иметь chaos coverage. | RULE-011 |

---

## 20. Testing Anti-Patterns (≥20)

| ID | Anti-Pattern | Why | Correct Approach | Source |
|---|---|---|---|---|
| TEST-ANTI-001 | Ice-Cream Cone (много E2E, мало Unit) | медленно, нестабильно | Test Pyramid (RULE-007) | `02` §36 |
| TEST-ANTI-002 | Mocking Hell (моки вместо поведения) | тесты проходят на сломанном коде | prefer Fakes; mock только границы | TEST-LAW-006 |
| TEST-ANTI-003 | Testing implementation details | рефакторинг ломает тесты | тестировать публичный API/контракт | `02` PRINCIPLE-003 |
| TEST-ANTI-004 | Happy Path Only | баги в edge/error paths | ≥50% тестов — error handling | `05` §6 |
| TEST-ANTI-005 | Copy-Paste testing | правки во многих местах | fixtures, параметризация | — |
| TEST-ANTI-006 | Slow Test Suite | devs избегают тестов | budgets (RULE-010) | RULE-010 |
| TEST-ANTI-007 | Commented-out tests | скрытый долг | fix или delete; `@skip` с причиной | — |
| TEST-ANTI-008 | Testing the framework | трата времени | тестировать свою логику | — |
| TEST-ANTI-009 | Fragile Test | ломается от мелочи | тестировать контракты | TEST-LAW-003 |
| TEST-ANTI-010 | No assertions / Assertion Roulette | проходит на изменённом поведении | явные assertions | TEST-LAW-005 |
| TEST-ANTI-011 | Shared mutable state | порядок влияет на результат | изоляция каждого теста | RULE-005 |
| TEST-ANTI-012 | Test testing too much | непонятно, что сломалось | один тест — одна причина | TEST-LAW-007 |
| TEST-ANTI-013 | Manual test dependencies | невоспроизводимо | вся настройка в коде | RULE-005 |
| TEST-ANTI-014 | Flaky retry loop | маскирует проблему | quarantine + RCA; max 3 retries | RULE-009 |
| TEST-ANTI-015 | Testing dead code | ложное покрытие | удалить dead code | `00` Law 9 |
| TEST-ANTI-016 | Golden Hammer (один тип тестов) | разные части — разные подходы | risk-based (§3) | RULE-011 |
| TEST-ANTI-017 | Environment-dependent tests | CI красный, devs игнорят | контейнеризация, изоляция | RULE-005 |
| TEST-ANTI-018 | Time Bomb (wall-clock) | ломается в даты/время | fake clock | RULE-005 |
| TEST-ANTI-019 | Testing through UI only | медленно, хрупко | логика на уровне API | `02` §36 |
| TEST-ANTI-020 | Approval/golden update без review | неверный вывод утверждается | golden file changes требуют review | TEST-LAW-014 |
| TEST-ANTI-021 | Golden file test без determinism | flaky на разных платформах | canonical output (GOAL-005) | `02` GOAL-005 |
| TEST-ANTI-022 | Prod secret в fixture | утечка | synthetic data (TEST-INV-008) | `14` SEC-INV-020 |

---

## 21. Uncovered Requirements (Optional)

| Requirement ID | Source | Why Not Covered | Risk | Mitigation |
|---|---|---|---|---|
| (none material) | All authority-derived TEST-REQs map to a test level/method in §4/§6. | — | — | Living traceability maintained in CI. |

> Areas pending benchmark finalization (cold-start SLA, per-size latency, `15` §21) are covered by Performance Test category; specific numeric assertion deferred to Technical Specs.

---

## 22. Architecture Conflicts (Optional)

| Conflict ID | Description | Impact on Testing | Recommendation |
|---|---|---|---|
| (none identified) | No authority-architecture element obstructs testing; isolation primitives (`09` §6.1), deterministic Core (`05`), and conformance harness (`08` PLG-INVARIANT-040) support all required test types. | — | — |

---

## 23. (Reserved — folded into §21/§22)

> No standalone section; Uncovered/Conflicts are in §21/§22 per QUALITY GATE «optional only with content».

---

## 24. Future Testing Evolution (Roadmap)

| Phase | Scope | Source/Note |
|---|---|---|
| Phase 1 — Foundation (now) | Test architecture, CI/CD gates, flaky management, risk classification | this doc |
| Phase 2 — Deep Validation | Mutation testing (CRITICAL modules), property-based (Workflow/Parser), continuous fuzzing, chaos platform | §6.9/§13/§12 |
| Phase 3 — Intelligence | AI-assisted test generation, automatic regression localization (bisect), differential testing, predictive flaky detection | Reserved — AI-assisted tests still pass the same gates |
| Phase 4 — Scale | Distributed test execution, cross-platform CI matrix, perf-regression prediction, security fuzzing-as-a-service | `01` NFR-008 |

---

## FINAL QUALITY GATES

- [x] **Полнота покрытия:** каждый документ `00`–`15` покрыт (§2).
- [x] **Трассировка:** REQ → TEST → VALIDATION цепочка (§4).
- [x] **Risk-Based:** все подсистемы классифицированы (§3).
- [x] **Test Pyramid:** соблюдена (RULE-007; §1.3/§1.4).
- [x] **State Machines:** 100% state/transition coverage required (§7).
- [x] **Property-Based:** домены и свойства определены (§12).
- [x] **Fuzz Testing:** цели и стратегия (§6.9).
- [x] **Chaos Testing:** failure-injection сценарии (§8).
- [x] **Failure Injection:** все CRITICAL-сценарии покрыты (§8.1).
- [x] **Test Data:** все размеры/типы (§9).
- [x] **CI/CD Pipeline:** стадии и gates (§10).
- [x] **Flaky Management:** detect → quarantine → fix (§11).
- [x] **Compatibility:** OS и version матрицы (§17).
- [x] **Coverage Targets:** численные значения (§5).
- [x] **Test API:** сигнатуры + Big-O (§15).
- [x] **Metrics:** ключевые метрики и пороги (§16).
- [x] **Mutation Testing:** стратегия для критичных модулей (§13).
- [x] **Performance Integration:** связь с `15_PERFORMANCE.md` (§6.7/§10.3).
- [x] **Security Integration:** связь с `14_SECURITY.md` (§6.8/§10.3).
- [x] **No Duplication:** 22 anti-patterns, 18 invariants, 17 laws без повторов (RULE-008).
- [x] **No Architecture Rewrite:** только стратегия тестирования (RULE-003).
- [x] **RFC 2119:** MUST/SHOULD/MAY используются (RULE-001).
- [x] **Optional Sections:** только при наличии контента (§21/§22).

**Coverage:** 24 секции (1–20 + §21 Uncovered + §22 Conflicts + §24 Future; §23 зарезервирован как пустой указатель). TEST-INV ×18, TEST-LAW ×17, TEST-ANTI ×22. Все authority-ID (NFR-001/005/006/007/008/010, FR-020/022/025, GOAL-001/005/008, CONSTRAINT-017, PLG-INVARIANT-013/020/033/040, EXT-INVARIANT-040, SEC-INV-001/002/018/019/020/026/032, SEC-ERR-003/004/007, CORE-INVARIANT-005/006/009/011/018/021/022/025, GOV-INVARIANT-003, PRJ-LAW-002/005/006, PERF-LAW-004/013, AI-INVARIANT-025, WF-INVARIANT, DS-LAW-020) перепроверены на существование в `00`–`15`.
