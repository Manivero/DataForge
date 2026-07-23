# 18. DataForge Development Guide

> **Status:** Authoritative specification for **how the DataForge team works** — the development *process*.
> **Scope (§A.1):** Roles, decision-making, task & release lifecycles, evolution/change management, workflow conventions, quality-assurance *process*, dependencies/infrastructure process, and governance.
> **Out of scope (pointers, not duplicates):** system architecture (`02_ARCHITECTURE.md`), code style (`17_CODE_STANDARDS.md`), test strategy (`16_TESTING.md`), security model (`14_SECURITY.md`), performance budgets (`15_PERFORMANCE.md`), the code-review *checklist* (`17` Appendix L.13), cross-document authority & release-ready definition (`08_PLATFORM_GOVERNANCE.md`).
> **Authority:** This document is normative for process. Its position in the authority order is defined by `08_PLATFORM_GOVERNANCE.md §1.1` — it sits **below** `00_VISION.md`, `01_PRODUCT_BIBLE.md`, `02_ARCHITECTURE.md`, and `08_PLATFORM_GOVERNANCE.md`, and **above** code. Where this guide conflicts with any of those, the higher source wins.
> **Keywords:** RFC 2119 — **MUST / MUST NOT / SHOULD / SHOULD NOT / MAY**. Vague phrasing forbidden.

---

## 0. How to Read This Document

### 0.1 Priority Hierarchy for Process Conflicts

When two process rules conflict, the higher entry wins; the weaker MUST reference the stronger rather than restate it.

```
1. Security Policy (docs/14_SECURITY.md)
2. Backward Compatibility (public contracts, esp. Plugin SDK)
3. Quality Gates (docs/16_TESTING.md, docs/17_CODE_STANDARDS.md §L.14)
4. Release Stability (this document)
5. Development Velocity (this document)
```

This hierarchy is consistent with — and does not override — the document-authority order in `08_PLATFORM_GOVERNANCE.md §1.1`.

### 0.2 Origin Classification (RULE-002 / AUDIT-008)

Every section ends with:

```
Origin:  Existing Process | Derived Process | New Process
Source / Derived from / Introduced by:  <pointer or chain>
Applies to:  All | Contributors | Maintainers | Architects | Release Team | Tech Lead
Enforcement:  Automatic (CI) | Manual (Review) | Policy | Hybrid
Time budget:  <where applicable, per RULE-005>
```

- **Existing Process** — already defined elsewhere (`08`, `14`, `16`, `17`, …); this guide codifies its process implication and links.
- **Derived Process** — logically follows from an existing requirement.
- **New Process** — authored here; no upstream doc covers it.

### 0.3 Verified-Anchor Policy (AUDIT-002 / AUDIT-009)

Every `Source: docs/XX.md#anchor` MUST point to a heading that exists. Verified anchors used in this document include `08_PLATFORM_GOVERNANCE.md` `#11-order-of-authority`, `#13-controlled-evolution`, `#52-supply-chain-and-updates`, `#63-definition-of-release-ready`, `#7-governance-invariants`; and `14_SECURITY.md` `#16-supply-chain-security`, `#17-incident-response`, `#18-security-governance`. Slugs that look plausible but do **not** resolve MUST NOT be used.

### 0.4 Relationship to `17_CODE_STANDARDS.md`

`17` is the *code* standard; this document is the *process* standard. Overlap is resolved by RULE-003:

- The **code-review checklist** (what a reviewer checks) is canonical in `17` Appendix L.13. This document defines the **review process** (who reviews, in what order, in what time) in §D.18 and links rather than duplicates.
- The **ADR template, triggers, and lifecycle** are canonical in `17` §J.33. This document defines the **ADR workflow** as it fits the task lifecycle (§C.11) and cites the template.
- The **PR quality gates** (CI checks) are canonical in `17` §L.14. This document defines the **CI/CD workflow** sequencing (§D.19) and cites the gate set.

### 0.5 Authored-vs-Pending Disclaimer

Some process areas referenced by the brief (formal IR playbook, CVE policy, disclosure timeline) are **explicitly not defined** in `00–17`; `14_SECURITY.md §17` flags them `SEC-ASM-011` "Requires ADR". This guide introduces the *minimum* process scaffolding for them and labels each as `Introduced by: this document` / `[Pending: SEC-ASM-011 ADR]` rather than pretending a fuller process exists.

---

# A. Foundation

## A.1 Purpose & Scope

### 1.1 Purpose
This document defines the **single, canonical development process** for DataForge: how work is proposed, decided, built, reviewed, released, and maintained. It exists so that a new contributor can trace the full path from idea to production without tribal knowledge.

### 1.2 Scope — what this document regulates
Task & release lifecycles; evolution/change management (architecture, API, SDK, ADR, RFC, deprecation); development workflow (branching, commits, PRs, review, CI/CD); release & operations; project management; QA *process* (not strategy); dependency & infrastructure process; governance (human roles, ownership).

### 1.3 Non-goals (regulated elsewhere — link, do not duplicate)
| Topic | Owner document |
|-------|----------------|
| System architecture, layers, module Public APIs | `02_ARCHITECTURE.md` |
| Code style, naming, API design rules, review checklist, CI gate set | `17_CODE_STANDARDS.md` |
| Test strategy, coverage targets, test data | `16_TESTING.md` |
| Security model, capability model, audit, supply-chain *contracts* | `14_SECURITY.md` |
| Performance budgets, memory model, telemetry *budget* | `15_PERFORMANCE.md` |
| Document authority order, release-ready definition, governance invariants | `08_PLATFORM_GOVERNANCE.md` |

```
Origin: New Process
Introduced by: this document
Applies to: All
Enforcement: Policy
```

---

## A.2 Glossary

Canonical process terms. Synonyms forbidden (AUDIT-006 / AUDIT-013). Domain/code terms already defined in `17` §A.2 are linked, not redefined.

| Term | Definition | Source |
|------|------------|--------|
| **Contributor** | Anyone who submits a change; has no merge rights on protected branches. | this doc §I.37 |
| **Maintainer** | A role with merge rights on at least one subsystem; accountable for its quality gate. | this doc §I.37 |
| **Architect** | A role accountable for a layer's boundaries and ADRs; final say on architectural fit within their area. | this doc §I.37 |
| **Release Manager** | A role accountable for a release cycle: freeze, RC, validation, tag, announce. | this doc §I.37 |
| **Tech Lead** | The single accountable owner of cross-cutting decisions; chairs the Architecture Review Board (ARB). | this doc §I.37 |
| **Task** | A unit of work tracked in an issue; advances through the Full Task Lifecycle (§B.4). | this doc |
| **RFC** | "Request for Comments"; the artifact for large changes. Has its own workflow (§C.12). Mandatory triggers in §C.14. | `08` §1.3; this doc |
| **ADR** | Architecture Decision Record; records a decision. Template & triggers canonical in `17` §J.33. | `17` §J.33; `08` §1.3 |
| **PR** | Pull Request; the unit of review and merge. Rules in §D.17. | this doc |
| **Hotfix** | An emergency change bypassing the normal lifecycle; procedure in §E.23. | this doc |
| **RC** | Release Candidate; a tagged build entering release validation (§E.20). | this doc |
| **DoR** | Definition of Ready — criteria a task MUST meet before work starts (§F.26). | this doc |
| **DoD** | Definition of Done — criteria a task MUST meet to be closed (§F.27). | this doc |
| **Merge gate** | The set of automated checks that MUST pass before merge (canonical set: `17` §L.14). | `17` §L.14 |
| **Release-ready** | The 10-criteria definition; canonical in `08_PLATFORM_GOVERNANCE.md §6.3`. | `08` §6.3 |
| **Deprecation window** | The interval during which a deprecated item still works; rules in §C.13. | this doc |
| **SemVer** | `MAJOR.MINOR.PATCH`; code-level breaking rules in `17` §C.12. | `17` §C.12 |
| **MSRV** | Minimum Supported Rust Version; policy in §E.21 / `17` §J.30. | this doc; `17` §J.30 |
| **ARB** | Architecture Review Board; the body that approves RFCs/ADRs (§I.37). | this doc |
| **Sev1–Sev4** | Incident severity levels; definitions canonical in `14_SECURITY.md §17`. | `14` §17 |
| **Stable / Experimental** | Publication tiers; a feature is Stable only when `08` §6.3 release-ready criteria all pass. | `08` §6.3 |
| **Trunk** | The single long-lived integration branch (§D.15). | this doc |

```
Origin: Existing (linked) + New (authored roles/terms)
Applies to: All
Enforcement: Policy
```

---

## A.3 Development Philosophy

These principles govern process decisions. They are *process principles*, not code principles (those are in `17` §A.1).

- **Long-term Maintainability over Short-term Velocity.** A change that speeds today's delivery but degrades the codebase next quarter MUST NOT be accepted.
- **Backward Compatibility First.** Public contracts (esp. the Plugin SDK) MUST NOT break without a deprecation cycle (§C.9, §C.13). This sits above Velocity in §0.1.
- **Incremental Evolution.** Large changes MUST land as a sequence of small, independently reviewable, individually correct PRs (RULE-007 / single-logical-change).
- **Architecture Before Features.** A feature touching a layer boundary MUST obtain architecture validation (§B.5) before implementation begins.
- **Security First.** The §0.1 priority puts Security Policy above every other concern; security holds veto (§G.33).
- **Performance Budgets Mandatory.** A change MUST NOT regress a `15` §3 budget row without performance review (§G.34).
- **Documentation-Driven Development.** A change to a public surface MUST update affected docs in the same PR (implements `08` §1.3 doc-co-update rule).
- **Test Before Merge.** A change MUST meet the merge gate (`17` §L.14); untested code does not merge.

```
Origin: Existing + Derived
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3)
Source: docs/08_PLATFORM_GOVERNANCE.md#63-definition-of-release-ready (§6.3)
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (Appendix L.14)
Derived from: 08 §1.3 (architecture-before-features, doc-co-update); 14 §17 (security veto)
Applies to: All
Enforcement: Policy + Manual (Review)
```

---

# B. Development Lifecycle

## B.4 Full Task Lifecycle

Every task advances through these states. Transitions are gated; backward transitions are allowed only with a stated reason.

```mermaid
flowchart LR
    Idea([Idea]) --> Issue[Issue: New]
    Issue -->|triaged| Triaged[Triaged]
    Triaged -->|DoR met| Ready[Ready]
    Ready -->|assigned| InProgress[In Progress]
    InProgress -->|PR opened| InReview[In Review]
    InReview -->|needs rework| InProgress
    InReview -->|approved + merge gate green| Merged[Merged]
    Merged -->|release validation| Testing[Release Validation]
    Testing -->|passes DoD| Done[Done]
    Testing -->|regression found| InReview
    Done -->|released & observed| Closed[Closed]
    Ready -.->|large change| RFC
    RFC[RFC → ADR] --> Ready
```

State definitions and owners:

