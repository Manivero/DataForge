# 19. DataForge Roadmap

> **Status:** Strategic plan. **Not a contract** (§A.8). Target dates are intentions, not commitments.
> **Scope:** 3–5 year strategic direction for the DataForge platform — themes, phases, OKRs, investment, kill criteria, scenarios, evolution strategy, health model.
> **Authority:** Sits at priority 9 in the GLOBAL PRIORITY HIERARCHY (this Stage-1 brief, §"GLOBAL PRIORITY HIERARCHY") — **below** Security, Vision, Architecture, Backward Compatibility, Performance, Testing, Coding Standards, Development Process. Where this roadmap conflicts with any of those, the higher source wins and the conflict is documented as a strategic-decision item (§P.60).
> **Keywords:** RFC 2119 — **MUST / MUST NOT / SHOULD / SHOULD NOT / MAY**. Vague phrasing forbidden.
> **Origin convention (RULE-002):** every section ends with `Origin / Source or Derived or Introduced / Applies to / Enforcement`.

---

## 0. How to Read This Document

### 0.1 What this document IS / IS NOT (summary; full scope in §S.65)
- **IS** — strategic direction; the *why* and *in what order*; investment allocation; kill criteria; scenarios; confidence levels; health model.
- **IS NOT** — architecture (`02`), product requirements (`01`), development process (`18`), code standards (`17`), test strategy (`16`), security model (`14`), performance budgets (`15`).

### 0.2 Canonical-source rule
This document **summarises** facts from `00–18` for strategic context and **links** to them. Per the brief's RULE: Canonical Reference First, a short summary is permitted; full restatement is not. Strategic items that follow from an existing plan carry `Source:`; those logically derived from Vision/Architecture/Bible carry `Derived from:`; net-new strategy carries `Introduced by:`.

### 0.3 Release-vocabulary alignment
This roadmap reuses the **canonical release sequence** defined in `01_PRODUCT_BIBLE.md §15`: **MVP → Beta → V1 (Production) → V2+**, plus Editions **Community / Professional** (Enterprise is a Non-Goal, `01` §15, `00` §15). The Roadmap Phases (§E.20) map onto this sequence; they do **not** redefine it.

### 0.4 Traceability chain (RULE-002 / AUDIT-008)
Every roadmap item traces: **Product Feature (`FEAT-<CAT>-NNN` / `FR-NNN` in `01`/`13`) → Strategic Theme (§B.10) → Strategic Goal (§B.14) → Capability (§E.22) → Subsystem (`02`/`13`) → Milestone (§E.21) → Release (`01` §15) → Phase (§E.20) → Investment Bucket (§D.16) → KPI (§O.53)**.

---

# A. Foundation

## A.1 Purpose & Scope

**Purpose.** Define DataForge's 3–5 year strategic direction so that any contributor, sponsor, or AI agent can answer *what we build, why in this order, how we measure success, when we stop, and what we do if things go wrong* — without tribal knowledge.

**Horizon.** 3–5 years with declining detail: Year 1 high-resolution (release-by-release); Years 2–3 medium (theme + milestone); Years 4–5 low (direction + known unknowns). Confidence decays accordingly (§O.53 / §F.23).

**Scope.** Strategic themes; OKRs; investment & resource allocation; phases & milestones; dependency criticality; priority/lifecycle; kill criteria; opportunity backlog; known unknowns; pending ADRs; subsystem roadmaps; scenarios; portfolio; platform evolution & sunset; health & metrics; decision/change management; documentation-coverage matrix; risk; traceability; reference material.

```
Origin: New Roadmap Item
Introduced by: this document
Applies to: All strategy
Enforcement: Policy (quarterly review, §O.56)
```

---

## A.2 Glossary

Strategic terms. Code/process/security/perf terms are defined in their canonical docs (`17` §A.2, `18` §A.2, `14`, `15`); linked, not redefined.

| Term | Definition | Source |
|------|------------|--------|
| **Strategic Theme** | A long-lived, cross-phase direction (e.g. "Security Maturity"). Each has an owner, North Star Metric, phase manifestation. | this doc §B.10 |
| **North Star Metric** | The single leading indicator of platform success. | this doc §O.53 |
| **Phase** | A multi-quarter strategic period with a goal, exit criteria, and confidence. Maps onto `01` §15 releases. | this doc §E.20 |
| **Milestone** | A versioned checkpoint inside a phase (MVP/Beta/V1/V2+). Status: Proposed→Planned→Committed→In Progress→Completed/Cancelled/Superseded. | this doc §E.21 |
| **Confidence Level** | High / Medium / Low — the reliability of a forecast; decays with horizon (§O.53). | this doc §F.23 |
| **Confidence Decay** | The policy that longer-horizon items carry lower confidence. | this doc §F.23 |
| **Kill Criteria** | Pre-declared conditions under which a direction/experiment is terminated. | this doc §I.30 |
| **Investment Bucket** | A category of resource allocation (Core/AI/Debt/Docs/Perf&Sec/Experiments). | this doc §D.16 |
| **Opportunity Backlog** | Items not committed: Future / Research / Watching / Deferred / Rejected. | this doc §I.31 |
| **Sunset Strategy** | The lifecycle for retiring a capability: Active→Deprecated→Legacy→Removed. | this doc §N.48; `01` §16; `18` §C.13 |
| **Platform Evolution Strategy** | Response at architectural limits: Incremental / Modular Split / Major Rewrite. | this doc §N.47 |
| **Roadmap Health Score** | Green/Yellow/Red quarterly assessment (§O.56). | this doc §O.56 |
| **Decision Escalation** | The chain a decision climbs when blocked (§P.59). | this doc §P.59 |
| **Readiness Gate** | A phase-exit precondition (Architecture/Security/Performance/Documentation/CI/Migration/Compatibility/Review). | this doc §F.24 |
| **Decision Gate** | Formal go/no-go criteria at a phase boundary. | this doc §E.20 |
| **Known Unknown** | A deliberately unspecified item (§J.32); not a commitment. | this doc §J.32 |
| **Decision Record Pending** | An ADR required before a future phase can start (§J.33). | this doc §J.33 |
| **Strategic Decision Log** | A dated register of strategic decisions (not ADRs). | this doc §P.60 |
| **Hard / Soft / Optional / Future dependency** | Criticality classes (§G.25). | this doc §G.25 |

```
Origin: New (strategic terms) + Existing (linked code/process terms)
Applies to: All strategy
Enforcement: Policy
```

---

## A.3 Roadmap Principles

These govern *strategy* decisions. (Code principles: `17` §A.1; process principles: `18` §A.3.)

1. **Vision First** — every theme/goal/phase traces to `00_VISION.md` (the constitution); anything un-traceable is out of scope until added to Vision via its Evolution Rules (`00` Прил. C).
2. **Architecture Before Features** — a feature MUST NOT be scheduled before its architectural foundation (`17` §B.3 module boundaries; `18` §B.5 architecture validation).
3. **Backward Compatibility** — public contracts (esp. Plugin SDK) evolve only through documented deprecation cycles (`02` §37; `17` §C.12; `18` §C.13).
4. **Security First** — Security is above every other strategic concern in the GLOBAL PRIORITY HIERARCHY; it holds veto (`14`; `18` §G.33).
5. **Stable Core Before Expansion** — Core Layer is stable (per `00` Прил. C 6-condition test) before any feature enters it.
6. **Incremental Delivery** — large changes land as a sequence of small, individually shippable releases (`18` §A.3 Incremental Evolution; `18` §B.7 refactor rules).
7. **Documentation-Driven Development** — a change ships with its docs in the same release (`08` §1.3 doc-co-update; `18` §G.31).
8. **Automation First** — every measurable exit criterion MUST be enforceable by a CI gate where feasible (`17` §L.14; `18` §D.19).

```
Origin: Existing + Derived
Source: docs/00_VISION.md (Прил. C Evolution Rules; Прил. D Decision Framework)
Source: docs/02_ARCHITECTURE.md#extension-architecture (§37)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3)
Source: docs/17_CODE_STANDARDS.md#b3-repository-standards (§B.3), #c12-semantic-versioning-for-code (§C.12), #l14-quality-gates (§L.14)
Source: docs/18_DEVELOPMENT_GUIDE.md#a3-development-philosophy (§A.3), #b5-feature-development-process (§B.5), #c13-deprecation-policy (§C.13), #g31-documentation-workflow (§G.31)
Derived from: 00 Прил. C/D; 08 §1.3
Applies to: All strategy
Enforcement: Policy + Review (Architecture/Readiness gates, §F.24)
```

---

## A.4 Platform Evolution Principles (PLATFORM-PRINCIPLE-001 – 008)

Verbatim from the Stage-1 brief. These are **strategic laws of the platform**; they govern evolution decisions and supersede any lower-priority consideration except Security/Vision/Architecture.

- **PLATFORM-PRINCIPLE-001:** Never rewrite the stable core. Extend or replace incrementally.
- **PLATFORM-PRINCIPLE-002:** Replace before remove. The new solution runs in parallel before the old is removed.
- **PLATFORM-PRINCIPLE-003:** Public APIs evolve exclusively through documented deprecation cycles (`17` §C.12.3; `18` §C.13).
- **PLATFORM-PRINCIPLE-004:** Every capability has a named owner responsible for its lifecycle (`18` §I.37/§I.38; GOV-INVARIANT-007).
- **PLATFORM-PRINCIPLE-005:** Every strategic direction has measurable success criteria, or is an experiment with kill criteria (§I.30; RULE-004).
- **PLATFORM-PRINCIPLE-006:** Infrastructure precedes ecosystem. SDK stability (`02` §37) before Marketplace scale (`08` §5.2).
- **PLATFORM-PRINCIPLE-007:** Community growth never precedes platform stability.
- **PLATFORM-PRINCIPLE-008:** Architecture decisions are reversible; data-model decisions are not. Prioritise data-model stability (`00` Law 1 data immutability; `08` §2.1 immutable identity).

```
Origin: Existing (brief mandates these verbatim)
Source: this brief §PLATFORM EVOLUTION PRINCIPLES
Derived from: 00 (data immutability, evolution rules); 02 §37; 08 §1.3/§2.1/§5.2; 17 §C.12; 18 §C.13/§I.37
Applies to: All platform evolution
Enforcement: Policy + Review (every RFC/ADR checks these, 18 §C.11/§C.12)
```

---

## A.5 Strategic Assumptions

Forecasts rest on these. Each assumption is dated and reviewed quarterly (§O.56); a falsified assumption triggers a roadmap change (§P.57).

| ID | Assumption | If wrong |
|----|------------|----------|
| ASM-001 | Target users are individual professionals (`00` §9; `01` §15 Editions note), not enterprises. | Enterprise Edition returns to scope; roadmap re-prioritises admin/auth. |
| ASM-002 | Rust + the layered architecture (`02` §5) scale to the feature surface in `13` without a rewrite. | Phase 5 Platform Evolution triggers §N.47 Option B/C. |
| ASM-003 | The Plugin SDK abstraction (`08_PLUGIN_SDK`) is stable enough at V1 for Marketplace scale (`08` §5.2). | Marketplace timeline slips; Plugin roadmap re-baselined. |
| ASM-004 | Local-first/offline is non-negotiable (`00` Law 5; `14` §5.3). | Cloud features remain opt-in forever (Non-Goal unless Vision changes). |
| ASM-005 | The team grows 3 → ~30 over the horizon (`18` final instruction). | Scenario Planning §L.45 (resource reduction) activates. |
| ASM-006 | External AI providers remain accessible via a uniform interface (`10_AI_SYSTEM`). | AI roadmap pivots to local-only; AIPROV re-baselined. |
| ASM-007 | Sec-ASM-011 (formal IR playbook) and SEC-ASM-009 (key rotation) land as ADRs before Phase 3 (`14` §17/§11). | Security Phase 3 (§I.36 "Audited") cannot complete. |

```
Origin: New + Derived
Derived from: 00 §9/§15, Law 5; 01 §15; 02 §5; 08 §5.2; 10; 14 §17/§11; 18 final instruction
Applies to: All strategy
Enforcement: Policy (quarterly assumption review, §O.56)
```

---

## A.6 Explicit Out of Scope (current horizon)

Items deliberately not scheduled. Re-entering scope requires a Vision change (`00` Прил. C; §P.58).

- Cloud-mandatory / server-tied SaaS (`00` §15 Non-Goals; `01` §14 Out of Scope).
- Enterprise Edition (admin/console/SSO) — `01` §15.
- Mobile-native applications — `00` §15 Non-Goals.
- Forensic legal certification; Ghidra/Binary-Ninja-class RE of whole binaries — `00` §15.
- A general-purpose application IDE — `00` §15.
- Cross-user real-time collaboration (reserved; `13` COL) — not before V2+ (§J.32 known unknown).

```
Origin: Existing + Derived
Source: docs/00_VISION.md#15-non-goals (§15)
Source: docs/01_PRODUCT_BIBLE.md#14-out-of-scope (§14), #15-definition-of-mvp (§15 Editions)
Source: docs/13_FEATURE_CATALOG.md (4.24 Collaboration — Reserved)
Applies to: All strategy
Enforcement: Policy (Roadmap Board rejects scope creep citing these)
```

---

## A.7 Explicit Non-Goals

What DataForge will **not** pursue, independent of attractiveness (`00` §15). (Non-Goals from Vision are canonical; the rest are derived.)

- Universal IDE for writing applications (`00` §15).
- A standalone hex-editor product (`00` §15).
- Forensic toolkit with legal certification (`00` §15).
- Reverse-engineering of whole binaries at Ghidra/Binary-Ninja depth (`00` §15; `13` §4.16 DISASM is a Plugin, explicitly annotated).
- Cloud SaaS with mandatory server binding (`00` §15; `01` §14).
- Visual workflow designer is **in scope** (it is `01` §15 MVP, `13` WFEDIT) — listed here only to disambiguate the brief's "(if not planned)" conditional.
- Legacy plugin compatibility beyond the support window (`02` §37 current+previous major; `18` §C.13).

```
Origin: Existing + Derived
Source: docs/00_VISION.md#15-non-goals (§15)
Source: docs/01_PRODUCT_BIBLE.md#15-definition-of-mvp (§15)
Source: docs/02_ARCHITECTURE.md#extension-architecture (§37 window)
Derived from: 00 §15; 01 §15; 02 §37
Applies to: All strategy
Enforcement: Policy
```

---

## A.8 Roadmap ≠ Contract

This document expresses **strategic intentions**, not commitments. Dates are **target dates**. A missed milestone is a planning update, not a breach. The only binding commitments are: (a) the contracts in higher-priority docs (`00`–`18`), (b) the public API/SemVer (`02` §37; `17` §C.12), and (c) support windows (`18` §C.13). Changes to this roadmap follow §P.57 and are recorded in §P.60.

```
Origin: New Roadmap Item
Introduced by: this document (RULE-013 / AUDIT-012)
Applies to: All strategy
Enforcement: Policy
```

---

# B. Strategic Direction

## B.9 Success Definition (5 dimensions)

What "success in 5 years" means. Each dimension has a leading indicator in §O.53. Success is measured by reproducibility, ecosystem health, and architectural integrity — not growth alone (`00` §25 Success Criteria).

1. **Technical Success** — Core guarantees (`00` Прил. A Laws; `14` invariants; `15` budgets) hold at 10× scale; no architectural dead-end; Maturity KPIs (§O.55) ≥ target.
2. **Community Success** — a self-sustaining plugin ecosystem; third-party plugins shipped without per-step manual audit (`01` §15 V1 criterion); contributor ladder (`18` §I.37) populated beyond the founding team.
3. **Business / Platform Success** — Professional Edition sustains development without degrading Community guarantees (`01` §15 Editions); usage spans the four target personas (`00` §9; `01` §4).
4. **Developer Success** — new contributor reaches first merged PR in days, not weeks (`18` §A.1); documentation coverage (§Q.61) ≥ target; plugin author ships without platform-team hand-holding.
5. **Ecosystem Success** — Marketplace (`08` §5.2) hosts plugins across the `13` categories; AI providers (`10`) integrate via the uniform interface; external tools (`09`) compose into workflows.

```
Origin: Existing + Derived
Source: docs/00_VISION.md#25-success-criteria (§25)
Source: docs/01_PRODUCT_BIBLE.md#15-definition-of-mvp (§15 V1 criterion)
Source: docs/18_DEVELOPMENT_GUIDE.md#a1-purpose-scope (§A.1)
Derived from: 00 §25; 01 §15; 18 §A.1
Applies to: All strategy
Enforcement: Policy (quarterly North Star review, §O.53)
```

---

## B.10 Strategic Themes (≥5)

Cross-phase directions. Each: description, owner, Vision link, phase manifestation, North Star Metric.

| Theme | Description | Owner | Vision link | First manifests | North Star |
|-------|-------------|-------|-------------|-----------------|------------|
| **T1 Platform Stability** | The layered architecture (`02` §5) holds; Core never rewrites (PP-001); budgets (`15`) met. | Tech Lead | `00` Прил. A, §25 | Phase 1 (MVP) | Regression Rate (§O.54) |
| **T2 Security Maturity** | Baseline → Hardened → Audited → Certified (§I.36). Capability model (`14` §8.2) enforced per-call. | Security Architect | `00` §23; `14` | Phase 1 (MVP) | Sev1/Sev2 count (§O.54) |
| **T3 Extensibility & Plugin Ecosystem** | Plugin SDK (`08_PLUGIN_SDK`) stable; Marketplace (`08` §5.2) scales; new categories via plugin not core (`00` Прил. C). | Plugin Architect | `00` §20/§24; `01` §15 V1 | Phase 2 (Beta) | Plugin Adoption Rate (§O.53) |
| **T4 AI-first Experience** | AI as suggestion only (`10`); never auto-mutates; origin-marked; accept-gated. | AI Architect | `00` §19; `10` | Phase 2 (Beta) | AI Suggestion Accept Rate (§O.53) |
| **T5 Developer Experience** | Docs-driven; fast CI; clear process (`18`); tooling for plugin authors. | DX Maintainer | `00` §15 (avoid tool duelist); `18` | Phase 1 | Time-to-First-PR (§O.54) |
| **T6 Performance Excellence** | Budgets (`15` §3) held at 10× data; streaming/mmap defaults; telemetry < 1%. | Performance Architect | `00` §22; `15` | Phase 1 | p95 frame / Operation latency (§O.54) |
| **T7 Documentation-Driven** | Docs are source of truth; coverage high; drift detected (`17` §I.26; `18` §G.31/§G.32). | Doc Owner | `00` §15 (Law 15); `08` §1.3 | Phase 1 | Documentation Coverage (§Q.61) |
| **T8 Cloud Readiness (opt-in, conditional)** | Optional cloud features only if Vision Law 5 preserved; research, not committed. | Tech Lead | `00` §15 Non-Goal; `01` §14 | Phase 5 (research) | (kill criteria §I.30) |

```
Origin: New + Derived
Source: docs/00_VISION.md (§19/§20/§22/§23/§24, Прил. A, §25)
Source: docs/08_PLATFORM_GOVERNANCE.md#52-supply-chain-and-updates (§5.2 Marketplace)
Derived from: 00 vision sections; 02 §5; 08 §5.2; 14; 15 §3; 18 §A.1
Applies to: All phases
Enforcement: Policy (theme owners report quarterly)
```

---

## B.11 Strategic Themes Matrix (full trace — AUDIT-018)

Each theme expanded to Goals → Capabilities → Subsystems → Milestones → KPIs → Investment → Owner. Subsystem codes from `13` §4; features `FEAT-<CAT>-NNN`; releases from `01` §15.

### T1 Platform Stability
- **Goals:** G1.1 Layer integrity upheld (0 cyclic deps CI-green); G1.2 Core budget compliance; G1.3 Reproducibility (`08` §2 ExecutionCapsule).
- **Capabilities:** determinism (FR-001); immutable versioning (FR-002); operation history (FR-003).
- **Subsystems:** Core (`05`), Engines (`02` §5).
- **Milestones:** MVP (`01` §15), V1, V2+.
- **KPIs:** Regression Rate; CI Success Rate; budget compliance %.
- **Investment:** Core Platform bucket (§D.16).
- **Owner:** Tech Lead.

### T2 Security Maturity
- **Goals:** G2.1 Capability model enforced; G2.2 Supply-chain gate (SBOM + signed + reproducible); G2.3 IR playbook (resolves SEC-ASM-011).
- **Capabilities:** capability checks (SEC-LAW-012); per-artifact trust (GOV-INVARIANT-006); audit (`14` §13).
- **Subsystems:** Security (`14`), Plugin Engine (`08_PLUGIN_SDK`).
- **Milestones:** MVP (Baseline), V1 (Hardened), V2 (Audited), V3 (Certified — research).
- **KPIs:** Sev1/Sev2 count; audit coverage; advisory SLA met.
- **Investment:** Performance & Security bucket.
- **Owner:** Security Architect.

### T3 Extensibility & Plugin Ecosystem
- **Goals:** G3.1 SDK stable at V1; G3.2 Marketplace scales; G3.3 new categories via plugin not core.
- **Capabilities:** Plugin SDK contracts (`08`); Marketplace audit (`08` §5.2); extension points (`13` PLG/MKT/DEV).
- **Subsystems:** Plugin Engine, Plugin SDK, Marketplace.
- **Milestones:** MVP (local install), Beta (Marketplace browse/install), V1 (publish + audit).
- **KPIs:** Plugin Adoption Rate; plugins-in-marketplace; audit throughput.
- **Investment:** Core Platform + Experiments.
- **Owner:** Plugin Architect.

### T4 AI-first Experience
- **Goals:** G4.1 AI as suggestion only; G4.2 origin-marked; G4.3 accept-gated; G4.4 privacy/egress.
- **Capabilities:** AIProvider/AITool (`10`); PromptInjectionDetector; OutputValidator; DataRedactor.
- **Subsystems:** AI Engine (`10`).
- **Milestones:** Beta (suggestions, opt-in), V1 (apply across Operation surface).
- **KPIs:** AI Suggestion Accept Rate; injection-block count.
- **Investment:** AI System bucket.
- **Owner:** AI Architect.

### T5 Developer Experience
- **Goals:** G5.1 fast CI; G5.2 clear process; G5.3 plugin-author tooling (`df plugin test`, PLG-INVARIANT-040).
- **Milestones:** continuous (every phase).
- **KPIs:** Time-to-First-PR; CI build p95; contributor growth.
- **Investment:** Documentation & DX bucket.
- **Owner:** DX Maintainer.

### T6 Performance Excellence
- **Goals:** G6.1 budgets held; G6.2 streaming/mmap defaults; G6.3 telemetry < 1%.
- **Capabilities:** DataSlice Arc-sharing (`15` §5); streaming (`15` §8/§9); telemetry (`15` §13).
- **Milestones:** MVP (budgets met), V2+ (SIMD/parallelism candidates).
- **KPIs:** p95 frame/Operation latency; large-file tiers; telemetry overhead.
- **Investment:** Performance & Security bucket.
- **Owner:** Performance Architect.

### T7 Documentation-Driven
- **Goals:** G7.1 single source of truth (GOV-INVARIANT-001); G7.2 coverage high; G7.3 drift detected.
- **Milestones:** continuous.
- **KPIs:** Documentation Coverage (§Q.61); broken-link count.
- **Investment:** Documentation & DX bucket.
- **Owner:** Doc Owner.