| State | Means | Owner | Exit gate |
|-------|-------|-------|-----------|
| Idea | Informal proposal | anyone | becomes an `Issue: New` |
| New | Issue filed, not yet triaged | Contributor | triaged by Maintainer |
| Triaged | Severity/area assigned | Maintainer | DoR (§F.26) |
| Ready | DoR satisfied | Maintainer | assignment |
| In Progress | Under implementation | Contributor | PR opened (§D.17) |
| In Review | PR open | Reviewers (§D.18) | approval + merge gate |
| Merged | On trunk | — | enters a release cohort |
| Release Validation | On an RC; under validation | Release Team | DoD (§F.27) |
| Done | DoD satisfied | Release Manager | observation period |
| Closed | Released; no further action | Release Manager | — |

```
Origin: New Process
Introduced by: this document
Applies to: All
Enforcement: Manual (issue-board hygiene) + Policy
Time budget: state SLAs in §F.29
```

---

## B.5 Feature Development Process

```mermaid
flowchart LR
    Req[Requirement] --> Design[Design]
    Design --> ArchVal{Architecture<br/>Validation}
    ArchVal -->|boundary touched| RFC1[RFC + ADR]
    ArchVal -->|no boundary change| Impl
    RFC1 --> Impl[Implementation]
    Impl --> Tests[Tests]
    Tests --> Docs[Documentation]
    Docs --> Review[Review]
    Review -->|approved| Merge[Merge]
    Merge --> Release[Release]
```

1. **Requirement** — captured as an issue; linked to `01_PRODUCT_BIBLE.md` FR id where applicable.
2. **Design** — the contributor drafts the approach; interface changes sketched.
3. **Architecture Validation** — a Maintainer/Architect decides whether the change touches a layer boundary, a Public API, the Plugin SDK, or a `14`/`15` budget. If yes → RFC (§C.12). If no → proceed.
4. **Implementation** — code conforms to `17`; commits follow §D.16.
5. **Tests** — per `16` strategy and §G.30 workflow; error paths covered.
6. **Documentation** — affected docs updated **in the same PR** (`08` §1.3 doc-co-update).
7. **Review** — §D.18; security/performance review if triggered (§G.33/§G.34).
8. **Merge** — merge gate green (`17` §L.14).
9. **Release** — enters the next release cohort per §E.20; Stable only when `08` §6.3 release-ready.

```
Origin: New Process (extends 08 §1.3 controlled evolution)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3)
Source: docs/08_PLATFORM_GOVERNANCE.md#63-definition-of-release-ready (§6.3)
Derived from: 08 §1.3 (architecture-before-features, doc-co-update)
Applies to: Contributors, Maintainers, Architects
Enforcement: Manual (Review) + Automatic (CI doc-link check per 08 §1.3)
```

---

## B.6 Bug Fix Process

```mermaid
flowchart LR
    Bug[Bug Report] --> Repro{Reproduced?}
    Repro -->|no| NeedInfo[Need Info]
    NeedInfo --> Repro
    Repro -->|yes| RCA[Root Cause Analysis]
    RCA --> Sev{Severity?}
    Sev -->|Sev1/Sev2| Hotfix[Hotfix Path §E.23]
    Sev -->|Sev3/Sev4| Normal[Normal PR Path]
    Hotfix --> Fix
    Normal --> Fix[Fix]
    Fix --> RegTests[Regression Tests]
    RegTests --> Review[Review]
    Review --> Merge[Merge]
    Merge --> Backport?{Backport?}
    Backport? -->|yes| Backport[Backport to affected release branches]
    Backport? -->|no| Release[Release]
    Backport --> Release
```

- A bug fix MUST add a **regression test** that fails before the fix and passes after (prevents recurrence).
- Severity is assigned per `14_SECURITY.md §17` definitions (Sev1–Sev4). Security bugs follow §E.23 / §G.33.
- A fix on trunk that also applies to a released branch MUST be backported (§D.15 tagging/cherry-pick).

```
Origin: New Process
Source: docs/14_SECURITY.md#17-incident-response (§17 severity)
Source: docs/16_TESTING.md (regression-test expectation)
Applies to: All
Enforcement: Manual (Review) + Automatic (CI: regression test must exist)
```

---

## B.7 Refactoring Rules

### 7.1 When allowed
- A refactor is allowed when it (a) preserves public behavior, (b) preserves the public API, (c) keeps all existing tests green, and (d) demonstrably improves readability, removes duplication, or reduces complexity below a `17` §I.29 threshold.

### 7.2 When forbidden
- MUST NOT refactor during a feature freeze (§E.20).
- MUST NOT refactor unrelated code in a feature/bug PR — "drive-by refactoring" is forbidden (DEV-ANTI-009). Open a separate PR.
- MUST NOT refactor code that is the subject of an open, conflicting PR.

### 7.3 Mandatory guarantees
- A refactor PR MUST be **pure**: no behavior change, no API change, no test-semantics change. If behavior must change, that is a different PR.
- A refactor PR MUST cite the metric it improves (e.g. complexity 22 → 14) or the duplication it removes, in the PR description.

### 7.4 Process
- Refactor PRs follow §D.17/§D.18 like any PR. Large refactors (> ~300 LOC or cross-module) require an Architect's sign-off and SHOULD be sequenced as small steps (Incremental Evolution, §A.3).

```
Origin: New Process
Derived from: 17 §I.29 (metrics); RULE-007 single-logical-change
Applies to: All
Enforcement: Manual (Review)
```

---

# C. Evolution & Change Management

## C.8 Architecture Evolution

> Architecture is defined in `02_ARCHITECTURE.md`. This section defines the **process of changing it**, not the architecture itself (RULE-003 / AUDIT-003).

### 8.1 Change of architecture MUST go through RFC + ADR
`08_PLATFORM_GOVERNANCE.md §1.3 (Controlled evolution)` mandates that changing a public format, SDK, Operation semantics, or cross-document contract requires an **RFC** with nine required parts (problem; trace to Vision/FR; alternatives; threat model; migration; reversibility; performance profile; test plan; documentation diff), the decision recorded as an **ADR**, and release blocked until all affected sources of truth are updated and the automated link/ID check passes. This guide adopts that rule unchanged and assigns process owners:

- **Propose** — Contributor drafts the RFC.
- **Discuss** — the ARB (§I.37) opens a discussion window (time budget §0.5 / §C.12).
- **Approve** — the ARB accepts, rejects, or requests revision; acceptance is recorded as an ADR per `17` §J.33 template.
- **Implement** — only after ADR `Accepted`.
- **Verify** — the release gate confirms doc-co-update and link/ID checks (`08` §1.3).

### 8.2 Security carve-out (no silent weakening)
A critical security fix MAY temporarily disable a dangerous capability or Plugin, but MUST NOT silently change user data; an ADR + migration/incident note is mandatory afterward (`08` §1.3; `14` §18 SEC-LAW-041). The fast path is §E.23; the ADR follows within the time budget stated there.

```
Origin: Existing Process (08 §1.3 is canonical) + Derived (process owners)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3)
Source: docs/14_SECURITY.md#18-security-governance (§18; SEC-LAW-041, SEC-LAW-050)
Source: docs/17_CODE_STANDARDS.md (§J.33 ADR template/triggers)
Derived from: 08 §1.3 (RFC 9 parts + ADR + doc-co-update + link/ID check)
Applies to: Architects, Tech Lead, Contributors
Enforcement: Policy + Automatic (CI link/ID check per 08 §1.3)
Time budget: RFC Decision < 2 weeks (RULE-005)
```

---

## C.9 API Evolution

> The *code-level* rules for what is a breaking change are canonical in `17` §C.12. This section defines the **process** for evolving an API.

### 9.1 Process for a planned API change
1. Open an RFC if the change touches the Plugin SDK or a cross-layer contract (§C.14 decision matrix).
2. Add the new API in a MINOR release; mark the old one `#[deprecated(...)]` per `17` §C.12.3.
3. Publish a **Migration Guide** section in the crate's CHANGELOG and, for the Plugin SDK, in `08_PLUGIN_SDK.md`.
4. Keep both old and new working through the deprecation window (§C.13).
5. Remove the old API only at the end of the window, in a MAJOR (Plugin SDK) or per-cycle (internal) release.

### 9.2 Compatibility window
Plugin SDK: current + previous major supported concurrently (`02` §37). Internal public APIs: N → N+1. Full deprecation lifecycle in §C.13.

```
Origin: Existing + Derived
Source: docs/02_ARCHITECTURE.md#extension-architecture (§37 SDK versioning)
Source: docs/17_CODE_STANDARDS.md#c12-semantic-versioning-for-code (§C.12 breaking rules)
Derived from: 02 §37 (compatibility window); 17 §C.12 (deprecation code rules)
Applies to: Maintainers, Architects
Enforcement: Automatic (cargo-semver-checks) + Manual (Review) + Policy (migration guide)
```

---

## C.10 Plugin SDK Compatibility

> SDK **contracts** are in `08_PLUGIN_SDK.md`; **code-level** breaking rules in `17` §C.12. This section defines the **process** for keeping the SDK compatible.

### 10.1 Compatibility matrix
Each SDK release MUST publish a compatibility matrix mapping SDK major version ↔ supported Plugin Engine version ↔ minimum Host version. The matrix lives in `08_PLUGIN_SDK.md`; this guide requires its existence and currency as a release gate (§E.22).

### 10.2 Capability evolution
Adding a new capability token is additive (MINOR); removing or renaming one is breaking and follows §C.9. Per-call, non-cached enforcement of capability checks is a code rule (`17` §L.11; `14` SEC-LAW-012) — the *process* rule here is: any capability change requires a Security Review (§G.33).

### 10.3 Plugin migration guide
A breaking SDK release MUST ship a migration guide covering: removed/renamed APIs, capability changes, and the conformance-test delta. The conformance tests live under `plugin-sdk/conformance-tests/` (`17` §I.27).

```
Origin: Existing + Derived
Source: docs/08_PLUGIN_SDK.md (contracts; PLG-LAW-018, PLG-INVARIANT-033/040)
Source: docs/02_ARCHITECTURE.md#extension-architecture (§37)
Source: docs/14_SECURITY.md (capability model §8.2; SEC-LAW-012)
Source: docs/17_CODE_STANDARDS.md#c12-semantic-versioning-for-code (§C.12), #l11-security-coding-cluster (§L.11)
Derived from: 02 §37; 08_PLG invariants; 14 §8.2
Applies to: Maintainers (Plugin SDK), Security Reviewers
Enforcement: Automatic (conformance tests in CI) + Manual (Review)
```

---

## C.11 ADR Workflow

> The ADR **template, mandatory triggers, and lifecycle** are canonical in `17` §J.33. This section defines how ADRs fit the task lifecycle and who acts at each step (non-duplicating).

```mermaid
flowchart LR
    T[Trigger per 17 §J.33] --> D[Draft ADR<br/>17 template]
    D --> P[Proposed]
    P --> ARB{ARB review}
    ARB -->|revise| D
    ARB -->|accept| A[Accepted]
    A --> I[Implement]
    I --> S[Superseded by ADR-NNN<br/>if replaced]
    A -.->|obsolete| Dep[Deprecated]
```