### T8 Cloud Readiness (conditional)
- **Goals:** G8.1 determine if opt-in cloud is feasible under Law 5 (research only).
- **Capabilities:** none committed.
- **Milestones:** Phase 5 research; kill criteria §I.30.
- **KPIs:** n/a (experiment).
- **Investment:** Experiments & Research bucket.
- **Owner:** Tech Lead.

```
Origin: New + Derived
Source: docs/01_PRODUCT_BIBLE.md#15-definition-of-mvp (§15 milestones), #17-functional-requirements (FR-001/002/003)
Source: docs/13_FEATURE_CATALOG.md (subsystem codes; FEAT-*)
Source: docs/08_PLATFORM_GOVERNANCE.md (§2 ExecutionCapsule; §5.2 Marketplace; GOV-INVARIANT-001/006)
Source: docs/14_SECURITY.md (SEC-LAW-012; §17; SEC-ASM-011)
Source: docs/15_PERFORMANCE.md (§3 budgets; §5; §8/§9; §13)
Source: docs/10_AI_SYSTEM.md (AIProvider/AITool)
Derived from: 01 §15/§17; 13; 08; 14; 15; 10
Applies to: All phases
Enforcement: Policy + Review (theme-owner quarterly report)
```

---

## B.12 Strategic Prioritization Rationale (why this order — RULE-017)

The order follows the FEATURE DEVELOPMENT ORDER (brief) and `18` §A.3 "Architecture Before Features":

- **Architecture precedes Features** because a feature built on an unstable boundary becomes a liability that is expensive to retire (`17` §B.3; PP-001).
- **Core precedes Engines/Services** because every Engine depends on Core Layer types (`02` §5 dependency direction; `05` §3 DataSlice).
- **Plugin SDK waits until API stabilises** because the SDK is a public, versioned contract (`02` §37); freezing it early forces breaking changes; PP-006 infrastructure-precedes-ecosystem.
- **Viewer depends on Workflow** because Viewers render DataSlices produced by Workflow Operations (`11_VIEWER_SYSTEM`; `07_WORKFLOW_ENGINE`); a Viewer without a data source has nothing to show.
- **Marketplace waits on Plugin SDK + Security** because supply-chain trust is per-artifact (GOV-INVARIANT-006; `14` §16) and SDK stability (PP-006); scaling Marketplace before either is reckless.
- **AI follows Workflow + Security** because AI produces Suggestions that become Commands only after accept (`10`; `08` §5.3), and redaction must precede any remote call (`14` §15).
- **Cloud is last (and optional)** because local-first is Law 5 (`00`); cloud features are opt-in research, gated by kill criteria (§I.30).
- **Community growth never precedes platform stability** (PP-007) — a growing user base on an unstable platform multiplies the cost of later corrections.

```
Origin: Derived
Derived from: 02 §5 dependency direction; 05 §3; 07; 08 §5.2/§5.3; 10; 11; 14 §15/§16; 17 §B.3; 18 §A.3; 00 Law 5/Прил. C; PP-001/006/007
Applies to: Phase ordering (§E.20)
Enforcement: Policy + Review (Architecture Review Board, 18 §I.37)
```

---

## B.13 Product Vision Alignment (trace chain — RULE-002)

End-to-end example chain showing traceability from a product feature to a KPI:

```
Product Feature: FEAT-PROJ-001 Create Project (13 §4.1)
  ← FR-006 (01 §17); JTBD-001 (01 §5)
Strategic Theme: T1 Platform Stability, T5 Developer Experience
Strategic Goal: G1.1 Layer integrity; G5.1 fast CI
Capability: Project System open/create/save (12_PROJECT_SYSTEM)
Subsystem: Project System (app/project-system/, 02 §32)
Milestone: MVP (01 §15)
Release: MVP → V1
Phase: Phase 1 Foundation (§E.20)
Investment Bucket: Core Platform (§D.16)
KPI: Time-to-First-PR; Projects Created (North Star, §O.53)
```

```
Origin: Derived
Source: docs/13_FEATURE_CATALOG.md (FEAT-PROJ-001; FR-006)
Source: docs/01_PRODUCT_BIBLE.md#5-jobs-to-be-done (§5 JTBD-001), #15-definition-of-mvp (§15)
Source: docs/12_PROJECT_SYSTEM.md
Source: docs/02_ARCHITECTURE.md#package-structure (§32)
Derived from: 01 §5/§15/§17; 13; 12; 02 §32
Applies to: All items (this is the canonical trace shape)
Enforcement: Policy (every roadmap item carries this chain)
```

---

## B.14 Strategic Goals (by subsystem — long-term)

| Subsystem | Long-term goal | Horizon | Confidence |
|-----------|----------------|---------|------------|
| Core Engine (`05`) | Deterministic, immutable, budget-compliant at 10× scale | Year 1–2 | High |
| Storage (`05` §13) | Indexing strategy ADR-landed; portable bundles (`08` §3) | Year 1–2 | High |
| Workflow Engine (`07`) | Sub-workflow, breakpoints, replay (FR-001 determinism) | Year 1 | High |
| Viewer System (`11`) | All `13` viewer categories; viewport paging `< 16ms` (`15` §3) | Year 1–3 | Medium |
| AI System (`10`) | Suggestion-only, multi-provider, privacy-gated | Year 1–3 | Medium |
| Plugin Ecosystem (`08`) | Stable SDK + scaling Marketplace; self-serve publish | Year 1–3 | Medium |
| Security (`14`) | Baseline→Hardened→Audited→Certified | Year 1–4 | Medium→Low |
| Performance (`15`) | Budgets held; SIMD/parallel candidates evaluated | Year 2–4 | Low |
| Quality (`16`) | Full CI, coverage, regression, formal verification research | Year 2–4 | Low |
| Documentation | Drift-free, coverage ≥ target | Year 1+ | High |

```
Origin: Derived
Source: docs/01_PRODUCT_BIBLE.md#15-definition-of-mvp (§15), #24-future-expansion (§24)
Source: docs/15_PERFORMANCE.md#3 (§3 viewer render budget)
Derived from: 01 §15/§24; 15 §3
Applies to: Subsystem roadmaps §I.34–44
Enforcement: Policy (quarterly goal review)
```

---

# C. OKR Layer

## C.15 Strategic Objectives & Key Results

OKRs are set per cycle (quarterly). The table below is the **current cycle** template; each Objective has 3–5 Key Results, an owner, cadence, status, confidence (RULE-008).

### Objective O-2026H2-1 — Ship MVP with all P0 FRs green
- **KR1** 100% of P0 FRs (`01` §17) pass acceptance (target MVP criteria, `01` §15). *Owner: Tech Lead.*
- **KR2** Layer-boundary CI green at 100% of merges (`17` §L.14; RISK-012). *Owner: Release Manager.*
- **KR3** Sev1 = 0, Sev2 ≤ 2 in the release cohort (`14` §17). *Owner: Security Architect.*
- **KR4** MVP user journey (open Workspace → build 20-op Workflow → Hex+Structured view → save/reopen → install local plugin) completes without manual workaround (`01` §15). *Owner: DX Maintainer.*
- **Cadence:** quarterly. **Status:** In Progress. **Confidence:** High.

### Objective O-2026H2-2 — Establish Quality & Documentation baseline
- **KR1** Coverage ≥ 85% line / 80% branch; error/API paths 100% (`16` §5.2). *Owner: QA.*
- **KR2** Documentation Coverage matrix (§Q.61) ≥ 70% Complete for MVP surface. *Owner: Doc Owner.*
- **KR3** CI build p95 < 10 min (`17` §L.14). *Owner: DX Maintainer.*
- **Cadence:** quarterly. **Status:** In Progress. **Confidence:** High.

### Objective O-2027-1 (next cycle, sketch) — Beta readiness
- **KR1** Network/Diff viewers + Sub-workflow + breakpoints landed (`01` §15 Beta). **Confidence:** Medium.
- **KR2** Marketplace browse/install with automated audit (`08` §5.2). **Confidence:** Medium.
- **KR3** AI Assistant v1 (suggestions, opt-in, accept-gated) (`10`). **Confidence:** Medium.

```
Origin: New + Derived
Source: docs/01_PRODUCT_BIBLE.md#15-definition-of-mvp (§15 acceptance), #17-functional-requirements (P0 FRs)
Source: docs/16_TESTING.md#5 (§5.2 coverage)
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (§L.14)
Source: docs/14_SECURITY.md#17-incident-response (§17 Sev)
Source: docs/08_PLATFORM_GOVERNANCE.md#52-supply-chain-and-updates (§5.2 Marketplace)
Derived from: 01 §15/§17; 16 §5.2; 17 §L.14; 14 §17; 08 §5.2
Applies to: Current + next cycle
Enforcement: Policy (quarterly OKR review) + Automatic (KR1/KR3 are CI gates)
```

---

# D. Investment & Resource Allocation

## D.16 Investment Buckets

Default allocation with rationale. Reviewed each cycle; a reallocation is a Strategic Decision Log entry (§P.60).

| Bucket | % | Rationale |
|--------|---|-----------|
| **Core Platform** (Core/Engines/Services) | 40% | PP-001 stable core; everything depends on it (`02` §5). |
| **AI System** | 20% | T4 AI-first; high leverage but contained to suggestion-only (`10`). |
| **Technical Debt & Quality** | 15% | Keeps budgets/coverage honest; prevents the `00` §25 "growth masks debt" failure. |
| **Documentation & DX** | 10% | T7 docs-driven; `08` §1.3 doc-co-update; `18` §A.1 time-to-productivity. |
| **Performance & Security** | 10% | T2/T6; security veto + perf budgets are non-negotiable (`14`, `15`). |
| **Experiments & Research** | 5% | T8 cloud research; platform-evolution studies; kill criteria apply (§I.30). |

```
Origin: New Roadmap Item (allocation) + Derived (rationale)
Source: docs/00_VISION.md#25-success-criteria (§25 debt-vs-growth)
Source: docs/02_ARCHITECTURE.md#layered-architecture (§5)
Source: docs/10_AI_SYSTEM.md
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 doc-co-update)
Derived from: 00 §25; 02 §5; 10; 08 §1.3
Applies to: Resource allocation each cycle
Enforcement: Policy (Tech Lead + Governance Board approve per cycle)
```

---

## D.17 Architecture Investment Matrix

Per-subsystem maintenance vs innovation. (Maturity informs this; see §O.55.)

| Subsystem | Maint % | Innov % | Risk-Reduction % | Community % | Infra % | DX % | Quality % |
|-----------|:------:|:------:|:------:|:------:|:------:|:------:|:------:|
| Core Engine (`05`) | 70 | 15 | 5 | 0 | 5 | 0 | 5 |
| Storage (`05` §13) | 60 | 25 | 5 | 0 | 5 | 0 | 5 |
| Workflow Engine (`07`) | 50 | 30 | 5 | 0 | 5 | 5 | 5 |
| Viewer System (`11`) | 50 | 30 | 5 | 5 | 0 | 5 | 5 |
| AI System (`10`) | 20 | 60 | 10 | 0 | 0 | 5 | 5 |
| Plugin SDK/Ecosystem (`08`) | 40 | 35 | 10 | 10 | 0 | 0 | 5 |
| Security (`14`) | 50 | 10 | 30 | 0 | 5 | 0 | 5 |
| Performance (`15`) | 30 | 40 | 15 | 0 | 10 | 0 | 5 |
| Documentation | 60 | 20 | 5 | 10 | 0 | 0 | 5 |

(Each row sums to ~100. Innovation-heavy rows (AI, Performance) reflect ASM-006/PP-005; maintenance-heavy Core reflects PP-001.)

```
Origin: New Roadmap Item
Derived from: PP-001/005/006; subsystem maturity (§O.55)
Applies to: Subsystem planning
Enforcement: Policy (per-cycle allocation review)
```

---

## D.18 Resource Planning

- **Engineering capacity** — assumed 3 → ~30 FTE over the horizon (ASM-005); Phase 1 needs ~5–8 FTE across Core/Workflow/Viewer/Plugin/Security; Phase 2 adds Marketplace + AI.
- **Estimated effort** — sized at the Milestone level (§E.21) in T-shirt (S/M/L/XL); confidence decays with horizon.
- **Critical resources** — Rust systems engineers (Core/Engines), security engineer (Phase 2+), plugin-sdk/API designer (Phase 2), DX/docs engineer (continuous).
- **Blocking teams** — Core blocks Engines; Plugin Engine blocks Marketplace; Security blocks SDK freeze.
- **Skill requirements** — async Rust, capability-security mindset, FFI/MIRI for unsafe modules, serde/format design, IPC design.
- **External dependencies** — AI providers (ASM-006), signing infrastructure (Ed25519, `14` §11; SEC-ASM-009 pending), OS keystores.

```
Origin: New + Derived
Derived from: 18 final instruction (3→30); ASM-005/006; SEC-ASM-009
Applies to: All phases
Enforcement: Policy
```

---

## D.19 Constraint Management

- **Budget** — Professional Edition sustains Core+Community; no external funding assumed (ASM). Constraint: development velocity capped by sustainment revenue.
- **Time** — release cadence from `18` RULE-005 (patch < 1 week, minor < 1 month, major < 3 months); Phase dates are targets (§A.8).
- **Team** — `18` §I.37 role ladder; scaling plan in §L.45 (team-growth scenario).
- **Technology** — Rust edition/MSRV (`17` §J.30/§J.34); supply-chain constraints (`14` §16; `08` §5.2); local-first constraint (`00` Law 5).

```
Origin: New + Derived
Derived from: 18 §I.37, RULE-005; 17 §J.30/§J.34; 14 §16; 08 §5.2; 00 Law 5
Applies to: All strategy
Enforcement: Policy
```

---

# E. Roadmap Structure

## E.20 Roadmap Phases (5 phases — brief allows 3–6)

Each phase: goal, themes, outcomes, measurable exit criteria, confidence, dependencies (criticality §G.25), risks, success metrics, resources, readiness gates (§F.24), decision gate, target dates.

### Phase 1 — Foundation (MVP) | target: 0–12 months | Confidence: High
- **Goal:** Ship MVP meeting `01` §15 acceptance.
- **Themes:** T1, T2 (baseline), T5, T6, T7.
- **Outcomes:** Core+Workflow+Viewer+local Plugin; MVP user journey works (`01` §15).
- **Exit criteria (measurable):** 100% P0 FRs pass; MVP journey completes; Sev1=0; coverage ≥ 85/80; docs coverage ≥ 70%.
- **Dependencies:** Core architecture stable (Hard) — `02` §5/`05`; Plugin sandbox v1 (Hard); local install (Hard).
- **Risks:** RISK-001 determinism; RISK-007 plugin privilege escalation; RISK-012 cyclic deps.
- **Metrics:** see KRs O-2026H2-1/2.
- **Resources:** ~5–8 FTE.
- **Readiness gates:** all eight (§F.24).
- **Decision Gate:** MVP release-ready per `08` §6.3.
- **Target:** Year 1.

### Phase 2 — Beta (Ecosystem seed) | 12–24 months | Confidence: Medium→High
- **Goal:** Beta acceptance (`01` §15): Network/Diff viewers, Sub-workflow, breakpoints, Marketplace browse/install, AI Assistant v1.
- **Themes:** T3, T4, T2 (hardened).
- **Exit criteria:** Beta journey completes (`01` §15 Beta); Marketplace auto-audit live; AI suggestion accept/reject flow works; ADRs (§J.33) landed.
- **Dependencies:** Plugin SDK v1 freeze (Hard); supply-chain gate (Hard) `08` §5.2; AI redaction (Hard) `14` §15.
- **Risks:** RISK-008 AI-as-fact; RISK-009 supply-chain update; RISK-004 graph complexity.
- **Metrics:** plugin adoption; AI accept rate; Sev1/Sev2.
- **Resources:** ~8–15 FTE.
- **Decision Gate:** Beta release-ready + SDK semver-frozen.

### Phase 3 — V1 Production | 24–36 months | Confidence: Medium
- **Goal:** V1 acceptance (`01` §15): self-serve publish + audit, AI across Operation surface, workflow-as-document export, OS parity, a11y baseline, i18n.
- **Themes:** T3 (scale), T4, T5, T7.
- **Exit criteria:** third-party developer publishes + passes audit without per-step manual help (`01` §15 V1); exported Workflow accepted as docs.
- **Dependencies:** Marketplace scale (Hard); Security Audited (Hard, requires SEC-ASM-011 ADR); Performance budgets at scale (Soft).
- **Risks:** RISK-011 term drift at scale; RISK-009 supply chain.
- **Decision Gate:** V1 release-ready.

### Phase 4 — V2+ Expansion | 36–48 months | Confidence: Low→Medium
- **Goal:** `01` §15 V2+ vectors: new plugin categories, Macro Recorder, Data Type registry via plugin, cloud-collaboration feasibility research.
- **Themes:** T3 (new categories), T5, T8 (research).
- **Exit criteria:** ≥2 new plugin categories shipped; Macro Recorder used by ≥N users; cloud feasibility ADR landed (kill-or-proceed).
- **Dependencies:** Core stability (Hard) PP-001; Plugin SDK extensibility (Soft); cloud research (Optional).
- **Decision Gate:** Platform Evolution assessment (§N.47); no rewrite triggered.

### Phase 5 — Platform Maturity / Evolution | 48–60 months | Confidence: Low
- **Goal:** Reach architectural limits assessment; decide Incremental/Modular/Rewrite (§N.47); community self-sustains.
- **Themes:** T1, T8 (conditional).
- **Exit criteria:** maturity KPIs (§O.55) ≥ target; evolution-strategy ADR landed; contributor base beyond founders.
- **Dependencies:** outcomes of Phase 4 (Future).
- **Decision Gate:** evolution path chosen; Vision still intact (`00`).

```
Origin: Existing + New
Source: docs/01_PRODUCT_BIBLE.md#15-definition-of-mvp (§15 phase definitions)
Source: docs/08_PLATFORM_GOVERNANCE.md#63-definition-of-release-ready (§6.3 decision gate), #52-supply-chain-and-updates (§5.2)
Source: docs/01_PRODUCT_BIBLE.md#20-product-risks (§20 RISK-*) 
Derived from: 01 §15/§20; 08 §5.2/§6.3
Applies to: All
Enforcement: Policy + Automatic (exit criteria CI gates) + Review (decision gates)
```

---

## E.21 Milestones

| Milestone | Status | Target | Confidence | Key capabilities | Dependencies | Exit criteria |
|-----------|--------|--------|------------|------------------|--------------|---------------|
| M1 MVP | In Progress | Year 1 | High | FR-001/002/003, FEAT-PROJ-001/002, FEAT-HEX/JSON, local plugin install | Core (Hard), Sandbox (Hard) | `01` §15 MVP |
| M2 Beta | Planned | Year 2 | Medium | Network/Diff viewers, Sub-workflow, breakpoints, Marketplace browse/install, AI v1 | SDK v1 (Hard), supply-chain (Hard) | `01` §15 Beta |
| M3 V1 Production | Proposed | Year 3 | Medium | Self-serve publish+audit, AI across surface, export-as-doc, OS parity, a11y, i18n | Marketplace scale (Hard), Security Audited (Hard) | `01` §15 V1 |
| M4 V2+ | Proposed | Year 4 | Low | New plugin categories, Macro Recorder, cloud-collab research | Core stability (Hard) | §15 V2+ |
| M5 Platform Evolution | Proposed | Year 5 | Low | Evolution decision | Phase 4 outcomes (Future) | §N.47 ADR |

Status lifecycle: Proposed → Planned → Committed → In Progress → Completed | Cancelled | Superseded.

```
Origin: Existing + New
Source: docs/01_PRODUCT_BIBLE.md#15-definition-of-mvp (§15)
Source: docs/01_PRODUCT_BIBLE.md#16-product-lifecycle (§16 stages)
Derived from: 01 §15/§16
Applies to: Phase planning
Enforcement: Policy (milestone status reviewed quarterly)
```

---

## E.22 Capability Matrix (Capability → Phase)

| Capability | P1 | P2 | P3 | P4 | P5 |
|------------|:--:|:--:|:--:|:--:|:--:|
| Deterministic Workflow (FR-001) | ✔ | — | — | — | — |
| Immutable versioning (FR-002) | ✔ | — | — | — | — |
| Operation history (FR-003) | ✔ | — | — | — | — |
| Hex/Structured Viewer (`13`) | ✔ | — | — | — | — |
| Local Plugin install | ✔ | — | — | — | — |
| Sub-workflow + breakpoints | — | ✔ | — | — | — |
| Network/Diff Viewer | — | ✔ | — | — | — |
| Marketplace browse/install | — | ✔ | — | — | — |
| AI Assistant v1 (suggestion) | — | ✔ | — | — | — |
| Self-serve publish + audit | — | — | ✔ | — | — |
| AI across Operation surface | — | — | ✔ | — | — |
| Workflow-as-document export | — | — | ✔ | — | — |
| New plugin categories | — | — | — | ✔ | — |
| Macro Recorder | — | — | — | ✔ | — |
| Cloud-collab research | — | — | — | ✔ | (gate) |
| Platform evolution decision | — | — | — | — | ✔ |

```
Origin: New + Derived
Source: docs/13_FEATURE_CATALOG.md (capability categories)
Source: docs/01_PRODUCT_BIBLE.md#15-definition-of-mvp (§15 capability→release)
Derived from: 13; 01 §15
Applies to: Phase planning
Enforcement: Policy
```

---

# F. Confidence & Exit

## F.23 Roadmap Confidence Matrix (RULE-011/012)

| Horizon | Confidence | Rationale |
|---------|------------|-----------|
| 0–6 months | High | In-flight; architecture stable (`02`). |
| 6–12 months | High | MVP scope fixed (`01` §15). |
| 12–24 months | Medium | Beta scope fixed; SDK-freeze risk. |
| 24–36 months | Medium | V1 depends on Phase 2 outcomes. |
| 36–60 months | Low | V2+/evolution depend on unknowns (§J.32). |

**Rule:** No milestone beyond Year 3 carries High confidence without exceptional justification recorded in §P.60.

```
Origin: New Roadmap Item (RULE-012)
Applies to: All milestones
Enforcement: Policy (quarterly confidence re-baseline)
```

---

## F.24 Exit Conditions (phase exits ONLY IF all gates pass — AUDIT-014)

A phase exits **only if** every Readiness Gate is green:

- **Architecture Gate** — layer integrity CI green (`02` §5; RISK-012).
- **Security Gate** — Security Review sign-off for the phase (`14`; `18` §G.33).
- **Performance Gate** — no `15` §3 budget regression beyond threshold (`18` §G.34).
- **Documentation Gate** — doc-co-update done; link/ID check green (`08` §1.3; `18` §G.31).
- **CI Gate** — `17` §L.14 PR + nightly gates green.
- **Migration Gate** — migration/rollback test passes (`08` §5.2).
- **Compatibility Gate** — SemVer correct; deprecation window respected (`17` §C.12; `18` §C.13).
- **Review Gate** — `08` §6.3 release-ready criteria all satisfied (else Experimental, not Stable).

```
Origin: Existing + Derived
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (§L.14)
Source: docs/08_PLATFORM_GOVERNANCE.md#63-definition-of-release-ready (§6.3)
Source: docs/18_DEVELOPMENT_GUIDE.md#g33-security-review-process (§G.33), #g34-performance-review-process (§G.34), #g31-documentation-workflow (§G.31), #c13-deprecation-policy (§C.13)
Derived from: 17 §L.14; 08 §6.3; 18 §G.31/§G.33/§G.34/§C.13
Applies to: All phase exits
Enforcement: Automatic (CI) + Manual (Review) + Policy (decision gate)
```