- **When to create** — the trigger list is `17` §J.33.1 (public API change, new `unsafe`, non-trivial dep, security decision, feature stabilization/deprecation, architectural-constraint waiver).
- **Numbering / template / lifecycle** — `17` §J.33.2/§J.33.3.
- **Approval** — ADRs are approved by the ARB (§I.37); security-relevant ADRs additionally require the Security Reviewer (§G.33).
- **Storage** — `docs/20_ADR/ADR-NNN.md` once that directory exists; until then, inline RFC-ADR notes per `14` §10.1 convention are acceptable (`17` §J.33 note).

```
Origin: Existing (17 §J.33 canonical) + Derived (workflow fit)
Source: docs/17_CODE_STANDARDS.md#j33-adr-integration (§J.33)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 ADR requirement)
Source: docs/14_SECURITY.md (§10.1 RFC-ADR style; SEC-ASM-011 etc. "Requires ADR")
Applies to: Architects, Tech Lead, Contributors
Enforcement: Manual (Review blocks PRs missing a required ADR) + Policy
Time budget: ADR review ≤ RFC window (< 2 weeks)
```

---

## C.12 RFC Workflow

> The **nine required RFC parts** and the rule that an RFC is mandatory for SDK/format/Operation-semantics/cross-doc-contract changes are canonical in `08_PLATFORM_GOVERNANCE.md §1.3`. This section defines the **workflow states and owners**.

```mermaid
flowchart LR
    Dr[Draft] --> Disc[Discussion<br/>open to all]
    Disc --> Rev[Revision]
    Rev --> Disc
    Disc --> ARB{ARB}
    ARB -->|accept| Ap[Approval → ADR]
    ARB -->|reject| Rej[Rejected<br/>archived]
    Ap --> Imp[Implementation]
    Imp --> Comp[Completed<br/>ADR linked, feature shipped]
```

- **Draft** — author writes the RFC with the nine `08` §1.3 parts.
- **Discussion** — open comment window; SHOULD be at least 5 business days for non-urgent RFCs.
- **Revision** — author incorporates feedback; discussion re-opens on material revision.
- **Approval** — ARB decision; recorded as an ADR (§C.11). Lazy consensus MAY be used for low-controversy RFCs; a formal vote is taken on request of any Architect.
- **Implementation** — only after Approval.
- **Completed** — feature shipped; the ADR's "Compliance" field links the CI check that verifies adherence (§K of `17`).

### 12.1 When RFC is mandatory
Any of: Plugin SDK breaking change; change to a public format or Operation semantics; change to a cross-document contract; new cryptography, sandbox-architecture change, audit-schema change, or capability-catalog addition (`14` §18 SEC-LAW-050; `08` §1.3). See §C.14 for the full decision matrix.

```
Origin: Existing (08 §1.3 RFC rule canonical) + Derived (workflow)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3)
Source: docs/14_SECURITY.md#18-security-governance (§18 SEC-LAW-050)
Applies to: All
Enforcement: Policy + Manual (Review)
Time budget: RFC Decision < 2 weeks (RULE-005)
```

---

## C.13 Deprecation Policy

> Code-level deprecation *annotation* rules are in `17` §C.12.3. This section defines the **communication lifecycle**.

```mermaid
flowchart LR
    A[Active] -->|annotated #[deprecated], release N| D[Deprecated]
    D -->|window elapses, migration guide published| L[Legacy<br/>warning-only, no fix]
    L -->|removed in MAJOR / N+1| R[Removed]
```

- **Active** — the item is current.
- **Deprecated** — annotated `#[deprecated(since, note)]` (`17` §C.12.3); the deprecation warning surfaces to plugin authors at load time (`02` §37). Migration guide published.
- **Legacy** — still functional; no new features; bug fixes only if security-relevant. The item appears in a "Legacy" section of the docs.
- **Removed** — deleted in a MAJOR (Plugin SDK) or per-cycle (internal) release at the end of the window.

### 13.1 Communication timeline (introduced here)
- **At deprecation** (release N): CHANGELOG entry, in-tool deprecation warning, migration guide.
- **Mid-window** (release N+1 for internal / next minor for SDK): reminder in release notes; the warning verbosity increases.
- **At removal** (release N+2 for SDK / N+1 for internal): CHANGELOG "Breaking" entry; the migration guide is moved to a "Past Migrations" section.

```
Origin: Existing + New (communication timeline)
Source: docs/02_ARCHITECTURE.md#extension-architecture (§37 window)
Source: docs/17_CODE_STANDARDS.md#c123-deprecation-cycle (§C.12.3 annotation rules)
Introduced by: this document (the Active→Deprecated→Legacy→Removed communication timeline)
Applies to: Maintainers, Release Team
Enforcement: Policy + Automatic (compiler emits #[deprecated] warning) + Manual (Review)
Time budget: SDK window N→N+2; internal N→N+1
```

---

## C.14 Decision Matrix — when to use which artifact (AUDIT-014)

| Change kind | Issue | PR | ADR | RFC | Hotfix |
|-------------|:----:|:--:|:---:|:---:|:------:|
| Routine bug fix, no API/contract change | ✔ | ✔ | — | — | — |
| Small feature inside one module, no boundary change | ✔ | ✔ | — | — | — |
| Feature touching a layer boundary / Public API | ✔ | ✔ | ✔ | ✔ (if cross-doc) | — |
| Plugin SDK breaking change | ✔ | ✔ | ✔ | ✔ | — |
| Public format / Operation semantics change | ✔ | ✔ | ✔ | ✔ | — |
| New `unsafe`, new crypto, sandbox/audit-schema change | ✔ | ✔ | ✔ | ✔ | — |
| Non-trivial dependency addition (§H.35) | ✔ | ✔ | ✔ | — | — |
| Refactor (pure, behavior-preserving) | ✔ | ✔ | (sign-off only) | — | — |
| Feature stabilization / deprecation | ✔ | ✔ | ✔ | — | — |
| Architectural-constraint waiver | ✔ | — | ✔ | ✔ | — |
| **Sev1/Sev2 security/correctness incident** | ✔ | ✔ | ✔ (after) | — | **✔** (§E.23) |

Rules:
- An **Issue** is always present (even for a hotfix, retroactively).
- A **PR** is always present for any code change (hotfixes merge via §E.23 fast-path but still merge).
- An **ADR** is required whenever `17` §J.33.1 triggers fire.
- An **RFC** is required whenever `08` §1.3 / `14` §18 triggers fire (§C.12.1).
- A **Hotfix** bypasses RFC discussion but still requires an after-the-fact ADR (`08` §1.3; §E.23).

```
Origin: Derived
Derived from: 17 §J.33.1 (ADR triggers) + 08 §1.3 + 14 §18 (RFC triggers) + §E.23 (hotfix)
Applies to: All
Enforcement: Manual (Review) + Policy
```

---

# D. Development Workflow

## D.15 Branch Strategy

### 15.1 Model — Trunk-Based Development
DataForge uses **Trunk-Based Development**. There is a single long-lived integration branch (`main`, the "trunk"). All other branches are short-lived feature/fix/hotfix branches. (GitFlow is not used.)

Rationale: smaller merges, faster integration, fewer long-lived divergence, simpler release backports.

### 15.2 Branch naming
- Feature: `feat/<scope>-<short-desc>` (e.g. `feat/viewer-hex-render`).
- Bug fix: `fix/<scope>-<short-desc>`.
- Refactor: `refactor/<scope>-<short-desc>`.
- Hotfix: `hotfix/<sev>-<short-desc>` (e.g. `hotfix/sev1-capability-bypass`).
- Release: `release/<version>` (the RC branch, §E.20).
- Scope MUST match a crate/subsystem name.

### 15.3 Merge strategy
- Default: **squash-and-merge** to keep trunk history linear and one commit per PR (aligns with §D.16 Conventional Commits).
- A multi-commit PR that reviewers need to see in detail MAY use a regular merge; the PR title MUST be a valid Conventional Commit.

### 15.4 Tagging rules
- Tags follow `v<MAJOR.MINOR.PATCH>` for releases and `v<MAJOR.MINOR.PATCH>-rc.N` for release candidates (§E.20).
- A release tag MUST point at a commit that passed the full §E.22 release checklist.

### 15.5 Release branches
- A release branch `release/<version>` is created at RC freeze (§E.20) for every minor/major release.
- Bug fixes on trunk that apply to a released version are cherry-picked to the relevant `release/*` branch (§B.6).
- A release branch is retired when it falls outside the support window (§C.9).

```
Origin: New Process
Introduced by: this document
Applies to: All
Enforcement: Policy + Automatic (CI branch-name lint)
```

---

## D.16 Commit Convention

### 16.1 Conventional Commits
Every squash-merged PR title (and, for non-squashed merges, every commit on trunk) MUST follow Conventional Commits:

```
<type>(<scope>): <imperative summary>

[optional body]

[optional footer(s)]
```

- **type** — MUST be one of: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`, `revert`, `security`.
- **scope** — MUST be a crate/subsystem name (matches §D.15.2).
- **summary** — imperative mood, ≤ 72 chars, no trailing period.
- **breaking change** — append `!` after type/scope (e.g. `feat(plugin-sdk)!: ...`) and/or add a `BREAKING CHANGE:` footer. A breaking commit MUST reference the ADR/RFC that authorized it.
- **security** — the `security` type is DataForge-specific and MUST trigger the §G.33 review path.

### 16.2 PR = one logical change
A PR MUST address one concern (RULE-007). Mixed-concern PRs MUST be split.

```
Origin: New Process (Conventional Commits spec + DataForge `security` type)
Source: Conventional Commits 1.0.0
Introduced by: this document (scope rule, `security` type)
Applies to: All
Enforcement: Automatic (commitlint / CI PR-title check) + Manual (Review)
```

---

## D.17 Pull Request Rules

A PR MUST contain:

1. **Description** — what changes and why; links the Issue.
2. **Motivation** — the problem; trace to `01_PRODUCT_BIBLE.md` FR / `14` requirement / `15` budget where applicable.
3. **Change summary** — bulleted, reviewer-oriented.
4. **Tests** — which tests were added/changed and how they cover the change (per `16` / §G.30).
5. **Risks** — known risks; security/perf implications (trigger §G.33/§G.34 if relevant).
6. **Migration notes** — for any public-surface change (§C.9); "None" is a valid value.
7. **Doc updates** — list of docs touched in this PR (`08` §1.3 doc-co-update).
8. **Checklist ticked** — the §J.39 Development Checklist (≥40 items) MUST be completed by the author.

### 17.1 PR size limits
- A PR SHOULD be **< 400 changed LOC** (excluding generated code and tests).
- A PR MUST be **< 1000 changed LOC** unless an Architect grants an exception in the PR description with a stated reason.
- Review-file count SHOULD be < 10; beyond that, split the PR.

```
Origin: New Process + Existing (doc-co-update from 08 §1.3)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 doc-co-update)
Source: docs/17_CODE_STANDARDS.md#l13-code-review-checklist (Appendix L.13 review checklist)
Introduced by: this document (PR contents, size limits)
Applies to: Contributors, Reviewers
Enforcement: Manual (Review) + Automatic (CI: PR-size lint, doc-link check)
Time budget: first review < 24 business hours (RULE-005)
```

---

## D.18 Code Review Process

> The **review checklist** (what to check) is canonical in `17` Appendix L.13. This section defines **who reviews, in what order, and in what time** (RULE-003 / AUDIT-003).

```mermaid
sequenceDiagram
    participant A as Author
    participant R as Reviewer (Maintainer)
    participant AR as Architecture Reviewer
    participant SR as Security Reviewer
    participant CI as Merge Gate
    A->>R: Open PR + self-review
    R->>A: Review comments (≤ 24bh)
    A->>R: Address
    R->>AR: Route if boundary/API touched
    AR->>A: Architecture sign-off
    R->>SR: Route if security trigger (§G.33)
    SR->>A: Security sign-off
    R->>CI: Approve
    CI-->>R: Merge gate green (17 §L.14)
    R->>R: Squash-merge