---

# G. Dependency Management

## G.25 Dependency Criticality Matrix

| Class | Meaning | Examples (DataForge) | If delayed |
|-------|---------|----------------------|------------|
| **Hard** | Blocks; MUST resolve before proceeding. | Core architecture (`02`); Plugin sandbox; SDK v1 freeze; supply-chain gate (`08` §5.2); AI redaction (`14` §15). | Phase slips. |
| **Soft** | Desirable; SHOULD resolve. | Perf budgets at scale; viewer viewport optimisation. | Acceptable degradation; re-plan. |
| **Optional** | Improves; MAY resolve. | SIMD candidates; additional AI providers. | No phase impact. |
| **Future** | Needed later; planned. | Cloud sync protocol; formal verification tooling. | No current impact; tracked. |

Each dependency in §E.20/§E.21 carries one of these classes.

```
Origin: New Roadmap Item
Applies to: All dependencies
Enforcement: Policy (Dependency Board at phase planning)
```

---

# H. Priority & Lifecycle

## H.26 Priority Model

| Priority | Meaning | Scheduling |
|----------|---------|------------|
| Critical | blocks a release/phase | now |
| High | core to the current phase | this cycle |
| Medium | important, flexible | next cycle |
| Low | nice-to-have | backlog |
| Future | not this horizon | opportunity backlog (§I.31) |

## H.27 Prioritization Algorithm

Priority Score = f(Business Value, Technical Value, Risk, Dependencies, Maintenance Cost, Strategic Alignment, Community Impact). Inputs:
- **Business Value** — traces to `01` FR/JTBD coverage.
- **Technical Value** — reduces debt, unblocks others, improves `15` budget.
- **Risk** — probability × impact (`01` §20 RISK-*).
- **Dependencies** — Hard dependencies boost priority of their unblockers.
- **Maintenance Cost** — ongoing burden; high cost dampens.
- **Strategic Alignment** — themes (§B.10) hit.
- **Community Impact** — enables ecosystem (T3) / contributors.

## H.28 Feature Lifecycle

`Idea → Planned → Approved → In Development → Preview → Stable → Deprecated → Removed` (aligns with `01` §16 Draft→Experimental→Stable→Deprecated→Removed and `18` §C.13).

## H.29 Roadmap Item Lifecycle

`Proposed → Planned → Committed → In Progress → Completed | Cancelled | Superseded`. (Aligns with `18` §B.4 task lifecycle at strategic granularity.) Superseded items link their successor.

```
Origin: New + Derived
Source: docs/01_PRODUCT_BIBLE.md#16-product-lifecycle (§16)
Source: docs/01_PRODUCT_BIBLE.md#20-product-risks (§20 RISK-*)
Source: docs/18_DEVELOPMENT_GUIDE.md#b4-full-task-lifecycle (§B.4), #c13-deprecation-policy (§C.13)
Derived from: 01 §16/§20; 18 §B.4/§C.13
Applies to: All items
Enforcement: Policy
```

---

# I. Kill Criteria & Opportunity Management

## I.30 Kill Criteria (RULE-018)

Each applies to a direction or experiment; triggers, decision process, owner.

| Direction / Experiment | Kill trigger | Decision process | Owner |
|------------------------|--------------|------------------|-------|
| **T8 Cloud Readiness** | Cannot preserve `00` Law 5 (local-first) at the design level after 2 design iterations. | RFC fails → ADR "do not proceed" → move to Rejected (§I.31). | Tech Lead |
| **Any experiment** | No measurable improvement vs control after one cycle; or cost > 2× estimate. | Experiment Stop → Opportunity Backlog (Deferred/Rejected). | Theme Owner |
| **Any roadmap item** | Hard dependency unresolved for 2 cycles; or strategic alignment lost (theme retired). | Item Cancellation → Supersede or Cancel. | Tech Lead |
| **Feature in core** | Fails `00` Прил. C 6-condition test. | Revert to plugin or reject (`00` Прил. C). | Architecture Review Board |
| **Project pivot** | Two Phase exit gates red for 2 consecutive cycles; or Vision conflict unresolvable. | Strategic Decision Log entry; re-baseline. | Governance Board |

## I.31 Opportunity Backlog

| Category | Items |
|----------|-------|
| **Future Opportunities** | Formal verification (Kani) for critical Core invariants; additional AI providers; SIMD-optimised hot paths. |
| **Research Ideas** | Cloud collaboration under Law 5; plugin macro recording; novel viewer types. |
| **Watching Technologies** | Rust editions beyond 2024; new safe-transmute APIs; OTel ecosystem maturation. |
| **Deferred Initiatives** | Enterprise Edition (deferred per `01` §15; revisited only if Vision changes). Reason: target audience is individuals (`00` §9). |
| **Rejected Initiatives** | Cloud-mandatory SaaS; forensic legal certification; universal IDE (`00` §15 Non-Goals). Reason: Vision Non-Goals. |

```
Origin: New + Derived
Source: docs/00_VISION.md#15-non-goals (§15), ПРИЛ. C (Evolution Rules 6 conditions)
Source: docs/01_PRODUCT_BIBLE.md#15-definition-of-mvp (§15 Enterprise not planned)
Derived from: 00 §15/Прил. C; 01 §15
Applies to: All directions/experiments
Enforcement: Policy (kill decisions recorded in §P.60)
```

---

# J. Known Unknowns & Pending Decisions

## J.32 Known Unknowns (deliberately unspecified — NOT commitments)

Per brief: these MUST NOT be treated as implementation commitments. They are flagged for resolution via ADR/RFC.

- **Storage indexing strategy** — researched; pending ADR (§J.33).
- **Cloud provider** — not chosen; cloud itself is opt-in research (T8).
- **Marketplace monetization** — undefined; Professional Edition sustains Core (`01` §15); Marketplace monetization is a Phase-3+ decision.
- **Plugin sandbox implementation** — researched (`14` sandbox architecture); concrete isolation model pending ADR.
- **AI orchestration backend** — researched (`10`); local vs provider routing strategy pending.
- **Formal IR playbook / disclosure timeline / CVE policy** — `14` SEC-ASM-011 "Requires ADR".
- **Key rotation / revocation-list format** — `14` SEC-ASM-009 "Requires ADR".
- **Collaboration (real-time, cross-user)** — Reserved (`13` §4.24); not before V2+.

## J.33 Decision Records Pending (ADRs required before future phases)

| Pending ADR | Required before | Source driver |
|-------------|-----------------|---------------|
| Storage indexing strategy | Phase 2 | `05` §13; §J.32 |
| Workflow serialization format | Phase 2 | `07`; `08` §2.2 ExecutionCapsule |
| Plugin isolation model | Phase 2 (Beta Marketplace) | `14` sandbox; §J.32 |
| AI execution model (local vs provider routing) | Phase 2 | `10`; §J.32 |
| Cloud synchronization protocol | Phase 4 (only if T8 proceeds) | T8; §J.32 |
| Formal IR playbook (SEC-ASM-011) | Phase 3 (Security Audited) | `14` §17 |
| Key rotation / revocation format (SEC-ASM-009) | Phase 3 | `14` §11 |
| Platform evolution path (Incremental/Modular/Rewrite) | Phase 5 | §N.47 |

(ADR process is canonical in `20_ADR.md` and `17` §J.33; this section only lists *pending* ones.)

```
Origin: New + Existing
Source: docs/14_SECURITY.md#17-incident-response (§17 SEC-ASM-011), #11-key-management (§11 SEC-ASM-009)
Source: docs/13_FEATURE_CATALOG.md (§4.24 Collaboration Reserved)
Source: docs/05_CORE_ENGINE.md#13 (storage), docs/07_WORKFLOW_ENGINE.md, docs/10_AI_SYSTEM.md, docs/08_PLATFORM_GOVERNANCE.md#22 (ExecutionCapsule §2.2)
Derived from: 14 §11/§17; 13 §4.24; 05 §13; 07; 10; 08 §2.2
Applies to: Phase planning
Enforcement: Policy (phase cannot exit until its required ADRs are Accepted — `20_ADR.md`, `18` §C.11)
```

---

# K. Subsystem Roadmaps (34–44)

Each subsystem: current phase, next milestone, investment mix (§D.17), critical dependencies, kill/graduation criteria. Subsystem ownership and contracts are in `02`/subsystem docs; this section is the *strategic trajectory only*.

## K.34 Core Engine Roadmap (`05`)
- Now: Phase 1 (deterministic, immutable — FR-001/002/003). Next: Phase 3 hardening at scale. Mix: 70% maint. Kill/graduation: if Core cannot hold budgets at 10× → §N.47 evaluation.

## K.35 Storage Engine Roadmap (`05` §13)
- Now: bundle format, atomic commit. Next: indexing ADR (Phase 2). Mix: 60/25. Deps: indexing ADR (Hard). Kill: if portability (`08` §3) cannot be guaranteed → redesign.

## K.36 Workflow Engine Roadmap (`07`)
- Now: MVP graph + 20 op categories. Next: Sub-workflow + breakpoints (Phase 2). Mix: 50/30. Deps: serialization ADR (Hard).

## K.37 Viewer System Roadmap (`11`)
- Now: Hex + Structured (MVP). Next: Network, Diff, Text, Image, Packet (Beta+). Mix: 50/30. Deps: Workflow data source (Hard). Graduation: viewport render `< 16ms` at 10× RAM (`15` §3).

## K.38 AI System Roadmap (`10`)
- Now: Beta suggestions, opt-in. Next: V1 across Operation surface. Mix: 20/60. Deps: redaction (Hard `14` §15), provider abstraction. Kill: if privacy cannot be guaranteed → local-only pivot.

## K.39 Plugin Ecosystem Roadmap (`08`)
- Now: local install (MVP). Next: Marketplace browse/install (Beta), self-serve publish+audit (V1). Mix: 40/35. Deps: SDK v1 freeze (Hard), sandbox ADR (Hard).

## K.40 Security Roadmap (`14`) — Baseline → Hardened → Audited → Certified
- Baseline (MVP): capability model, audit, redaction. Hardened (Beta): supply-chain gate, per-artifact trust. Audited (V1): formal IR playbook (SEC-ASM-011), key rotation (SEC-ASM-009). Certified (research, Phase 4+): external audit; FIPS reconsidered only if regulated FR appears (`14` §10.1). Mix: 50/10/30 risk-reduction.

## K.41 Performance Roadmap (`15`) — profiling → optimization → SIMD → parallelism → caching
- Profiling/optimisation continuous from MVP. SIMD candidates evaluated Phase 4 (GAP-005 in `17`). Parallelism: Worker pool `cores−1` (`15` §6). Caching: bounded LRU (`15` §5). Mix: 30/40.

## K.42 Quality Roadmap (`16`) — Basic CI → Full CI → Coverage → Regression Detection → Formal Verification
- Basic/Full CI from MVP (`17` §L.14). Coverage gate live. Regression detection via nightly. Formal verification research (Phase 4+).

## K.43 Documentation Roadmap
- MVP docs coverage ≥ 70%; Beta ≥ 80%; V1 ≥ 90% (§Q.61). Drift detection via CI link/ID check (`08` §1.3). Quarterly review (`18` §G.32).

## K.44 Technical Debt Roadmap — Debt Register

| Debt ID | Description | Priority | Interest (cost if unpaid) | Payback window | Owner | Retirement plan |
|---------|-------------|----------|---------------------------|----------------|-------|-----------------|
| TD-001 | Inline RFC-ADR notes instead of `docs/20_ADR/` files | Medium | Decision archaeology gets harder | Phase 2 | Tech Lead | Create `docs/20_ADR/` + migrate (resolves `18` GAP-C). |
| TD-002 | Telemetry exact % non-normative (`15` IMPLICIT-BUDGET) | Low | Under/over-instrumentation | Phase 3 | Perf Architect | Benchmark → fix number in `15`. |
| TD-003 | SIMD/alignment rules authored, not measured (`17` GAP-005) | Low | Missed optimisation | Phase 4 | Perf Architect | Profiling → codify. |
| TD-004 | IR playbook pending SEC-ASM-011 | High (blocks Phase 3 Security "Audited") | Incident response ad hoc | Phase 3 | Security Architect | Author ADR + playbook. |
| TD-005 | Human-role ladder composed on `08` §1.2 (not in `08`) | Low | Role ambiguity at scale | Phase 3 | Tech Lead | Consider folding into `08` §1.2 via RFC. |

```
Origin: New + Derived
Source: subsystem docs 05/07/08/10/11; 14 §10.1/§11/§15/§17; 15 §3/§5/§6; 16; 17 GAP-005; 18 GAP-C
Derived from: subsystem docs + 14/15/16/17/18
Applies to: Subsystem planning
Enforcement: Policy (subsystem owner quarterly)
```

---

# L. Scenario Planning (≥4 — AUDIT-007)

| Scenario | What changes | Phase impact | Cut / Add |
|----------|--------------|--------------|-----------|
| **Best Case** | Team grows on plan; no Sev1; SDK freezes cleanly at Beta. | Phases accelerate ~3 months. | Pull Optional items forward (SIMD, extra providers). |
| **Expected Case** | ASM-005 holds; routine Sev3/4; Phase dates as targeted. | Phases as planned. | Baseline. |
| **Worst Case** | Core budgets fail at scale; SDK cannot freeze; Sev1 in stable. | Phase 3 slips; §N.47 evaluation triggers. | Cut V2+ new categories; pivot to stabilisation. |
| **Resource Reduction (−30% team)** | Team shrinks (`18` §L.45). | Phase 2/3 each slip ~1 cycle. | Cut Experiments bucket first (5%→0); defer Macro Recorder, new viewer categories. Protect Core + Security. |
| **Team Growth (2×)** | Team doubles. | Onboarding cost short-term; velocity up after 2 cycles. | Pull Marketplace scale, formal-verification research forward. Risk: architecture drift → enforce `17`/`18` gates harder. |

```
Origin: New Roadmap Item
Derived from: ASM-005; 15 budgets; 18 §L.45
Applies to: Contingency planning
Enforcement: Policy (scenario reviewed quarterly)
```

---

# M. Portfolio View

## M.46 Portfolio Heatmap

| Subsystem | Theme | Priority | Risk | Investment | Confidence | Owner | Target Phase | Maturity | Maint/Innov |
|-----------|-------|----------|------|------------|------------|-------|--------------|----------|-------------|
| Core | T1 | Critical | M | High | High | Tech Lead | P1 | 3/5 | 70/15 |
| Storage | T1 | Critical | M | Med | High | Core Lead | P1–P2 | 2/5 | 60/25 |
| Workflow | T1 | Critical | M | Med | High | WF Lead | P1–P2 | 2/5 | 50/30 |
| Viewer | T1/T6 | High | M | Med | Med | Viewer Lead | P1–P3 | 2/5 | 50/30 |
| AI | T4 | High | H | High | Med | AI Lead | P2–P3 | 1/5 | 20/60 |
| Plugin | T3 | High | H | High | Med | Plugin Lead | P2–P3 | 1/5 | 40/35 |
| Security | T2 | Critical | H | Med | Med | Sec Lead | P1–P4 | 2/5 | 50/10 |
| Performance | T6 | High | M | Med | Low | Perf Lead | P2–P5 | 2/5 | 30/40 |
| Documentation | T7 | High | L | Low | High | Doc Owner | P1+ | 2/5 | 60/20 |

(Maturity 1=draft, 5=self-sustaining; see §O.55.)

```
Origin: New Roadmap Item
Derived from: §B.10 themes; §D.17 matrix; §O.55 maturity
Applies to: Portfolio decisions
Enforcement: Policy (quarterly portfolio review)
```

---

# N. Platform Evolution & Sunset

## N.47 Platform Evolution Strategy (at architectural limits)

Decision criteria across all three options: **Migration Cost, Compatibility Cost, Maintenance Cost, Ecosystem Impact** (brief).

- **Option A — Incremental evolution.** *When:* single subsystem hits a limit; rest is healthy. *Risks:* local complexity grows. *Precedent:* most Rust ecosystem growth. **Preferred default** (PP-001).
- **Option B — Modular split.** *When:* one subsystem's velocity is throttled by monolith coupling. *Risks:* IPC overhead; SemVer fragmentation. *Precedent:* Cargo workspaces; IDE plugin splits.
- **Option C — Major version rewrite.** *When:* Core data-model assumptions invalidated; no incremental path. *Risks:* ecosystem reset; data-migration burden. *Precedent:* rare; avoided by PP-001/PP-008. **Triggering this requires a Vision update** (`00` Прил. C) because data-model decisions are irreversible (PP-008).

Decision recorded as Phase-5 ADR (§J.33).

## N.48 Sunset Strategy

Aligns with `01` §16 and `18` §C.13. Lifecycle: **Active → Deprecated → Legacy → Removed**. Windows:
- **Support Window** — current + previous major (Plugin SDK, `02` §37).
- **Migration Window** — SDK N→N+2; internal N→N+1 (`18` §C.13).
- **Removal Window** — at the end of the migration window, in a MAJOR.
- **Communication Policy** — CHANGELOG + in-tool deprecation warning + migration guide (`17` §C.12.3; `18` §C.13).

## N.49 Release Roadmap — Alpha → Beta → RC → Stable → LTS
Alpha/Beta per `01` §15; RC per `18` §E.20; Stable per `08` §6.3. LTS is **not planned** on the current horizon (community/professional editionss suffice; revisit if enterprise returns to scope).

## N.50 Migration Roadmap
- **API** — per `17` §C.12 / `18` §C.9.
- **Plugin** — per `18` §C.10 (compatibility matrix + migration guide).
- **Storage / Project format** — immutable Documents (`14` SEC-ANTI-013); migration via versioned schema + write-to-temp-then-rename; never in-place overwrite.

## N.51 Technology Evolution
Rust edition/MSRV per `17` §J.30/§J.34; dependency policy per `17` §J.31 / `18` §H.35; toolchain/CI per `17` §L.14 / `18` §D.19; build system reproducibility per `08` §5.2.

## N.52 Community Roadmap (if open source)
- Phase 1–2: small invited group; PP-007 (stability before community growth).
- Phase 3: public contribution channel; contributor ladder (`18` §I.37) documented; CODEOWNERS (`18` §I.38) live.
- Phase 4+: self-sustaining — third-party plugins, external ADR authors, governance maturation.

```
Origin: New + Derived
Source: docs/01_PRODUCT_BIBLE.md#16-product-lifecycle (§16), #15-definition-of-mvp (§15)
Source: docs/02_ARCHITECTURE.md#extension-architecture (§37)
Source: docs/14_SECURITY.md (SEC-ANTI-013 atomic write)
Source: docs/17_CODE_STANDARDS.md (§C.12, §J.30/§J.31/§J.34, §L.14)
Source: docs/18_DEVELOPMENT_GUIDE.md (§C.9/§C.10/§C.13, §D.19, §H.35, §I.37/§I.38, §E.20)
Source: docs/08_PLATFORM_GOVERNANCE.md#52-supply-chain-and-updates (§5.2 reproducible build)
Derived from: 01 §15/§16; 02 §37; 14 SEC-ANTI-013; 17; 18; 08 §5.2
Applies to: Evolution & sunset
Enforcement: Policy + Review (RFC/ADR for each option)
```

---

# O. Health & Metrics

## O.53 North Star Metrics (≥5)

| Metric | Why | Target (Year 3) |
|--------|-----|-----------------|
| **Projects Created** (active, weekly) | leading indicator of real use | trending up |
| **Plugin Adoption Rate** | ecosystem health (T3) | ≥ 30% of users install ≥ 1 plugin |
| **Automation Rate** (workflows run / user / week) | core value delivered | trending up |
| **Median Startup Time** | DX (`15`) | within `15` cold-start implicit budget |
| **Active Developers** (contributors + plugin authors) | community health | beyond founding team |
| **Reproducibility** (re-runs identical, %) | `00` §25 success definition | 100% on deterministic ops (FR-001) |

## O.54 Success Metrics
Release Frequency (`18` RULE-005); Adoption; Plugin Count; Performance KPIs (`15` §3); Documentation Coverage (§Q.61); Stability (Sev1/Sev2 count); CI Success Rate (`17` §L.14); Time to Release.

## O.55 Maturity KPIs (1–5 per area, baseline + phase targets)

| Area | Baseline (now) | P1 | P2 | P3 | P5 |
|------|----------------|----|----|----|----|
| Architecture | 2 | 3 | 3 | 4 | 5 |
| Documentation | 2 | 3 | 4 | 4 | 5 |
| Testing | 2 | 3 | 3 | 4 | 5 |
| Plugin Ecosystem | 1 | 2 | 3 | 4 | 4 |
| DX | 2 | 3 | 3 | 4 | 4 |
| Release | 2 | 3 | 3 | 4 | 5 |
| Security | 2 | 3 (Baseline) | 3 (Hardened) | 4 (Audited) | 4–5 (Certified-research) |
| Performance | 2 | 3 | 3 | 4 | 4 |

## O.56 Roadmap Health Model (quarterly)

Green/Yellow/Red from: missed milestones, technical debt (§K.44), velocity, risk, documentation, coverage, release stability, community health.
- **Green** — ≥ 80% of in-flight milestones on plan; no red gates.
- **Yellow** — 60–80% on plan, or one red gate recoverable next cycle. Action: re-plan, no scope adds.
- **Red** — < 60% on plan, or two+ red gates, or a Sev1 in stable. Action: freeze scope; activate scenario (§L); escalate (§P.59).

## O.57 Confidence Decay Policy
Restates §F.23: Year 1 High, Year 2–3 Medium, Year 4–5 Low; no High beyond Year 3 without §P.60 justification.

```
Origin: New + Derived
Source: docs/00_VISION.md#25-success-criteria (§25 reproducibility)
Source: docs/01_PRODUCT_BIBLE.md#17-functional-requirements (FR-001 determinism)
Source: docs/15_PERFORMANCE.md#3 (§3 budgets), #13 (§13 telemetry)
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (§L.14)
Source: docs/18_DEVELOPMENT_GUIDE.md (RULE-005 cadence)
Derived from: 00 §25; 01 FR-001; 15 §3/§13; 17 §L.14; 18 RULE-005
Applies to: All strategy
Enforcement: Policy (quarterly assessment) + Automatic (metrics pipeline)
```

---

# P. Decision & Change Management

## P.57 Change Management (how the roadmap changes)
- Propose: anyone opens a Roadmap Change issue.
- Approve: Tech Lead + Governance Board (architecture-impacting changes additionally need ARB, `18` §I.37).
- Document: record in §P.60; update traceability (§S.64).
- Communicate: release-notes channel + roadmap doc update.
- Cadence: changes batched at quarterly review; emergency changes per §P.59.

## P.58 Vision Change Process
`Vision Update → Impact Analysis → Roadmap Review → Architecture Validation → Approval → Replanning`. A Vision change is the only path to alter a Non-Goal (`00` §15) or an Evolution-Rules outcome (`00` Прил. C). Per `00` §status, the document is immutable except through its Evolution Rules.

## P.59 Decision Escalation Model (6 types)

| Decision | Chain |
|----------|-------|
| Roadmap slips | Program Manager → Tech Lead |
| Milestone cancelled | Tech Lead → Architect → Stakeholders |
| Investment changes | Program Manager → Tech Lead → Governance Board |
| Vision changes | Tech Lead → Architect → Governance Board → Community (if open source) |
| Architecture blocked | Maintainer → Architect → Tech Lead |
| Resource shortage | Program Manager → Tech Lead → Governance Board |