```

### 18.1 Roles in review
- **Author** — opens the PR, self-reviews first, addresses comments, MUST NOT self-merge.
- **Reviewer (Maintainer)** — at least one Maintainer of the touched subsystem; checks the `17` L.13 checklist; drives the SLA.
- **Architecture Reviewer (Architect)** — required when a layer boundary / Public API / architectural constraint is touched (§C.14).
- **Security Reviewer** — required when a §G.33 trigger fires (new `unsafe`, capability/audit/secrets change, new dep, security type commit).
- **Performance Reviewer** — required when a §G.34 trigger fires (hot path, large-data path, budget-affecting change).

### 18.2 Approval rules
- A PR MUST have at least one Maintainer approval (other than the author).
- Two approvals are REQUIRED for: Plugin SDK changes, `unsafe` additions, and any PR with a `BREAKING CHANGE` footer.
- The merge gate (`17` §L.14) MUST be green at merge time; a stale-green gate MUST be re-run.

### 18.3 Time budgets (RULE-005)
- First review: **< 24 business hours** after PR open.
- Re-review after author addresses comments: **< 24 business hours**.
- A PR open > 10 business days MUST be either merged, explicitly blocked with a reason, or closed.

```
Origin: New Process (extends 17 L.13 checklist)
Source: docs/17_CODE_STANDARDS.md#l13-code-review-checklist (Appendix L.13)
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (Appendix L.14 merge gate)
Source: docs/14_SECURITY.md (review triggers §17/§18)
Derived from: 17 L.13/L.14; 14 §17/§18
Applies to: Contributors, Maintainers, Architects, Security/Performance Reviewers
Enforcement: Manual (Review) + Automatic (CI merge gate) + Policy (SLAs)
Time budget: first review < 24 business hours; re-review < 24 business hours
```

---

## D.19 CI/CD Workflow

> The **gate set** is canonical in `17` §L.14; the **toolchain matrix / MSRV** in `17` §J.30. This section defines the **sequencing**.

```mermaid
flowchart LR
    Push[Push / PR open] --> Fmt[rustfmt --check]
    Fmt --> Build[cargo build --release]
    Build --> Clippy[clippy -D warnings]
    Clippy --> Test[cargo test + --doc]
    Test --> Cov[cargo-llvm-cov gate]
    Cov --> Audit[cargo-audit / cargo-deny]
    Audit --> Geiger[cargo-geiger on unsafe]
    Geiger --> Doc[cargo doc --no-deps]
    Doc --> Semver[cargo-semver-checks SDK]
    Semver --> Review{Manual Review §D.18}
    Review --> Merge[Merge to trunk]
    Merge --> Nightly[Nightly: integration bench miri udeps]
```

- **On every PR push** — the §17 L.14 PR gates run; a failing gate blocks merge.
- **On merge to trunk** — the full gate re-runs; trunk MUST stay green at all times. A merge that breaks trunk MUST be reverted within the **Sev2** time target (§E.23 / §F.29).
- **Nightly** — the §17 L.14 nightly gates (integration tests, `cargo bench`, `cargo +nightly miri test`, `cargo-llvm-cov --html`, `cargo-udeps`).
- **Doc-link/ID check** — runs on every PR (implements `08` §1.3 "automated check of links/IDs").

```
Origin: Existing (17 §L.14 gate set canonical) + Derived (sequencing)
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (Appendix L.14)
Source: docs/17_CODE_STANDARDS.md#j30-ci-integration (§J.30 matrix/MSRV)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 link/ID check)
Applies to: All
Enforcement: Automatic (CI)
```

---

# E. Release & Operations

## E.20 Release Process

```mermaid
flowchart LR
    Fr[Freeze] --> RC[Release Candidate<br/>tag vX.Y.Z-rc.N]
    RC --> Val[Release Validation<br/>§E.22 checklist]
    Val -->|fail| Fix[Fix on release branch<br/>→ rc.N+1]
    Fix --> Val
    Val -->|pass| Rel[Release<br/>tag vX.Y.Z]
    Rel --> CL[Changelog]
    CL --> Ann[Announce]
    Ann --> Obs[Observe<br/>telemetry + incident-ready]
```

1. **Freeze** — at the planned date, the Release Manager cuts `release/<version>` from trunk and announces freeze. No new features merge to the release branch; only fixes.
2. **RC** — tag `vX.Y.Z-rc.N`; publish the RC artifact with provenance (`14` §16 supply-chain gate).
3. **Validation** — run the §E.22 Release Checklist (≥30 items) and the `08` §6.3 release-ready criteria.
4. **Release** — on validation pass, tag `vX.Y.Z`; publish signed artifacts (Ed25519, `14` §10.1) and SBOM (`08` §5.2).
5. **Changelog** — generated from Conventional Commits (§D.16) plus manual entries for migration notes.
6. **Announce** — release notes published; for a breaking SDK release, the migration guide (§C.9/§C.10) is linked.
7. **Observe** — telemetry (`15` §13) and incident-readiness (§E.23) for the post-release window.

```
Origin: Existing + New (sequencing)
Source: docs/08_PLATFORM_GOVERNANCE.md#52-supply-chain-and-updates (§5.2 release gate: SBOM, signed provenance, reproducible build, conformance/security tests, rollback/migration test)
Source: docs/08_PLATFORM_GOVERNANCE.md#63-definition-of-release-ready (§6.3)
Source: docs/14_SECURITY.md#16-supply-chain-security (§16), #101-algorithm-selection-rfc-adr-style (Ed25519)
Introduced by: this document (Freeze→RC→Validation→Release→Tag→Changelog→Announce sequence)
Applies to: Release Team, Maintainers
Enforcement: Policy + Automatic (release-checklist CI job; signing CI step)
Time budget: patch < 1 week; minor < 1 month; major < 3 months (RULE-005)
```

---

## E.21 Versioning Policy

- **SemVer** `MAJOR.MINOR.PATCH`; what counts as breaking is `17` §C.12.
- **MSRV** — declared per crate; bumped only in a MINOR, never a PATCH; tested by the CI MSRV job (`17` §J.30).
- **Rust Edition** — migration policy is `17` §J.34; a migration is its own release-cohort and MUST NOT be bundled with unrelated changes.
- **Deprecation window** — §C.13.

```
Origin: Existing (links)
Source: docs/17_CODE_STANDARDS.md#c12-semantic-versioning-for-code (§C.12)
Source: docs/17_CODE_STANDARDS.md#j30-ci-integration (§J.30 MSRV)
Source: docs/17_CODE_STANDARDS.md#j34-rust-edition-migration-policy (§J.34)
Applies to: Release Team
Enforcement: Automatic (cargo-semver-checks, MSRV CI job)
```

---

## E.22 Release Checklist (≥30 items — AUDIT-007)

> A release MUST NOT ship until every item is ✔. Items marked `(08 §6.3)` are the canonical release-ready criteria; items marked `(17)` reference the code-standard gate; the rest are introduced here.

**Documentation**
1. Affected `/docs` updated and link/ID check passes `(08 §1.3)`.
2. CHANGELOG generated and human-reviewed.
3. Migration guide present for any public-surface change.
4. Plugin SDK compatibility matrix current `(§C.10)`.
5. ADRs for all decisions in this release are `Accepted`.
6. Deprecation annotations added to items entering the window `(17 §C.12.3)`.

**Tests & Quality**
7. Full PR gate green on the release tag `(17 §L.14)`.
8. Unit + integration tests pass on all supported platforms.
9. Coverage delta ≥ 0% vs previous release `(16 §5.2)`.
10. Conformance tests pass (Plugin SDK) `(17 §I.27)`.
11. Property-based tests green on critical algorithms.
12. Regression tests for every fixed bug exist `(§B.6)`.
13. Nightly gate green the night before release `(17 §L.14)`.
14. No `unsafe` added without Security Review `(17 §D.16)`.

**Benchmarks & Performance**
15. No `15` §3 budget regression beyond threshold.
16. `cargo bench` reports within baseline (`15` IMPLICIT-BUDGET-006).
17. Large-file tiers re-verified `(15 §8/§9)`.
18. Telemetry overhead < 1% `(15 PERF-GOAL-005)`.

**Compatibility & Migration**
19. SemVer correctness verified by `cargo-semver-checks`.
20. MSRV job passes at the declared `rust-version`.
21. Rollback/migration test passes `(08 §5.2)`.
22. Deprecation window respected for removals `(§C.13)`.
23. Backward-compat shim present where required.

**Security**
24. `cargo-audit` clean.
25. `cargo-deny` license/ban check clean.
26. Supply-chain gate satisfied: SBOM, signed provenance, reproducible build `(08 §5.2)`.
27. Threat model reviewed if attack surface changed `(08 §6.3)`.
28. Privacy/egress review complete `(08 §6.3)`.
29. Audit-log schema migrations idempotent `(14 SEC-ANTI-048)`.

**Release-readiness & Release**
30. `08` §6.3 release-ready criteria all satisfied (otherwise the feature is Experimental, not Stable).
31. Artifacts signed (Ed25519) and published with anti-rollback metadata `(14 §16)`.
32. Release notes + announcement drafted; hotfix team on-call `(§E.23)`.

```
Origin: Existing + New
Source: docs/08_PLATFORM_GOVERNANCE.md#63-definition-of-release-ready (§6.3 — items 30 etc.)
Source: docs/08_PLATFORM_GOVERNANCE.md#52-supply-chain-and-updates (§5.2 — items 26 etc.)
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (§L.14 — items 7/13/14)
Source: docs/14_SECURITY.md#16-supply-chain-security (§16 — items 24/25/26/31)
Source: docs/15_PERFORMANCE.md (items 15/16/17/18)
Source: docs/16_TESTING.md#5 (§5.2 — item 9)
Introduced by: this document (sequencing and the assembled 32-item list)
Applies to: Release Team
Enforcement: Manual (Release Manager sign-off) + Automatic (release-checklist CI job)
```

---

## E.23 Emergency Hotfix Procedure

```mermaid
flowchart LR
    Det[Detect<br/>Sev1/Sev2] --> Dec[Declare incident<br/>Incident Lead]
    Dec --> Cont[Contain<br/>disable Plugin/capability if needed<br/>08 §1.3 carve-out]
    Cont --> Fast[Hotfix branch<br/>minimal change]
    Fast --> FastReview[Expedited Review<br/>2 approvers + Security]
    FastReview --> FastCI[Subset CI gate<br/>fmt/clippy/test/audit]
    FastCI --> Dep[Deploy / patch release]
    Dep --> Post[Post-incident:<br/>RCA + ADR + incident note<br/>08 §1.3]