## P.60 Strategic Decision Log

(Not ADRs — strategic decisions. ADRs live in `docs/20_ADR.md` / `docs/20_ADR/`.)

| Date | Decision | Reason | Impact | Alternatives | Review date | Owner |
|------|----------|--------|--------|--------------|-------------|-------|
| 2026-07-17 | Adopt 5-Phase roadmap mapped to `01` §15 | Aligns strategy with canonical release sequence | Phase planning | 3-phase coarse; 6-phase fine | 2026Q4 | Tech Lead |
| 2026-07-17 | Enterprise Edition stays Non-Goal | `00` §9 audience; `01` §15 | Scope discipline | Enterprise SKU | if Vision changes | Tech Lead |
| 2026-07-17 | Cloud is opt-in research (T8) with kill criteria | `00` Law 5 | T8 gating | commit/no-commit cloud | Phase 4 | Tech Lead |

```
Origin: New + Derived
Source: docs/00_VISION.md (Прил. C Evolution Rules; §status immutability)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3)
Source: docs/18_DEVELOPMENT_GUIDE.md#i37-project-governance (§I.37 ARB)
Derived from: 00 Прил. C; 08 §1.3; 18 §I.37
Applies to: Roadmap governance
Enforcement: Policy
```

---

# Q. Documentation Coverage Matrix

## Q.61 Documentation Coverage Matrix

Status legend: ✅ done · 🔶 partial · ❌ missing · ➖ N/A. Updated each release per `18` §G.31.

| Feature area | Architecture (`02`) | API (rustdoc/SDK) | Tests (`16`) | Examples | Tutorial | Migration | Status |
|--------------|:---:|:---:|:---:|:---:|:---:|:---:|--------|
| Core Engine (FR-001/002/003) | ✅ | 🔶 | 🔶 | 🔶 | ❌ | ➖ | In Progress |
| Project System (FEAT-PROJ-*) | ✅ | 🔶 | 🔶 | 🔶 | ❌ | ➖ | In Progress |
| Workflow Editor (`13` WFEDIT) | ✅ | 🔶 | 🔶 | 🔶 | ❌ | ➖ | In Progress |
| Hex/Structured Viewer | ✅ | 🔶 | 🔶 | 🔶 | ❌ | ➖ | In Progress |
| Plugin SDK (`08`) | ✅ | 🔶 | 🔶 | 🔶 | ❌ | ➖ | In Progress |
| Security model (`14`) | ✅ | 🔶 | 🔶 | 🔶 | ❌ | ➖ | In Progress |
| Performance budgets (`15`) | ✅ | ➖ | 🔶 | 🔶 | ➖ | ➖ | In Progress |
| AI Assistant (`10`) | ✅ | 🔶 | 🔶 | ❌ | ❌ | ➖ | Planned |
| Marketplace (`08` §5.2) | ✅ | 🔶 | ❌ | ❌ | ❌ | ➖ | Planned |

Targets: MVP ≥ 70% Complete; Beta ≥ 80%; V1 ≥ 90% (per §K.43).

```
Origin: New Roadmap Item
Source: docs/18_DEVELOPMENT_GUIDE.md#g31-documentation-workflow (§G.31)
Derived from: 18 §G.31
Applies to: Release readiness
Enforcement: Automatic (CI doc coverage) + Manual (Review)
```

---

# R. Risk Management

## R.62 Risk Register

Technical/organisational/architectural/product/resource/budget risks. Product risks RISK-001–012 are canonical in `01` §20; this register extends them with strategic risks (referenced, not duplicated).

| ID | Category | Risk | P | I | Mitigation | Owner |
|----|----------|------|---|---|------------|-------|
| SR-001 | Strategic | ASM-002 wrong (architecture won't scale) | L | H | Phase-5 evolution assessment (§N.47); budget gates (`15`) | Tech Lead |
| SR-002 | Strategic | SDK cannot freeze at Beta (ASM-003 wrong) | M | H | SDK ADRs (§J.33); conformance tests (`17` §I.27) | Plugin Architect |
| SR-003 | Security | SEC-ASM-011/009 ADRs slip past Phase 3 | M | H | TD-004 payback plan (§K.44) | Security Architect |
| SR-004 | Resource | Team growth slower than ASM-005 | M | M | Resource-reduction scenario (§L) | Tech Lead |
| SR-005 | Product | RISK-011 term drift at scale | H | H | Glossary + traceability (`01` §0/§18; `17` §A.2) | Doc Owner |
| SR-006 | Ecosystem | Marketplace supply-chain incident | M | H | Per-artifact trust (`14` §16); rollback (`18` §E.24) | Security Architect |
| (Product risks) | — | see `01` §20 RISK-001–012 | — | — | (canonical) | — |
| (Security risks) | — | see `14` §19 Risk table | — | — | (canonical) | — |

## R.63 Constraint Register

Budget / Time / Team / Technology constraints per §D.19. (Not duplicated here; §D.19 is canonical.)

```
Origin: New + Existing
Source: docs/01_PRODUCT_BIBLE.md#20-product-risks (§20 RISK-001–012)
Source: docs/14_SECURITY.md#19 (risk table)
Source: docs/19_ROADMAP.md#d19-constraint-management (§D.19 — this doc)
Derived from: 01 §20; 14 §19; §D.19
Applies to: Risk planning
Enforcement: Policy (quarterly risk review)
```

---

# S. Traceability & Reference

## S.64 Traceability Matrix (ROAD-REQ → Origin → Section)

| ROAD-REQ | Origin | Section | Primary source |
|----------|--------|---------|----------------|
| ROAD-REQ-001 | New | §A.1 | Authored |
| ROAD-REQ-002 | New | §A.2 | Authored (glossary; links 17 §A.2/18 §A.2) |
| ROAD-REQ-003 | Existing+Derived | §A.3 | 00 Прил. C/D; 02 §37; 08 §1.3; 17; 18 |
| ROAD-REQ-004 | Existing (brief) | §A.4 | PLATFORM-PRINCIPLE-001–008 |
| ROAD-REQ-005 | New+Derived | §A.5 | ASM; 00 §9/§15; 14 §17/§11 |
| ROAD-REQ-006 | Existing+Derived | §A.6 | 00 §15; 01 §14/§15 |
| ROAD-REQ-007 | Existing+Derived | §A.7 | 00 §15; 01 §15; 02 §37 |
| ROAD-REQ-008 | New | §A.8 | RULE-013 |
| ROAD-REQ-009 | Existing+Derived | §B.9 | 00 §25; 01 §15; 18 §A.1 |
| ROAD-REQ-010 | New+Derived | §B.10 | 00 §19–24/Прил. A/§25; 08 §5.2 |
| ROAD-REQ-011 | New+Derived | §B.11 | 01 §15/§17; 13; 08 §2/§5.2; 14; 15; 10 |
| ROAD-REQ-012 | Derived | §B.12 | 02 §5; 05 §3; 07; 08 §5.2/§5.3; 10; 11; 14 §15/§16; 17 §B.3; 18 §A.3; 00 Law 5/Прил. C; PP-* |
| ROAD-REQ-013 | Derived | §B.13 | 01 §5/§15/§17; 13; 12; 02 §32 |
| ROAD-REQ-014 | Derived | §B.14 | 01 §15/§24; 15 §3 |
| ROAD-REQ-015 | New+Derived | §C.15 | 01 §15/§17; 16 §5.2; 17 §L.14; 14 §17; 08 §5.2 |
| ROAD-REQ-016 | New+Derived | §D.16 | 00 §25; 02 §5; 10; 08 §1.3 |
| ROAD-REQ-017 | New | §D.17 | PP-*; §O.55 |
| ROAD-REQ-018 | New+Derived | §D.18 | 18 final; ASM-005/006; SEC-ASM-009 |
| ROAD-REQ-019 | New+Derived | §D.19 | 18 §I.37/RULE-005; 17 §J.30/§J.34; 14 §16; 08 §5.2; 00 Law 5 |
| ROAD-REQ-020 | Existing+New | §E.20 | 01 §15; 08 §5.2/§6.3; 01 §20 |
| ROAD-REQ-021 | Existing+New | §E.21 | 01 §15/§16 |
| ROAD-REQ-022 | New+Derived | §E.22 | 13; 01 §15 |
| ROAD-REQ-023 | New | §F.23 | RULE-012 |
| ROAD-REQ-024 | Existing+Derived | §F.24 | 17 §L.14; 08 §6.3; 18 §G.31/§G.33/§G.34/§C.13 |
| ROAD-REQ-025 | New | §G.25 | Authored |
| ROAD-REQ-026..029 | New+Derived | §H.26–29 | 01 §16/§20; 18 §B.4/§C.13 |
| ROAD-REQ-030 | New+Derived | §I.30 | 00 §15/Прил. C; 01 §15 |
| ROAD-REQ-031 | New+Derived | §I.31 | 00 §15; 01 §15 |
| ROAD-REQ-032 | New+Existing | §J.32 | 14 §11/§17; 13 §4.24; 05 §13; 07; 10; 08 §2.2 |
| ROAD-REQ-033 | New+Existing | §J.33 | 14 §11/§17; 20_ADR; 17 §J.33 |
| ROAD-REQ-034..044 | New+Derived | §K.34–44 | subsystem docs; 14; 15; 16; 17 GAP; 18 GAP |
| ROAD-REQ-045 | New | §L.45 | ASM-005; 15; 18 §L.45 |
| ROAD-REQ-046 | New | §M.46 | §B.10; §D.17; §O.55 |
| ROAD-REQ-047 | New | §N.47 | PP-001/PP-008; 00 Прил. C |
| ROAD-REQ-048 | Existing+Derived | §N.48 | 01 §16; 02 §37; 18 §C.13; 17 §C.12.3 |
| ROAD-REQ-049..052 | Existing+Derived | §N.49–52 | 01 §15; 08 §6.3; 14 SEC-ANTI-013; 17 §J.30/§J.31/§J.34/§L.14/§C.12; 18; 08 §5.2 |
| ROAD-REQ-053 | New+Derived | §O.53 | 00 §25; 01 FR-001; 15 §3/§13 |
| ROAD-REQ-054 | New+Derived | §O.54 | 18 RULE-005; 15 §3; 17 §L.14 |
| ROAD-REQ-055 | New | §O.55 | Authored (maturity model) |
| ROAD-REQ-056 | New | §O.56 | Authored (health model) |
| ROAD-REQ-057 | New | §O.57 | RULE-012 |
| ROAD-REQ-058..060 | New+Derived | §P.57–60 | 00 Прил. C; 08 §1.3; 18 §I.37 |
| ROAD-REQ-061 | New+Derived | §Q.61 | 18 §G.31 |
| ROAD-REQ-062 | New+Existing | §R.62 | 01 §20; 14 §19; §D.19 |
| ROAD-REQ-063 | Existing+Derived | §R.63 | §D.19 |
| ROAD-REQ-064 | New | §S.64 | This matrix |
| ROAD-REQ-065 | New+Existing | §S.65 | This doc + authority order (08 §1.1) |
| ROAD-REQ-066 | New | §S.66 | Authored; unique |
| ROAD-REQ-067 | New | §S.67 | Authored; unique |
| ROAD-REQ-068 | New | §S.68 | Authored; unique |
| ROAD-REQ-069 | New | §S.69 | Authored |

---

## S.65 Scope & Boundaries

### 65.1 This document regulates
Strategic direction; themes; OKRs; investment; phases/milestones; dependency criticality; priority/lifecycle; kill criteria; opportunity backlog; known unknowns; pending ADRs; subsystem trajectories; scenarios; portfolio; evolution/sunset; health/metrics; decision/change management; documentation coverage; risk.

### 65.2 Regulated by other documents (link, do not duplicate)
| Document | Regulates |
|----------|-----------|
| `00_VISION.md` | Constitution, Product Laws, Evolution Rules, Decision Framework, Non-Goals, Success Criteria, North Star. |
| `01_PRODUCT_BIBLE.md` | FR-*, JTBD-*, MVP/Beta/V1/V2+, Editions, RISK-*, lifecycle stages. |
| `02_ARCHITECTURE.md` | Architecture, layers, module Public APIs, SDK versioning. |
| `08_PLATFORM_GOVERNANCE.md` | Authority order, release-ready definition, supply-chain gate, governance invariants. |
| `14_SECURITY.md` | Security model, severity, supply chain, incident response (SEC-ASM-011/009). |
| `15_PERFORMANCE.md` | Budgets, memory model, telemetry budget. |
| `16_TESTING.md` | Test strategy, coverage targets. |
| `17_CODE_STANDARDS.md` | Code style, API design rules, CI gates, deprecation code rules. |
| `18_DEVELOPMENT_GUIDE.md` | Development process, roles, lifecycles, review processes. |

### 65.3 Gaps surfaced (AUDIT-002 / AUDIT-009)

| Gap ID | Description | Source | Action |
|--------|-------------|--------|--------|
| GR-001 | `docs/20_ADR.md` vs `docs/20_ADR/` directory collision (`17`/`18` reference the directory; this brief creates the file) | `17` §J.33; `18` §C.11/GAP-C | Stage 2 picks `docs/20_ADR.md` as the process doc; individual records go to `docs/20_ADR/NNN.md`. Update `17`/`18` if needed. |
| GR-002 | SEC-ASM-011/009 ADRs pending | `14` §11/§17 | Phase-3 blocker (§J.33). |
| GR-003 | LTS edition not decided | — | N.49 declares "not planned"; revisit if Enterprise returns. |

---

## S.66 Roadmap Invariants (ROAD-INV-NNN — ≥15, unique)

- **ROAD-INV-001:** Every roadmap item traces Vision → Theme → Goal → Capability → Subsystem → Milestone → Release → Phase → Investment → KPI. (§0.4)
- **ROAD-INV-002:** No feature is scheduled before its architectural foundation. (§A.3; PP-001)
- **ROAD-INV-003:** No Low-confidence item is presented as committed. (RULE-008)
- **ROAD-INV-004:** Every strategic direction has measurable exit criteria or kill criteria. (PP-005; §I.30)
- **ROAD-INV-005:** A Known Unknown is never an implementation commitment. (§J.32)
- **ROAD-INV-006:** A phase exits only if all eight Readiness Gates pass. (§F.24)
- **ROAD-INV-007:** No milestone beyond Year 3 is High-confidence without §P.60 justification. (§F.23)
- **ROAD-INV-008:** The roadmap never overrides a higher-priority document. (§0 authority)
- **ROAD-INV-009:** The roadmap is not a contract; dates are targets. (§A.8)
- **ROAD-INV-010:** Enterprise Edition remains a Non-Goal unless Vision changes. (§A.7)
- **ROAD-INV-011:** Cloud features remain opt-in research unless T8 kill criteria are cleared. (§I.30)
- **ROAD-INV-012:** Every capability has a named lifecycle owner. (PP-004; `18` §I.37)
- **ROAD-INV-013:** Public API changes follow the documented deprecation cycle. (PP-003)
- **ROAD-INV-014:** Community growth never precedes platform stability. (PP-007)
- **ROAD-INV-015:** Data-model decisions are treated as irreversible. (PP-008; `00` Law 1)
- **ROAD-INV-016:** Roadmap changes are recorded in the Strategic Decision Log. (§P.60)

---

## S.67 Roadmap Laws (ROAD-LAW-NNN — ≥15, unique)

- **ROAD-LAW-001:** Strategy serves the constitution (`00`), not the calendar.
- **ROAD-LAW-002:** The order of phases is a decision, not a default — it has a documented rationale. (§B.12)
- **ROAD-LAW-003:** Stability precedes growth — in code, ecosystem, and community. (PP-007)
- **ROAD-LAW-004:** A direction without kill criteria is a bet, not a plan. (§I.30)
- **ROAD-LAW-005:** Confidence decays with horizon — honestly. (§F.23)
- **ROAD-LAW-006:** Investment follows dependency — fund the unblocker first. (§D.16)
- **ROAD-LAW-007:** A missed milestone is information, not a failure — unless it's hidden.
- **ROAD-LAW-008:** Scenarios exist to make surprises slower, not rarer. (§L.45)
- **ROAD-LAW-009:** The roadmap that never changes is the roadmap that's ignored.
- **ROAD-LAW-010:** What we are *not* doing is as important as what we are. (§A.7)
- **ROAD-LAW-011:** A Non-Goal refused once on principle stays refused until the principle changes. (`00` §15)
- **ROAD-LAW-012:** Architecture is reversible; data model is not — plan accordingly. (PP-008)
- **ROAD-LAW-013:** The core is extended, never rewritten — until an ADR says otherwise. (PP-001; §N.47)
- **ROAD-LAW-014:** Replace before remove — always run the new alongside the old. (PP-002)
- **ROAD-LAW-015:** Health is measured, not asserted. (§O.56; GOV-INVARIANT-007)
- **ROAD-LAW-016:** The roadmap is a living document, dead the day it stops changing.

---

## S.68 Roadmap Anti-Patterns (ROAD-ANTI-NNN — ≥20, unique)

| ID | Problem | Why it's wrong | Correct approach |
|----|---------|----------------|------------------|
| ROAD-ANTI-001 | Feature-first roadmap | Architecture rots under it | Architecture-before-features (§A.3) |
| ROAD-ANTI-002 | High-confidence 5-year milestones | False precision | Confidence decay (§F.23) |
| ROAD-ANTI-003 | Directions without kill criteria | Sunk-cost trap | Kill criteria (§I.30) |
| ROAD-ANTI-004 | Roadmap-as-contract | Brittle; destroys trust | §A.8 declaration |
| ROAD-ANTI-005 | Scheduling a feature before its Hard dependency | Guaranteed slip | Dependency-criticality (§G.25) |
| ROAD-ANTI-006 | Enterprise scope creep | Violates Non-Goal | `00` §15; ROAD-INV-010 |
| ROAD-ANTI-007 | Cloud-by-default | Violates Law 5 | Opt-in research T8 (§B.10) |
| ROAD-ANTI-008 | Rewriting the stable core | PP-001 violation | Extend/replace incrementally (§N.47) |
| ROAD-ANTI-009 | Removing before replacing | PP-002 violation | Parallel running (§N.48) |
| ROAD-ANTI-010 | Community growth before stability | PP-007 violation | Stabilise first (§N.52) |
| ROAD-ANTI-011 | "Improve quality" as an exit criterion | Unmeasurable | RULE-004; concrete metrics |
| ROAD-ANTI-012 | Two facts, two owners | Drift | GOV-INVARIANT-001 |
| ROAD-ANTI-013 | Treating a Known Unknown as a plan | Over-commitment | §J.32 |
| ROAD-ANTI-014 | Skipping a Readiness Gate to hit a date | Unsafe release | §F.24 |
| ROAD-ANTI-015 | Funding innovation before unblocking Core | Cascade slip | §B.12; §D.16 |
| ROAD-ANTI-016 | Locking the Plugin SDK too early | Forced breaking changes | PP-006; Phase 2 freeze |
| ROAD-ANTI-017 | Scaling Marketplace before supply-chain gate | Incident risk | `08` §5.2; `14` §16 |
| ROAD-ANTI-018 | No Strategic Decision Log | Lost rationale | §P.60 |
| ROAD-ANTI-019 | Roadmap drift from Vision | Strategic invalidity | §P.58 Vision-change process |
| ROAD-ANTI-020 | Gaming North Star metrics | Goodhart | Observe, don't game (`18` DEV-LAW-006) |
| ROAD-ANTI-021 | Hiding a missed milestone | Loss of trust | ROAD-LAW-007 |

---

## S.69 Future Evolution (how the roadmap itself evolves)

- This roadmap is re-baselined quarterly (§O.56); a re-baseline is a §P.60 entry.
- Confidence is refreshed each cycle (§F.23).
- New themes require Vision alignment (§P.58) — themes do not appear spontaneously.
- Killed items move to Opportunity Backlog (§I.31) with reasons.
- When the platform approaches an architectural limit, §N.47 triggers an evolution ADR.
- This document follows `18` §G.32 maintenance: stale sections are marked or updated; the quarterly sweep is the backstop.

```
Origin: New
Source: docs/18_DEVELOPMENT_GUIDE.md#g32-documentation-maintenance (§G.32)
Applies to: This document
Enforcement: Policy (quarterly review)
```

---

## FINAL AUDIT (AUDIT-001 through AUDIT-018)

- **AUDIT-001 No Duplication** — every fact from `00–18` is summarised + linked, not restated; ROAD-INV/LAW/ANTI unique and distinct from other families.
- **AUDIT-002 No Invented References** — every `Source:` is a verified anchor or marked Introduced; gaps in §S.65.3.
- **AUDIT-003 Extend, Not Redefine** — release sequence (§0.3) and lifecycle (§H.28) reuse `01` §15/§16; phase mapping, not redefinition.
- **AUDIT-004 Measurable Exit Criteria** — every phase (§E.20) and milestone (§E.21) has measurable criteria; no vague phrasing.
- **AUDIT-005 Dependency Completeness** — every phase/item dependency carries a criticality (§G.25); order justified (§B.12).
- **AUDIT-006 Risk Documentation** — every phase has risks (§E.20); Risk Register §R.62 (incl. canonical `01` §20 + `14` §19).
- **AUDIT-007 Coverage Complete** — 69 areas; Themes Matrix (§B.11); OKR (§C.15); Investment Buckets (§D.16); Architecture Investment Matrix (§D.17); Kill Criteria (§I.30); Opportunity Backlog (§I.31); Scenarios (§L.45, 5); Portfolio Heatmap (§M.46); Platform Evolution 3 options (§N.47); Sunset (§N.48); Strategic Decision Log (§P.60); Prioritization Rationale (§B.12); Success 5 dims (§B.9); Non-Goals (§A.7); North Star ≥6 (§O.53); Health Green/Yellow/Red (§O.56); Confidence Decay (§F.23); Decision Escalation 6 types (§P.59); Dependency Criticality (§G.25); Platform Evolution Principles 8 (§A.4); Invariants 16, Laws 16, Anti-Patterns 21.
- **AUDIT-008 Traceability** — §S.64 matrix; §0.4 chain; §B.13 worked example.
- **AUDIT-009 Confidence Levels** — every milestone (§E.21) + phase (§E.20) carries confidence; Low items have raise-confidence plans (e.g. Phase 4/5 → research/ADR).
- **AUDIT-010 Confidence Decay** — §F.23 matches the policy; no High beyond Year 3 without §P.60 justification.
- **AUDIT-011 Assumptions/Out-of-Scope/Non-Goals** — §A.5/§A.6/§A.7.
- **AUDIT-012 Roadmap ≠ Contract** — §A.8.
- **AUDIT-013 Change Management** — §P.57/§P.58/§P.59.
- **AUDIT-014 Decision & Readiness Gates** — §E.20 decision gates; §F.24 readiness gates.
- **AUDIT-015 Maturity KPIs** — §O.55 baseline + phase targets.
- **AUDIT-016 Technical Debt** — §K.44 Debt Register with all required fields.
- **AUDIT-017 Item Completeness** — §E.20/§E.21 items carry Goal/Owner/Priority/Dependencies/Exit/Metrics/Risk/Confidence/Decision Gate/Target Release/Theme.
- **AUDIT-018 Themes Matrix** — §B.11 expands every theme.