```

### 23.1 Scope
A hotfix is reserved for **Sev1** (confirmed RCE/escape in stable) and **Sev2** (privilege escalation / data-exfil vector) per `14` §17, and for release-blocker correctness bugs.

### 23.2 Time targets (RULE-005)
- **Detection → deploy: < 4 hours** for Sev1.
- Sev2: < 1 business day to patched release.
- Post-incident ADR + incident note: within **5 business days** of deploy (`08` §1.3; `14` §17 Sev1 row).

### 23.3 Process
1. **Declare** — an Incident Lead is named (on-call Release Manager or Tech Lead).
2. **Contain** — a dangerous Plugin/capability MAY be temporarily disabled under the `08` §1.3 / `14` SEC-LAW-041 carve-out ("no silent weakening" — MUST NOT silently change user data).
3. **Fix** — minimal change on a `hotfix/*` branch (§D.15).
4. **Review** — expedited but real: ≥2 approvals including Security; the `17` L.13 checklist still applies at the relevant subset.
5. **CI** — the PR gate (`17` §L.14) MUST still pass; the only allowable shortcut is deferring nightly-only jobs.
6. **Deploy** — patch release per §E.20 (compressed); signed artifacts + SBOM still required (`08` §5.2).
7. **Post-incident** — Root Cause Analysis, an ADR, and an incident note are mandatory (`08` §1.3). Sev1 triggers an immediate advisory (`14` §17).

### 23.4 Rollback linkage
If the hotfix itself misbehaves, follow §E.24 rollback.

```
Origin: Existing + New
Source: docs/14_SECURITY.md#17-incident-response (§17 Sev1–Sev4)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 no-silent-weakening + mandatory ADR)
Source: docs/14_SECURITY.md#18-security-governance (§18 SEC-LAW-041)
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (§L.14 PR gate)
Introduced by: this document (the hotfix workflow, Incident Lead role, time targets)
Note: formal IR playbook / disclosure timeline / CVE policy are pending SEC-ASM-011 ADR — see §0.5, GAP-H. The "immediate advisory" verb is the only currently-defined step (14 §17).
Applies to: Release Team, Security Reviewers, Tech Lead
Enforcement: Policy + Manual (Review) + Automatic (CI PR gate)
Time budget: Sev1 detection→deploy < 4h; post-incident ADR < 5 business days
```

---

## E.24 Rollback Procedure

### 24.1 When to roll back
A release is rolled back when it (a) introduces a Sev1/Sev2 regression not containable by §E.23, (b) corrupts user data, or (c) fails a `15` §3 budget by more than the release threshold and no quick fix exists.

### 24.2 How
- **Artifacts** — republish the previous signed release artifact; the anti-rollback policy (`14` SEC-LAW-029) applies to *forward* updates, not to a user-side return to a still-trusted prior version. The prior version's trust is per-artifact (`14` SEC-LAW-030, GOV-INVARIANT-006).
- **Documents/Storage** — Documents are never overwritten in place (`14` SEC-ANTI-013); rollback is a forward write of a recovery Snapshot, not an in-place overwrite. Recovery is governed by `12_PROJECT_SYSTEM.md` and `08` §4.
- **Communication** — a rollback is announced with the same channel as a release; the broken version is marked yanked.

### 24.3 Compatibility
A rollback MUST NOT strand data produced by the rolled-back version; migration/rollback testing is part of the release gate precisely to guarantee this (`08` §5.2).

```
Origin: Existing + Derived
Source: docs/14_SECURITY.md#16-supply-chain-security (§16 anti-rollback, per-artifact trust; SEC-LAW-029/030, GOV-INVARIANT-006)
Source: docs/14_SECURITY.md (SEC-ANTI-013 no in-place overwrite)
Source: docs/08_PLATFORM_GOVERNANCE.md#52-supply-chain-and-updates (§5.2 rollback/migration test)
Source: docs/12_PROJECT_SYSTEM.md (recovery)
Derived from: 14 §16; 08 §4/§5.2
Applies to: Release Team
Enforcement: Policy + Automatic (release-gate rollback test)
```

---

# F. Project Management

## F.25 Issue Lifecycle

States (per §B.4, specialized for issues):

```mermaid
flowchart LR
    N[New] --> Triaged[Triaged]
    Triaged --> Backlog[Backlog]
    Backlog --> Ready[Ready<br/>DoR §F.26]
    Ready --> IP[In Progress]
    IP --> IR[In Review]
    IR --> Test[Testing]
    Test --> Done[Done<br/>DoD §F.27]
    Done --> Closed[Closed]
```

- **New** — filed, unassigned.
- **Triaged** — severity & area assigned by a Maintainer; duplicates closed; linked to FR/`14`/`15` where relevant.
- **Backlog** — accepted, not yet scheduled.
- **Ready** — meets DoR (§F.26).
- **In Progress / In Review / Testing / Done / Closed** — per §B.4.

### 25.1 Owners per transition
| Transition | Owner |
|------------|-------|
| New → Triaged | Maintainer (area) |
| Triaged → Ready | Maintainer (DoR) |
| Ready → In Progress | Contributor (self-assign) |
| * → Closed | Release Manager / Maintainer |

```
Origin: New Process
Introduced by: this document
Applies to: All
Enforcement: Manual (issue-board) + Policy
```

---

## F.26 Definition of Ready (≥15 criteria — AUDIT-007)

A task MUST meet all of these before leaving `Backlog` for `Ready`:

1. Clear problem statement; traceable to `01_PRODUCT_BIBLE.md` FR, `14` requirement, or `15` budget.
2. Acceptance criteria stated, testable.
3. Affected subsystem(s)/crate(s) identified.
4. Layer-boundary / Public-API impact assessed (§B.5).
5. Security impact assessed (trigger §G.33 if relevant).
6. Performance impact assessed (trigger §G.34 if relevant).
7. Design sketch attached for non-trivial work.
8. RFC/ADR requirement decided (§C.14 decision matrix).
9. Dependencies on other tasks/issues identified.
10. Test plan sketched (per `16`).
11. Migration impact noted (if public surface).
12. Estimate (T-shirt size or days) provided.
13. Assignee or "unassigned" status explicit.
14. DoR itself is re-checked if scope later changes.
15. Linked Issue exists and is the canonical tracker (no orphan PRs).

```
Origin: New Process
Introduced by: this document
Applies to: Maintainers, Contributors
Enforcement: Manual (Review) + Policy (issue-template)
```

---

## F.27 Definition of Done (≥20 criteria — AUDIT-007)

A task is `Done` only when all of these hold. (Items that duplicate a canonical gate cite it rather than re-assert.)

1. Code conforms to `17` (style, naming, API design).
2. Public API documented with `# Examples`; examples compile (`17` §C.7).
3. Affected `/docs` updated in the same PR (`08` §1.3).
4. Unit tests added; error paths covered.
5. Integration tests added where the change crosses a boundary.
6. Regression test added for bug fixes (§B.6).
7. Property-based test added for critical algorithms (`16` §12).
8. Coverage delta ≥ 0% for the PR (`16` §5.2).
9. `cargo fmt --check`, `cargo clippy -D warnings` clean (`17` §L.14).
10. `cargo-audit`, `cargo-deny` clean (`17` §L.14).
11. `cargo-geiger` reviewed if `unsafe` touched; MIRI scheduled if applicable (`17` §D.16).
12. `cargo doc --no-deps` builds; intra-doc links resolve.
13. SemVer check passed; breaking change has ADR/RFC and deprecation path (`17` §C.12, §C.13).
14. Performance budget row not regressed; or Performance Review recorded (`15`, §G.34).
15. Security Review completed where triggered (§G.33).
16. Migration guide written for public-surface changes.
17. CHANGELOG entry present.
18. At least one Maintainer approval (two for SDK/`unsafe`/breaking — §D.18.2).
19. Merge gate green at merge (`17` §L.14).
20. Release-readiness classification (Stable vs Experimental) decided per `08` §6.3; an un-passed criterion means Experimental.
21. Post-merge follow-ups (e.g. backport, announcement) tracked as issues.

```
Origin: New Process (assembles 17/16/14/15/08 gates into a Done list)
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (§L.14), #l13-code-review-checklist (§L.13), #c12 (§C.12), #c7 (§C.7), #d16 (§D.16)
Source: docs/16_TESTING.md#5 (§5.2)
Source: docs/14_SECURITY.md (§16/§17/§18)
Source: docs/15_PERFORMANCE.md (§3 budgets)
Source: docs/08_PLATFORM_GOVERNANCE.md#63-definition-of-release-ready (§6.3)
Applies to: All
Enforcement: Manual (Review) + Automatic (CI merge gate)
```

---

## F.28 Roadmap Management

- The roadmap is a living document; the **Tech Lead** owns it.
- A roadmap change touching a `01_PRODUCT_BIBLE.md` FR MUST be reflected in the Bible (single source of truth, GOV-INVARIANT-001).
- The roadmap is **reviewed quarterly** and may be re-prioritized at each review; items in the current release cycle are frozen (§E.20).
- A roadmap item entering execution MUST pass DoR (§F.26).

```
Origin: New Process
Source: docs/08_PLATFORM_GOVERNANCE.md#7-governance-invariants (GOV-INVARIANT-001 single owner)
Introduced by: this document (roadmap cadence, owner)
Applies to: Tech Lead, Maintainers
Enforcement: Policy
```

---

## F.29 Development Metrics

| Metric | Definition | Target / cadence |
|--------|------------|------------------|
| **Lead Time** | Issue `Ready` → `Done`. | tracked; trend down |
| **Review Time** | PR open → first review; re-review cycle. | first review < 24 business hours (RULE-005) |
| **PR Cycle Time** | PR open → merge. | tracked |
| **Bug Rate** | post-release bugs / release. | trend down |
| **Regression Rate** | nightly/RC failures / week. | trend down |
| **Coverage** | line/branch (`16` §5.2). | ≥ 85% line / ≥ 80% branch; 100% on error/API paths |
| **Build Time** | `cargo build --release` p95. | tracked; alert on regression |
| **Release Frequency** | releases / month. | patch cadence < 1 week, minor < 1 month (RULE-005) |
| **DORA** | Deployment Frequency, Lead Time for Changes, Change Failure Rate, MTTR. | tracked as a set (DORA four-key) |
| **MTTR** | Sev1 detection → restore. | < 4 hours (RULE-005) |

Metrics are **observed**, not gamed; a metric used as a target without a quality gate distorts behavior (DEV-LAW). Metrics themselves MUST NOT contain raw user content (`15` PERF-ANTI-014).

```
Origin: New Process
Source: docs/16_TESTING.md#5 (§5.2 coverage)
Source: docs/15_PERFORMANCE.md#13 (§13 telemetry budget; PERF-ANTI-014)
Introduced by: this document (the metric set, DORA mapping, time targets)
Applies to: Tech Lead, Release Team
Enforcement: Automatic (CI/telemetry dashboards) + Policy
```

---

# G. Quality Assurance (Process)

## G.30 Testing Workflow

> The test **strategy** (what to test, coverage, data) is canonical in `16`; the **coding** of tests is `17` §I.27. This section defines the **workflow: which tests are mandatory before merge**.

| Test kind | Mandatory before merge? | Source |
|-----------|:-----------------------:|--------|
| Unit (`#[cfg(test)] mod tests`) | **MUST** | `16` §6.1; `17` §I.27 |
| Integration (real Storage over temp dir) | **MUST** if boundary crossed | `16` §6.2 |
| Contract / conformance (Plugin SDK) | **MUST** if SDK touched | `16` §6.4; `17` §I.27 |
| Regression | **MUST** for bug-fix PRs (§B.6) | `16`; this doc |
| Performance / benchmark | **MUST** if a `15` §3 budget row is touched (§G.34) | `16` §6.7; `15` §3 |
| Security / adversarial / fuzz | **MUST** if §G.33 trigger fires | `16` §6.9; `14` |
| Property-based | **SHOULD** for critical algorithms; **MUST** for round-trip invariants | `16` §12 |
| End-to-end | run nightly; not a PR blocker except for release-blocking features | `16` §6.6 |

```
Origin: Existing + Derived (workflow mapping onto 16)
Source: docs/16_TESTING.md (§5/§6/§12)
Source: docs/17_CODE_STANDARDS.md#i27-testing-coding-standards (§I.27)
Derived from: 16 strategy; 17 coding
Applies to: Contributors, Reviewers
Enforcement: Automatic (CI per 17 §L.14) + Manual (Review)
```

---

## G.31 Documentation Workflow

Documentation is updated **in the same PR** as the change it documents (`08` §1.3 doc-co-update).

| Change kind | Docs that MUST update | Owner |
|-------------|-----------------------|-------|
| Public API change | crate rustdoc; `17` (if standard-level); Plugin SDK → `08_PLUGIN_SDK.md` + migration guide | Author |
| Architecture change | `02_ARCHITECTURE.md`; ADR | Author + Architect |
| CLI / config change | user-facing docs; `12_PROJECT_SYSTEM.md` if project-config | Author |
| Plugin SDK change | `08_PLUGIN_SDK.md`; compatibility matrix (§C.10); conformance tests | SDK Maintainer |
| Security model change | `14_SECURITY.md`; ADR; advisory if relevant | Security Reviewer |
| Performance budget change | `15_PERFORMANCE.md`; ADR | Performance Reviewer |

The CI link/ID check (`08` §1.3) blocks merge if a referenced doc/section is missing or a cross-doc ID is dangling.

```
Origin: Existing
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 doc-co-update + link/ID check)
Source: docs/17_CODE_STANDARDS.md#i26-documentation-standards (§I.26)
Applies to: All
Enforcement: Automatic (CI link/ID check) + Manual (Review)
```

---

## G.32 Documentation Maintenance

### 32.1 When a doc is stale
A doc is **stale** when (a) it references a removed API, (b) it contradicts current code, or (c) its `Status`/date is older than the last change to the area it covers. Stale docs MUST be updated or marked `Outdated — see <canonical source>`.

### 32.2 Review cycle
- Each `/docs` file has a **canonical owner** (CODEOWNERS §I.38).
- A **quarterly doc review** sweeps each file; the owner confirms accuracy or opens issues.
- An ADR/RFC that changes a doc MUST update that doc in the same PR (§G.31) — the quarterly sweep is a backstop, not a substitute.

### 32.3 Conflict resolution
When a doc conflicts with code, the authority order (`08` §1.1) decides which wins; the loser MUST be corrected, not given a standing exception (GOV-INVARIANT-001).

```
Origin: New Process
Source: docs/08_PLATFORM_GOVERNANCE.md#11-order-of-authority (§1.1)
Source: docs/08_PLATFORM_GOVERNANCE.md#7-governance-invariants (GOV-INVARIANT-001)
Introduced by: this document (stale definition, review cycle)
Applies to: Doc owners, Maintainers
Enforcement: Manual (quarterly review) + Automatic (CI link/ID check) + Policy
```

---

## G.33 Security Review Process

> The security **model** is `14`; the **checklist items** a reviewer verifies are in `17` §L.11. This section defines the **review process: when it is mandatory and how it escalates**.

### 33.1 Triggers (Security Review is MANDATORY when any of)
- New `unsafe` or change to an `unsafe` boundary (`17` §D.16).
- Capability catalog change; audit-schema change; secrets-handling change (`14` §8.2/§12/§13).
- A `security`-type commit (§D.16) or any Sev1/Sev2 (§E.23).
- New non-trivial dependency (§H.35).
- New cryptography, sandbox-architecture change (`14` §18 SEC-LAW-050).
- Plugin SDK change touching capability or trust (`14` §16).

### 33.2 Process
1. The Reviewer (Maintainer) routes the PR to a **Security Reviewer**.
2. The Security Reviewer applies `17` §L.11 and the `14` laws/invariants/anti-patterns.
3. Findings are blocking for Sev1/Sev2-class issues; advisory for Sev3/Sev4.
4. A security-relevant decision MUST be recorded as an ADR (`17` §J.33; `08` §1.3).

### 33.3 Escalation
- A disagreement the Security Reviewer cannot resolve with the Maintainer escalates to the **Tech Lead**, then to the ARB (§I.37).
- Security holds **veto** (§0.1): a Security `MUST NOT` blocks merge regardless of other approvals.

```
Origin: Existing + New (process)
Source: docs/14_SECURITY.md (model; §16/§17/§18; SEC-LAW-050/041)
Source: docs/17_CODE_STANDARDS.md#l11-security-coding-cluster (§L.11 checklist)
Source: docs/17_CODE_STANDARDS.md#d16-unsafe-code-isolation (§D.16), #j33-adr-integration (§J.33)
Derived from: 14 model; 17 L.11
Applies to: Security Reviewers, Maintainers, Tech Lead
Enforcement: Manual (Review) + Policy (Security veto)
```

---

## G.34 Performance Review Process

> The performance **budgets** are `15`; the **metrics** are `17` §I.29. This section defines the **review process**.

### 34.1 Triggers (Performance Review is MANDATORY when any of)
- A change touches a hot path (`17` Glossary; a `15` §3 budget row).
- A change touches large-data handling (streaming/mmap per `15` §8/§9).
- A change adds an allocation to a hot path.
- A change to async/concurrency primitives on a hot path (§E.17/§E.18).
- A benchmark in nightly CI regresses beyond threshold (`15` IMPLICIT-BUDGET-006).

### 34.2 Process
1. The Reviewer routes the PR to a **Performance Reviewer**.
2. The Performance Reviewer compares against the affected `15` §3 row(s) and the `17` §I.29 metric thresholds.
3. A regression beyond threshold MUST be either fixed, justified with an ADR, or the PR is rejected.
4. A benchmark MUST exist for the touched budget row (`16` TEST-INV-006).

```
Origin: Existing + New (process)
Source: docs/15_PERFORMANCE.md#3 (§3 budgets), #8, #9
Source: docs/17_CODE_STANDARDS.md#i29-code-metrics (§I.29)
Source: docs/16_TESTING.md (TEST-INV-006 benchmark-per-budget)
Derived from: 15 budgets; 17 metrics
Applies to: Performance Reviewers, Maintainers
Enforcement: Manual (Review) + Automatic (nightly bench gate)
```

---

# H. Dependencies & Infrastructure

## H.35 Dependency Management

> The **code-level** rules for adding a dependency (license/activity/security/size/necessity) are canonical in `17` §J.31. This section defines the **approval process**.

### 35.1 Approval process
1. The Contributor opens a PR adding the dependency with a justification covering the five `17` §J.31.1 criteria.
2. A **Maintainer** reviews; for a non-trivial dependency an **ADR** is required (`17` §J.33.1; §C.14).
3. **Security Review** is triggered (§G.33) — `cargo-audit`/`cargo-deny` MUST be clean at adoption.
4. On approval, the dependency is added to `[workspace.dependencies]` with a pinned version.

### 35.2 Upgrade policy
- Patch: MAY be auto-bumped (Dependabot-style) with CI green.
- Minor: review after `cargo test` green.
- Major: full review + `cargo-semver-checks` on dependent crates' public surface.

### 35.3 Security updates
- An advisory on a transitive dependency is addressed per severity SLA (Critical 24 h, High 1 week, Medium 1 month) — `17` §J.31.3.
- A vulnerable/revoked Plugin stops executing; existing Workflows keep view access (`08` §5.2; `14` §16).

```
Origin: Existing + Derived (process over 17 §J.31)
Source: docs/17_CODE_STANDARDS.md#j31-dependency-management (§J.31 — criteria)
Source: docs/08_PLATFORM_GOVERNANCE.md#52-supply-chain-and-updates (§5.2)
Source: docs/14_SECURITY.md#16-supply-chain-security (§16)
Derived from: 17 §J.31; 08 §5.2; 14 §16
Applies to: Contributors, Maintainers, Security Reviewers
Enforcement: Automatic (cargo-audit/cargo-deny in CI) + Manual (Review) + Policy (SLA)
```

---

## H.36 CI/CD Infrastructure

> The required **checks** and the **stable/beta/nightly matrix** are canonical in `17` §J.30/§L.14. This section adds only the infrastructure-level process rules.

- Trunk MUST stay green at all times; a break is a Sev2 (§E.23).
- CI failures are attributed to a PR (the last merged) and either fixed or reverted within the Sev2 window.
- CI secrets MUST stay within the CI trust boundary; none are copied into logs/artifacts (`14` redaction set).
- Self-hosted runners, if used, MUST be ephemeral and reproducible (`08` §5.2 reproducible-build expectation).
- The CI matrix MUST include the MSRV job (`17` §J.30.2).

```
Origin: Existing + New (infra process)
Source: docs/17_CODE_STANDARDS.md#j30-ci-integration (§J.30)
Source: docs/17_CODE_STANDARDS.md#l14-quality-gates (§L.14)
Source: docs/08_PLATFORM_GOVERNANCE.md#52-supply-chain-and-updates (§5.2 reproducible build)
Source: docs/14_SECURITY.md (redaction set)
Applies to: Release Team, Maintainers
Enforcement: Automatic (CI) + Policy
```

---

# I. Governance

## I.37 Project Governance

> **Note (RULE-003 / AUDIT-003):** `08_PLATFORM_GOVERNANCE.md §1.2` defines *architectural* ownership vocabulary (Core Layer / Engine / Infrastructure / Draft / Operation). It does **not** define human roles. The human-role ladder below is introduced here; it composes with — and does not override — the architectural ownership vocabulary.

### 37.1 Role ladder

| Role | Accountability | Granted by | Decision rights |
|------|----------------|------------|-----------------|
| **Contributor** | Submits changes; no merge rights on protected branches. | open | may open PRs/Issues; may approve non-blocking comments |
| **Maintainer** | Merge rights on ≥1 subsystem; accountable for that subsystem's quality gate. | Tech Lead, by subsystem | approval within area; routes cross-area changes |
| **Architect** | Accountable for a layer's boundaries and its ADRs. | Tech Lead | final say on architectural fit within their area; ARB seat |
| **Release Manager** | Accountable for a release cycle (§E.20). | Tech Lead | freeze/tag/announce; hotfix Incident Lead |
| **Tech Lead** | Single accountable owner of cross-cutting decisions; chairs the ARB. | (project) | tie-breaker; final escalation |

### 37.2 Architecture Review Board (ARB)
- Composition: Tech Lead (chair) + Architects (one per layer, at minimum Core / Engines / Services).
- Quorum: a majority of Architects + the Tech Lead (or delegate).
- Decisions: RFC approval (§C.12); ADR acceptance (§C.11); architectural-constraint waivers (§C.14). Lazy consensus for low-controversy items; formal vote on request of any Architect.

### 37.3 Decision principles
- **Single source of truth** — one owner per fact (GOV-INVARIANT-001); a copy links, never redefines.
- **Higher authority wins** — `08` §1.1; a lower doc MUST be amended on conflict.
- **Measurable gate, named owner** — a "ready" claim without proof is invalid (GOV-INVARIANT-007).
- **Reversibility preferred** — an irreversible decision requires an ADR's `Reversibility` section (per `08` §1.3 nine-part RFC).

```
Origin: New Process (human roles) + Existing (architectural ownership + invariants)
Source: docs/08_PLATFORM_GOVERNANCE.md#12-canonical-ownership-vocabulary (§1.2 — architectural ownership)
Source: docs/08_PLATFORM_GOVERNANCE.md#11-order-of-authority (§1.1)
Source: docs/08_PLATFORM_GOVERNANCE.md#7-governance-invariants (GOV-INVARIANT-001/007)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 — RFC + ADR + reversibility)
Introduced by: this document (human-role ladder, ARB)
Applies to: All
Enforcement: Policy
```

---

## I.38 Code Ownership

- A `CODEOWNERS` file at the repo root maps every path to at least one Maintainer (rule owner: GitHub/GitLab convention; DataForge process rule).
- Every `/docs` file has a doc-owner (§G.32.2).
- A PR automatically requests review from the path owners; §D.18 approval rules apply.
- **Escalation path:** Reviewer (Maintainer) → Architect (area) → Tech Lead → ARB. Security issues escalate per §G.33.3.

```
Origin: New Process
Source: docs/08_PLATFORM_GOVERNANCE.md#7-governance-invariants (GOV-INVARIANT-007 named owner)
Introduced by: this document (CODEOWNERS rule, escalation path)
Applies to: All
Enforcement: Automatic (CODEOWNERS bot) + Policy
```

---

# J. Reference Material

## J.39 Development Checklist (≥40 items — AUDIT-007)

A universal pre-PR checklist for the author. (Items that duplicate a canonical gate cite it; the assembled list is introduced here.)

**Before opening the PR**
1. Issue exists and is `Ready` (DoR §F.26).
2. Branch named per §D.15.2.
3. One logical change (RULE-007); drive-by refactors split out (§B.7).
4. RFC/ADR status decided per §C.14.

**Code (per `17`)**
5. Style & naming conform to `17` §B.4.
6. Public API documented with `# Examples` (`17` §C.7).
7. No `unwrap`/`panic` in production code (`17` §F.19).
8. Errors typed and within redacted set (`17` §F.19, §L.11).
9. No magic numbers (`17` CODE-INV-012).
10. Sizes/complexity within `17` §I.29 thresholds (or justified).

**Tests (per `16` / `17` §I.27)**
11. Unit tests added.
12. Error paths covered.
13. Regression test added (bug-fix PRs).
14. Integration test added if boundary crossed.
15. Property test added for critical algorithms.
16. Tests deterministic (fixed seed, fake clock, virtual FS).

**Performance & Security**
17. Hot-path allocation reviewed (`17` §D.15).
18. Large data streamed/mmap'd (`17` §D.15).
19. No blocking in async; no Core call on UI Thread (`17` §E.18).
20. Correct timeout/cancellation policy (`17` §E.17).
21. `unsafe` (if any) documented + `// SAFETY:` + MIRI planned (`17` §D.16).
22. Capability checks per-call (`17` §L.11).
23. Secrets redacted in logs/errors (`17` §L.11).

**Docs & Compatibility**
24. Affected `/docs` updated in-PR (`08` §1.3).
25. CHANGELOG entry present.
26. Migration guide if public surface changed (§C.9).
27. `#[deprecated]` if deprecating (`17` §C.12.3).
28. SemVer-correct (`cargo-semver-checks`) (`17` §C.12).

**Local verification**
29. `cargo fmt --check` clean.
30. `cargo clippy --all-targets -- -D warnings` clean.
31. `cargo build --release` succeeds.
32. `cargo test` + `cargo test --doc` green.
33. `cargo audit` + `cargo deny` clean.
34. `cargo doc --no-deps` builds; links resolve.

**PR mechanics**
35. PR description complete (§D.17).
36. PR size within limits (§D.17.1).
37. Conventional Commit PR title (§D.16).
38. Self-review performed.
39. Reviewers/owners auto-requested (§I.38).
40. Risks and migration notes filled (or "None").

**Post-open**
41. First-review SLA acknowledged (< 24 bh, §D.18).
42. Merge gate green at merge (`17` §L.14).
43. Follow-ups (backport, announce) tracked if needed.

```
Origin: New Process (assembles 17/16/14/15/08 gates)
Source: docs/17_CODE_STANDARDS.md (multiple sections)
Source: docs/16_TESTING.md#5 (§5.2)
Source: docs/14_SECURITY.md (redaction, capability)
Source: docs/15_PERFORMANCE.md (budgets)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 doc-co-update)
Applies to: Contributors
Enforcement: Manual (self-review) + Automatic (CI subset)
```

---

## J.40 Process Invariants (DEV-INV-NNN — ≥15, unique)

Distinct from GOV-/SEC-/PERF-/TEST-/CORE-/WF-/CODE- families. All unique (AUDIT-011).

- **DEV-INV-001:** Every code change enters through an Issue and exits through a merged PR. (§B.4)
- **DEV-INV-002:** A PR addresses exactly one logical change. (§D.16.2; RULE-007)
- **DEV-INV-003:** Trunk is green at all times; a break is Sev2. (§D.19/§E.23)
- **DEV-INV-004:** No self-merge; at least one Maintainer approval is required. (§D.18)
- **DEV-INV-005:** Every release tag points at a commit that passed the full §E.22 checklist. (§D.15.4)
- **DEV-INV-006:** A breaking public-API change has an authorizing ADR/RFC and a migration guide. (§C.9/§C.13/§C.14)
- **DEV-INV-007:** A bug fix carries a regression test. (§B.6)
- **DEV-INV-008:** A refactor is pure — no behavior, API, or test-semantics change. (§B.7)
- **DEV-INV-009:** First review happens within 24 business hours. (§D.18; RULE-005)
- **DEV-INV-010:** A Sev1 hotfix deploys within 4 hours of detection. (§E.23; RULE-005)
- **DEV-INV-011:** Docs update in the same PR as the change they describe. (§G.31; `08` §1.3)
- **DEV-INV-012:** A security trigger invokes Security Review with veto. (§G.33)
- **DEV-INV-013:** Every measurable gate has a named owner. (GOV-INVARIANT-007; §I.37)
- **DEV-INV-014:** An unfixed release-ready criterion means Experimental, not Stable. (`08` §6.3; §A.3)
- **DEV-INV-015:** No fact has two normative owners. (GOV-INVARIANT-001)
- **DEV-INV-016:** A release is rollback-tested before shipping. (`08` §5.2; §E.24)
- **DEV-INV-017:** Telemetry/metrics contain no raw user content. (`15` PERF-ANTI-014; §F.29)

```
Enforcement: per-item (most Hybrid); AUDIT-011 uniqueness verified.
```

---

## J.41 Development Laws (DEV-LAW-NNN — ≥15, unique)

Distinct from other docs' LAW families. All unique.

- **DEV-LAW-001:** Process exists to enable quality, not to produce paperwork.
- **DEV-LAW-002:** The slowest sustainable pace wins the marathon — protect the trunk.
- **DEV-LAW-003:** A PR unreviewed for days is a process failure, not a patience virtue.
- **DEV-LAW-004:** Small changes land; large changes decompose.
- **DEV-LAW-005:** Reversibility is a feature of process, not just architecture. (`08` §1.3)
- **DEV-LAW-006:** A metric observed honestly beats a metric gamed into a target. (Goodhart; §F.29)
- **DEV-LAW-007:** Security veto is absolute. (§0.1, §G.33)
- **DEV-LAW-008:** Backward compatibility is a release decision, not an afterthought. (§C.9)
- **DEV-LAW-009:** Docs that lie are worse than missing docs; keep them in-PR. (`17` CODE-LAW-011; §G.31)
- **DEV-LAW-010:** An incident is a learning event; the post-incident ADR is mandatory, not optional. (§E.23; `08` §1.3)
- **DEV-LAW-011:** Drive-by changes and feature changes do not share a PR. (§B.7)
- **DEV-LAW-012:** A release is only as good as its rollback. (§E.24)
- **DEV-LAW-013:** The merge gate is the referee; reviewers are coaches. (`17` §L.14)
- **DEV-LAW-014:** One owner per fact. (GOV-INVARIANT-001)
- **DEV-LAW-015:** Velocity without observability is blind. (`15` §13; §F.29)
- **DEV-LAW-016:** Process scales from 3 to 30 only if it is written down. (§A.1)

```
Enforcement: Policy + Manual.
```

---

## J.42 Process Anti-Patterns (DEV-ANTI-NNN — ≥20, unique)

Distinct from CODE-/SEC-/PERF-/TEST-/WF- ANTI families. All include Problem / Why / Correct Approach (AUDIT-011).

| ID | Problem | Why it's wrong | Correct approach |
|----|---------|----------------|------------------|
| DEV-ANTI-001 | Long-lived feature branches | Merge hell, stale trunk | Short-lived branches; trunk-based (§D.15) |
| DEV-ANTI-002 | Drive-by refactoring in a feature PR | Conflates review; breaks bisect | Separate PR (§B.7) |
| DEV-ANTI-003 | Self-merge | Lost review | Require Maintainer approval (§D.18) |
| DEV-ANTI-004 | "Work-in-progress" PRs opened without progression | Review-bandwidth waste | Mark `WIP` + do not request review until ready |
| DEV-ANTI-005 | Merging on stale-green CI | Hides real failures | Re-run the gate (§D.18.2) |
| DEV-ANTI-006 | Big-bang releases | High blast radius | Incremental, smaller releases (§E.20) |
| DEV-ANTI-007 | Silent hotfix with no post-incident ADR | Lost learning; repeats | Mandatory ADR + note (§E.23; `08` §1.3) |
| DEV-ANTI-008 | Breaking change without migration guide | Strands users | Guide mandatory (§C.9) |
| DEV-ANTI-009 | Mixing concerns in one PR | Unreviewable; unrollbackable | Split (RULE-007; §D.16.2) |
| DEV-ANTI-010 | Reviewer-also-author on a breaking PR | Lost independence | Two-approval rule (§D.18.2) |
| DEV-ANTI-011 | Skipping Security Review on a trigger | Security debt, veto bypassed | Route to Security (§G.33) |
| DEV-ANTI-012 | Skipping Performance Review on a hot path | Budget regression | Route to Performance (§G.34) |
| DEV-ANTI-013 | Orphan PR with no Issue | Lost traceability | Issue-first (DEV-INV-001) |
| DEV-ANTI-014 | Docs updated "later" | Lying docs by the time "later" arrives | Same PR (§G.31) |
| DEV-ANTI-015 | Gaming a metric to hit a target | Distorts behavior (Goodhart) | Observe, don't game (§F.29) |
| DEV-ANTI-016 | Tagging a release without the checklist | Untested release | §E.22 gate (DEV-INV-005) |
| DEV-ANTI-017 | Releasing without a rollback test | No recovery path | `08` §5.2 (§E.24) |
| DEV-ANTI-018 | Overriding a higher-authority doc ad hoc | Silent authority drift | Amend the doc (GOV-INVARIANT-001; `08` §1.1) |
| DEV-ANTI-019 | "LGM" (let's get merged) — pressure to merge on red gate | Broken trunk | Gate is the referee (DEV-LAW-013) |
| DEV-ANTI-020 | Untagged hotfix artifact | Untraceable provenance | Sign + tag + SBOM (§E.23; `08` §5.2) |
| DEV-ANTI-021 | Two sources of truth for one fact | Drift, contradiction | One owner (GOV-INVARIANT-001) |

```
Enforcement: Manual (Review) + Policy.
```

---

## J.43 Traceability Matrix

| DEV-REQ | Origin | Section | Primary source |
|---------|--------|---------|----------------|
| DEV-REQ-001 | New | §A.1–§A.3 | Authored (philosophy) |
| DEV-REQ-002 | New | §A.2 | Authored (glossary; links `17` §A.2) |
| DEV-REQ-003 | New | §B.4 | Authored (task lifecycle) |
| DEV-REQ-004 | New | §B.5 | Derived from `08` §1.3 |
| DEV-REQ-005 | New | §B.6 | Derived from `14` §17; `16` |
| DEV-REQ-006 | New | §B.7 | Derived from RULE-007; `17` §I.29 |
| DEV-REQ-007 | Existing | §C.8 | `08` §1.3 (RFC 9 parts + ADR) |
| DEV-REQ-008 | Existing + Derived | §C.9 | `02` §37; `17` §C.12 |
| DEV-REQ-009 | Existing + Derived | §C.10 | `08_PLUGIN_SDK.md`; `02` §37; `14` §8.2 |
| DEV-REQ-010 | Existing + Derived | §C.11 | `17` §J.33; `08` §1.3 |
| DEV-REQ-011 | Existing + Derived | §C.12 | `08` §1.3; `14` §18 |
| DEV-REQ-012 | Existing + New | §C.13 | `02` §37; `17` §C.12.3; timeline authored |
| DEV-REQ-013 | Derived | §C.14 | `17` §J.33.1; `08` §1.3; `14` §18; §E.23 |
| DEV-REQ-014 | New | §D.15 | Authored (trunk-based) |
| DEV-REQ-015 | New | §D.16 | Conventional Commits + `security` type |
| DEV-REQ-016 | New + Existing | §D.17 | `08` §1.3; `17` §L.13 |
| DEV-REQ-017 | New + Existing | §D.18 | `17` §L.13/§L.14; `14` |
| DEV-REQ-018 | Existing + Derived | §D.19 | `17` §L.14/§J.30; `08` §1.3 |
| DEV-REQ-019 | Existing + New | §E.20 | `08` §5.2/§6.3; `14` §16/§10.1 |
| DEV-REQ-020 | Existing | §E.21 | `17` §C.12/§J.30/§J.34 |
| DEV-REQ-021 | New + Existing | §E.22 | `08` §6.3/§5.2; `17` §L.14; `14` §16; `15`; `16` §5.2 |
| DEV-REQ-022 | Existing + New | §E.23 | `14` §17; `08` §1.3; `14` §18; `17` §L.14 |
| DEV-REQ-023 | Existing + Derived | §E.24 | `14` §16; `08` §4/§5.2; `12` |
| DEV-REQ-024 | New | §F.25 | Authored |
| DEV-REQ-025 | New | §F.26 | Authored (DoR) |
| DEV-REQ-026 | New + Existing | §F.27 | Assembled from `17`/`16`/`14`/`15`/`08` |
| DEV-REQ-027 | New + Existing | §F.28 | `08` GOV-INVARIANT-001 |
| DEV-REQ-028 | New + Existing | §F.29 | `16` §5.2; `15` §13 |
| DEV-REQ-029 | Existing + Derived | §G.30 | `16`; `17` §I.27 |
| DEV-REQ-030 | Existing | §G.31 | `08` §1.3; `17` §I.26 |
| DEV-REQ-031 | New + Existing | §G.32 | `08` §1.1/§7 |
| DEV-REQ-032 | Existing + New | §G.33 | `14`; `17` §L.11/§D.16/§J.33 |
| DEV-REQ-033 | Existing + New | §G.34 | `15` §3/§8/§9; `17` §I.29; `16` TEST-INV-006 |
| DEV-REQ-034 | Existing + Derived | §H.35 | `17` §J.31; `08` §5.2; `14` §16 |
| DEV-REQ-035 | Existing + New | §H.36 | `17` §J.30/§L.14; `08` §5.2 |
| DEV-REQ-036 | New + Existing | §I.37 | `08` §1.2/§1.1/§7/§1.3 (human roles composed on architectural ownership) |
| DEV-REQ-037 | New + Existing | §I.38 | `08` GOV-INVARIANT-007 |
| DEV-REQ-038 | New + Existing | §J.39 | Assembled from `17`/`16`/`14`/`15`/`08` |
| DEV-REQ-039 | New | §J.40 | Authored; unique |
| DEV-REQ-040 | New | §J.41 | Authored; unique |
| DEV-REQ-041 | New | §J.42 | Authored; unique |
| DEV-REQ-042 | New | §J.43 | This matrix |

---

## J.44 Scope & Boundaries

### 44.1 This document regulates
Task & release lifecycles; evolution/change management; development workflow (branch/commit/PR/review/CI sequencing); release & operations; project management; QA *process*; dependency/infrastructure process; human-role governance and code ownership.

### 44.2 Regulated by other documents (link, do not duplicate — AUDIT-001)
| Document | Regulates |
|----------|-----------|
| `00_VISION.md` / `01_PRODUCT_BIBLE.md` | Vision, product requirements, FR ids. |
| `02_ARCHITECTURE.md` | Architecture, layers, module Public APIs, error model. |
| `08_PLATFORM_GOVERNANCE.md` | Document-authority order, release-ready definition, supply-chain/release gates, governance invariants. |
| `14_SECURITY.md` | Security model, capability/audit/secrets, incident severity, supply-chain contracts. |
| `15_PERFORMANCE.md` | Performance budgets, memory model, telemetry budget. |
| `16_TESTING.md` | Test strategy, coverage targets, test data, test-doubles policy. |
| `17_CODE_STANDARDS.md` | Code style, naming, API design rules, review checklist, CI gate set, ADR template/triggers. |
| `03`–`13` (other) | Domain subsystem contracts. |

### 44.3 Gaps discovered (AUDIT-002 / AUDIT-009)

| Gap ID | Description | Why missing | Recommendation |
|--------|-------------|-------------|----------------|
| GAP-A | Formal IR playbook / disclosure timeline / CVE policy | `14` §17 SEC-ASM-011 flags `Requires ADR` | Author the Governance RFC; then expand §E.23/§G.33. This guide introduces minimum scaffolding only. |
| GAP-B | Human-role vocabulary (Contributor → Tech Lead) | `08` §1.2 defines architectural ownership, not human roles | Introduced here (§I.37); compose with `08` §1.2, do not override. |
| GAP-C | `docs/20_ADR/` directory | Does not yet exist | ADRs temporarily inline per `14` §10.1 convention; create the directory then update `17` §J.33 and §C.11. |
| GAP-D | Disclosure/contact channels for Sev1 advisory | Not defined anywhere | Pending GAP-A RFC. |
| GAP-E | Key rotation / revocation-list format | `14` SEC-ASM-009 `Requires ADR` | Author the ADR; then reference from §E.23/§H.35. |

---

## FINAL AUDIT (self-check — AUDIT-001 through AUDIT-015)

- **AUDIT-001 No Duplicated Rules** — every process statement appears once; cross-cutting material (review checklist, ADR template, CI gates, deprecation code rules, release-ready definition, authority order) is *linked* to its canonical owner (`17`, `08`, `14`, `15`, `16`), not restated. DEV-INV/LAW/ANTI unique and distinct from other families.
- **AUDIT-002 No Invented References** — every `Source:` is a verified anchor (§0.3) or marked `Introduced by`. Gaps (GAP-A–E) explicitly logged.
- **AUDIT-003 Extend, Not Redefine** — Code Review is the *process* over `17` §L.13 checklist; Testing is the *workflow* over `16`; Security/Performance are *review processes* over `14`/`15`; API Evolution is the *process* over `17` §C.12. Architecture is never restated.
- **AUDIT-004 Process Verifiability** — every section has an `Enforcement:` line (Automatic/Manual/Policy/Hybrid).
- **AUDIT-005 Time Budgets** — first review < 24 bh, RFC < 2 weeks, Sev1 hotfix < 4 h, release cadences — all present (RULE-005).
- **AUDIT-006 Terminology** — Glossary §A.2; synonyms forbidden; code/domain terms link to `17` §A.2.
- **AUDIT-007 Coverage Complete** — 44 areas; DoR (15), DoD (21), Release Checklist (32), Dev Checklist (43), DEV-INV (17), DEV-LAW (16), DEV-ANTI (21) — all ≥ required.
- **AUDIT-008 Traceability Complete** — §J.43 has a row per area; every section has an Origin block.
- **AUDIT-009 No Orphan References** — internal links resolve; external links use verified anchors; missing docs flagged.
- **AUDIT-010 Priority Hierarchy** — §0.1 (Security > Backward Compat > Quality Gates > Release Stability > Velocity), consistent with `08` §1.1.
- **AUDIT-011 Unique Reference Material** — DEV-INV/LAW/ANTI unique within this doc and across families.
- **AUDIT-012 Size & Density** — normative over prose; each paragraph adds information.
- **AUDIT-013 Glossary Complete** — §A.2 defines/links every process term.
- **AUDIT-014 Decision Matrix** — §C.14 covers ADR/RFC/Issue/PR/Hotfix triggers.
- **AUDIT-015 Lifecycle Diagrams** — Mermaid diagrams present for Full Task Lifecycle (§B.4), Feature Development (§B.5), Bug Fix (§B.6), ADR Workflow (§C.11), RFC Workflow (§C.12), Deprecation (§C.13), CI/CD (§D.19), Code Review sequence (§D.18), Release (§E.20), Hotfix (§E.23), Issue Lifecycle (§F.25).
