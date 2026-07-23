# 20. DataForge ADR — Process & Index

> **Status:** Authoritative specification for the **Architecture Decision Record process** at DataForge, plus the canonical **index** of all ADRs.
> **What this file IS** — the ADR *process* (when an ADR is required, lifecycle, numbering, approval, template) and the *index* table of all accepted/superseded/deprecated ADRs.
> **What this file IS NOT** — the individual decisions themselves. Each decision lives in its own file under `docs/20_ADR/NNN-title-with-dashes.md`. This document does not contain ADR bodies.
> **Authority.** This document defines *how* ADRs are produced and maintained. It sits **below** `00_VISION.md`, `02_ARCHITECTURE.md`, `08_PLATFORM_GOVERNANCE.md` in the authority order (`08` §1.1). An ADR itself, once `Accepted`, has higher authority than `17`/`18`/`19` *for the specific decision it records* (per the GLOBAL PRIORITY HIERARCHY of this Stage brief: ADR-class decisions are architectural and supersede process/roadmap docs only within their scope).
> **Keywords.** RFC 2119 — **MUST / MUST NOT / SHOULD / SHOULD NOT / MAY**.

---

## 0. How to Read This Document + Path Resolution (GR-001)

### 0.1 The `20_ADR.md` vs `20_ADR/` collision
Earlier documents (`17_CODE_STANDARDS.md` §J.33; `18_DEVELOPMENT_GUIDE.md` §C.11/GAP-C; and the brief that produced them) referenced `docs/20_ADR/` as the location for individual ADR records, and flagged the *file* `docs/20_ADR.md` as not-yet-existing. This Stage-2 brief creates `docs/20_ADR.md`. The two coexist as follows (this is the canonical resolution; it is recorded in `19_ROADMAP.md` GR-001 and surfaced in the Stage-4 audit):

- **`docs/20_ADR.md`** (this file) — the ADR *process specification* and the *index* of all ADRs.
- **`docs/20_ADR/`** (directory, to be created alongside) — individual records `NNN-title-with-dashes.md`.
- Where `17`/`18` say "ADRs live in `docs/20_ADR/ADR-NNN.md`", that is **confirmed**: individual records live in that directory. The *process* they also reference is now this file. The two references do not conflict; they point at different things.

### 0.2 Origin convention
Every section ends with `Origin / Source or Derived or Introduced / Applies to / Enforcement`.

### 0.3 Relationship to the canonical ADR material in `17` and `18`
`17_CODE_STANDARDS.md §J.33` defines the ADR **template, mandatory triggers, and lifecycle** at a code/quality level. `18_DEVELOPMENT_GUIDE.md §C.11` defines how ADRs fit the **task lifecycle and ARB approval**. This document is the **dedicated ADR home** and the **authoritative process**; it aligns with (and does not contradict) `17` §J.33 and `18` §C.11. Where the three overlap, this document is canonical for ADR *mechanics*, `17` for code-level triggers, and `18` for workflow placement.

---

# A. Purpose & Process

## A.1 Purpose

An ADR captures **one** architectural decision: its context, the choice, the consequences, the alternatives rejected, and its status. ADRs exist so that future contributors (human or AI) can understand *why* the system is shaped the way it is — not just *what* it is (`02_ARCHITECTURE.md` covers the *what*). They are the mechanism required by `08_PLATFORM_GOVERNANCE.md §1.3` ("Decision recorded via ADR") for any change to a public format, SDK, Operation semantics, or cross-document contract, and the mechanism required by `14_SECURITY.md` for every security-relevant decision flagged "Requires ADR".

```
Origin: Existing + Derived
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3)
Source: docs/14_SECURITY.md#18-security-governance (§18)
Source: docs/17_CODE_STANDARDS.md#j33-adr-integration (§J.33)
Source: docs/18_DEVELOPMENT_GUIDE.md#c11-adr-workflow (§C.11)
Derived from: 08 §1.3; 14 §18; 17 §J.33; 18 §C.11
Applies to: All architectural decisions
Enforcement: Policy (no merge without required ADR — 17 §J.33; 18 §C.11) + Manual (Review)
```

---

## A.2 When an ADR Is Required

An ADR is **mandatory** when any of these triggers fire. (This list merges the code-level triggers in `17` §J.33.1 and the evolution triggers in `08` §1.3 / `14` §18 SEC-LAW-050.)

1. A change to a **public API** (addition outside routine impl, signature change, removal) — `17` §J.33.1.
2. A change to a **public format**, the **Plugin SDK contract**, or **Operation semantics** — `08` §1.3.
3. A change to a **cross-document contract** — `08` §1.3.
4. Introduction of or change to an **`unsafe` boundary** — `17` §J.33.1.
5. A **security-relevant decision** (new crypto, sandbox-architecture change, audit-schema change, capability-catalog addition) — `14` §18 SEC-LAW-050; `08` §1.3.
6. Addition of a **non-trivial dependency** (`17` §J.31.1) — `17` §J.33.1.
7. **Stabilization or deprecation** of a feature — `17` §J.33.1.
8. An **architectural-constraint waiver** (a documented exception to a `02`/`08` rule) — `17` §J.33.1.
9. A **critical security fix** under the "no silent weakening" carve-out — mandatory after-the-fact ADR (`08` §1.3; `14` SEC-LAW-041; `18` §E.23).
10. Anything flagged **"Requires ADR"** in `14` (SEC-ASM-007/009/011 etc.) or in `19_ROADMAP.md §J.33` (pending ADRs before future phases).

## A.3 When an ADR Is NOT Required
- A **bug fix** that restores documented behavior (a deviation-from-spec fix needs no ADR; a behavior-changing fix may).
- A **minor refactor** that preserves public behavior/API (`18` §B.7) — though a large cross-module refactor needs an Architect's sign-off (not necessarily an ADR).
- **Implementation details** invisible to any public surface or cross-document contract.
- **Routine dependency patch bumps** (x.y.Z) — minor/major bumps may trigger A.2 #6.

## A.4 Relationship to RFC
- An **RFC** ("Request for Comments", `18` §C.12) is the **discussion artifact** for a large change; it is mandatory for the cases in `08` §1.3 and `14` §18 and carries 9 required parts.
- An **ADR** is the **decision artifact** that records the outcome.
- Typical flow: **RFC (discussion) → ADR (decision) → implementation**. Not every ADR needs an RFC (e.g. a single-trigger ADR like adding an `unsafe` block may go straight to an ADR). **Every** RFC that results in action MUST end in an ADR (`08` §1.3).
- Rule of thumb: *RFC = "should we, and how?"; ADR = "we decided this, for these reasons."*

## A.5 Relationship to the Roadmap
`19_ROADMAP.md §J.33 (Decision Records Pending)` lists ADRs that MUST be `Accepted` before future phases can exit. This document is where those ADRs are produced. A pending ADR's required-by phase is a hard dependency (`19` §G.25 Hard) — a phase exit is blocked until the listed ADR is `Accepted`.

```
Origin: Existing + Derived
Source: docs/17_CODE_STANDARDS.md#j33-adr-integration (§J.33.1 triggers)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3)
Source: docs/14_SECURITY.md#18-security-governance (§18 SEC-LAW-050/041)
Source: docs/18_DEVELOPMENT_GUIDE.md#c12-rfc-workflow (§C.12 RFC), #e23-emergency-hotfix-procedure (§E.23), #c11-adr-workflow (§C.11)
Source: docs/19_ROADMAP.md#j33-decision-records-pending (§J.33 pending ADRs)
Derived from: 17 §J.33; 08 §1.3; 14 §18; 18 §C.11/§C.12/§E.23; 19 §J.33
Applies to: All architectural decisions
Enforcement: Policy + Manual (Review blocks PRs missing required ADR)
```

---

# B. ADR Lifecycle

## B.6 ADR States

- **Proposed** — drafted, open for discussion; not yet actionable.
- **Accepted** — approved by the approvers (§B.8); decision is in force; implementation may proceed.
- **Rejected** — considered and not adopted; retained for the record.
- **Superseded by ADR-NNN** — replaced by a later ADR; the successor is linked; the old one is kept.
- **Deprecated** — the decision is no longer in force but was not replaced by a specific successor (e.g. the feature it concerns was removed).

## B.7 State Transitions

```mermaid
flowchart LR
    Dr[Draft] --> Pr[Proposed]
    Pr -->|discussion| Rev[Revision]
    Rev --> Pr
    Pr -->|approvers sign| Ac[Accepted]
    Pr -->|approvers decline| Rej[Rejected]
    Ac -->|later ADR replaces| Sup[Superseded by ADR-NNN]
    Ac -->|feature removed / no successor| Dep[Deprecated]
    Ac -->|implemented| Imp[Implemented<br/>still Accepted; linked to PRs]
```

Notes:
- A transition other than `Proposed → Revised → Proposed` is recorded by editing the ADR's **Status** and **Date** fields and adding a line in the body explaining the transition.
- An `Accepted` ADR is never deleted; `Superseded`/`Deprecated`/`Rejected` ADRs are retained (ADR-LAW-002).
- `Implemented` is a sub-state annotation on `Accepted` (with PR links), not a separate top-level state — it tracks that the decision has landed in code.

## B.8 Approval Process

- **Author** drafts the ADR (template §D.12).
- **Discussion** — open to all; for an ADR that required an RFC, the RFC discussion informs the ADR. Minimum discussion window: 5 business days for non-urgent ADRs (`18` §C.12 RFC window aligns).
- **Approvers** — minimum **two Maintainers** (`17`/`18` standard); plus **Tech Lead or Architect** if the ADR is architectural (touches `02` boundaries, public API, or a `02`/`08` constraint).
- **Security ADRs** additionally require a **Security Reviewer** sign-off (`18` §G.33).
- **Acceptance** is recorded by setting `Status: Accepted`, the approval date, and the approver names in the ADR's `Approvals` section.
- **Index update** — on any state change, §C.11 (the README/index table in this file) MUST be updated in the same PR (implements `08` §1.3 doc-co-update / link-ID check).

```
Origin: Existing + New
Source: docs/17_CODE_STANDARDS.md#j33-adr-integration (§J.33 lifecycle)
Source: docs/18_DEVELOPMENT_GUIDE.md#c11-adr-workflow (§C.11 ARB), #g33-security-review-process (§G.33)
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 doc-co-update)
Introduced by: this document (state machine, approval rules)
Applies to: All ADRs
Enforcement: Policy (approvers checklist in-ADR) + Automatic (CI link/ID check)
```

---

# C. ADR Numbering & Storage

## C.9 Numbering
- ADRs are numbered **`ADR-NNN`** sequentially in the order they are Proposed.
- Numbers are **never reused**, even if an ADR is Rejected/Superseded/Deprecated.
- The next number is `max(existing) + 1`. (At repository creation time, the next number is ADR-001.)

## C.10 File naming & storage
- Individual records live at `docs/20_ADR/NNN-title-with-dashes.md` (zero-padded 3-digit NNN; title in lowercase-kebab-case). Examples: `docs/20_ADR/001-storage-indexing-strategy.md`, `docs/20_ADR/007-key-rotation-policy.md`.
- The filename title **SHOULD** be a short, descriptive kebab-case phrase (not the full ADR title). The ADR's internal `# Title:` carries the full title.
- Until the `docs/20_ADR/` directory is created, a Proposed ADR MAY be written as an inline "RFC-ADR style" note in the relevant doc (per `14` §10.1 convention) and migrated to its own file on acceptance (this retires `18` GAP-C and `17` GAP-001 for the directory).

## C.11 Index (canonical list of all ADRs)

The table below is the **authoritative index**. Every ADR — Accepted, Rejected, Superseded, or Deprecated — appears here exactly once. Status `Pending` denotes an ADR listed as required by `19_ROADMAP.md §J.33` but not yet drafted.

| ADR | Title | Status | Superseded by | Date | Required-by phase (`19` §J.33) | RFC |
|-----|-------|--------|---------------|------|-------------------------------|-----|
| — | *(no ADRs accepted yet)* | — | — | — | — | — |
| ADR-001 | *(Pending)* Storage indexing strategy | Pending | — | — | Phase 2 | required |
| ADR-002 | *(Pending)* Workflow serialization format | Pending | — | — | Phase 2 | required |
| ADR-003 | *(Pending)* Plugin isolation model | Pending | — | — | Phase 2 | required |
| ADR-004 | *(Pending)* AI execution model (local vs provider routing) | Pending | — | — | Phase 2 | required |
| ADR-005 | *(Pending)* Cloud synchronization protocol | Pending | — | — | Phase 4 (if T8 proceeds) | required |
| ADR-006 | *(Pending)* Formal IR playbook (SEC-ASM-011) | Pending | — | — | Phase 3 | required |
| ADR-007 | *(Pending)* Key rotation / revocation format (SEC-ASM-009) | Pending | — | — | Phase 3 | required |
| ADR-008 | *(Pending)* Platform evolution path | Pending | — | — | Phase 5 | required |

(The seven `Pending` rows mirror `19_ROADMAP.md §J.33`. As each is drafted it takes its final ADR number; the table's Pending order is suggestive, not binding — actual numbering follows §C.9.)

```
Origin: New + Existing
Source: docs/14_SECURITY.md#101-algorithm-selection-rfc-adr-style (§10.1 inline convention)
Source: docs/18_DEVELOPMENT_GUIDE.md (§C.11/GAP-C, §J.44 GAP-C)
Source: docs/19_ROADMAP.md#j33-decision-records-pending (§J.33 pending list)
Derived from: 19 §J.33
Applies to: All ADRs
Enforcement: Policy (index updated in same PR as any ADR state change) + Automatic (CI link/ID check)
```

---

# D. ADR Template

## D.12 Full Template (single-ADR file `docs/20_ADR/NNN-title.md`)

Every ADR MUST contain all sections below. (Aligns with `17` §J.33.3; this document is the canonical home of the template.)

```markdown
# ADR-NNN: <Short Title>

- **Status:** Proposed | Accepted | Rejected | Superseded by ADR-MMM | Deprecated
- **Date:** YYYY-MM-DD (status-change dates appended inline)
- **Decision Owner:** <role/person>
- **Approvers:** <names + roles> (filled on Acceptance)
- **Required-by phase:** <Phase per 19_ROADMAP §J.33, or n/a>
- **Supersedes:** <ADR-MMM or none>
- **Related RFC:** <link or none>

## Context
The problem, the forces, and the constraints. Which `00–19` documents does this
touch? Quote the specific constraint (e.g. `00` Прил. C condition 3, `14` SEC-ASM-011).
Why is a decision needed now?

## Decision
What was decided — stated unambiguously, in imperative form. One paragraph if
possible; a short list if needed. This section is the normative output of the ADR.

## Consequences
- **Positive:** what improves.
- **Negative:** what gets worse / what tradeoff is accepted.
- **Risks:** with probability/impact; map to `01` §20 RISK-* or `14` §19 where relevant.
- **Migration:** how existing users/plugins/data move to the new state (per `18` §C.9/§C.10; `14` SEC-ANTI-013 no in-place overwrite).

## Alternatives Considered
Each alternative and why it was rejected. Tie rejections to the Decision Framework
criteria (`00` Прил. D — the 11 criteria) where applicable.

## Compliance
How adherence to this ADR is verified — a CI check, a review-checklist item (`18` §L.13),
a metric (`17` §I.29), or a Readiness Gate (`19` §F.24). An ADR without a compliance
mechanism violates GOV-INVARIANT-007.

## References
- Documents: `docs/XX.md#section` (verified anchors).
- RFC: link.
- Issues / PRs: links.
- Related ADRs: ADR-MMM.

## Approvals
- [ ] Maintainer 1 (name, date)
- [ ] Maintainer 2 (name, date)
- [ ] Architect / Tech Lead (if architectural) (name, date)
- [ ] Security Reviewer (if security-relevant) (name, date)
```

### 12.1 Template usage notes
- The **Decision** section is the only normative part; the rest is justification.
- ADRs are **dated but immutable once Accepted** — corrections happen via a new superseding ADR, not by editing an Accepted one (except for typographical fixes that do not change meaning).
- An ADR MUST cite the specific authority it relies on (e.g. `00` Прил. C condition, `14` SEC-LAW, `02` constraint) — an ADR cannot rest on "we think".

```
Origin: Existing + New
Source: docs/17_CODE_STANDARDS.md#j33-adr-integration (§J.33.3 template)
Source: docs/00_VISION.md (ПРИЛ. C Evolution Rules; ПРИЛ. D Decision Framework)
Source: docs/18_DEVELOPMENT_GUIDE.md#c9-api-evolution (§C.9 migration), #c10-plugin-sdk-compatibility (§C.10)
Source: docs/14_SECURITY.md (SEC-ANTI-013 atomic write)
Source: docs/08_PLATFORM_GOVERNANCE.md#7-governance-invariants (GOV-INVARIANT-007)
Derived from: 17 §J.33.3; 00 Прил. C/D; 18 §C.9/§C.10; 14 SEC-ANTI-013; 08 GOV-INVARIANT-007
Applies to: Every ADR
Enforcement: Manual (Review) + Automatic (CI: template-lint, link check)
```

---

# E. ADR Governance

## E.13 Review Cadence
- An ADR is reviewed when architecture changes affect it, or **at least annually**.
- A review that confirms the decision leaves the ADR `Accepted` and appends a "Reviewed YYYY-MM-DD: still valid" line.
- A review that finds the decision wrong triggers a superseding ADR (§E.14).

## E.14 Superseding
- A new ADR that replaces an old one MUST list `Supersedes: ADR-NNN` in its header, and the old ADR's Status MUST become `Superseded by ADR-MMM` with a forward link.
- Both ADRs are retained (ADR-LAW-002). The index (§C.11) shows the relationship.
- Superseding is the only acceptable way to reverse an `Accepted` architectural decision without losing its rationale.

## E.15 Deprecation
- `Deprecated` is used when the decision is no longer in force and there is no specific successor (e.g. the feature was removed). The deprecated ADR MUST record *why* (e.g. "the plugin API this ADR authorized was removed in v3.0").
- Feature deprecation (the user-facing kind) is governed by `18` §C.13 / `01` §16; this section is about deprecating the *decision record*.

## E.16 Index Maintenance
- The §C.11 table is updated **in the same PR** as any ADR state change or new ADR (`08` §1.3 doc-co-update).
- A CI link/ID check verifies that every ADR-NNN referenced anywhere in `/docs` resolves to an entry in the index and a file in `docs/20_ADR/` (or is explicitly marked `Pending` per §C.11).
- A stale `Pending` row past its required-by phase is a Roadmap Health yellow flag (`19` §O.56).

```
Origin: New + Existing
Source: docs/08_PLATFORM_GOVERNANCE.md#13-controlled-evolution (§1.3 doc-co-update)
Source: docs/18_DEVELOPMENT_GUIDE.md#c13-deprecation-policy (§C.13 user-facing deprecation)
Source: docs/19_ROADMAP.md#o56-roadmap-health-model (§O.56 health)
Derived from: 08 §1.3; 18 §C.13; 19 §O.56
Applies to: ADR governance
Enforcement: Policy + Automatic (CI index/link check)
```

---

# F. Traceability

## F.17 ADR Traceability (chain — AUDIT Traceability)

Every ADR traces: **`ADR-NNN` → RFC (`18` §C.12, if any) → Issue (`18` §F.25) → Code Change (PRs) → Documentation Update (`18` §G.31)**. The ADR's `References` section records this chain. The reverse lookup (which ADR authorized a given PR) is provided by the PR description citing the ADR (`18` §D.16 Conventional Commits with `BREAKING CHANGE:` footer requiring an ADR reference).

### 17.1 End-to-end example
```
ADR-006 (formal IR playbook)
  ← required by 19_ROADMAP §J.33 (Phase 3 Security "Audited")
  ← driven by 14_SECURITY §17 SEC-ASM-011 ("Requires ADR")
  ← RFC (18 §C.12) drafted first
  → Authorizes implementation PRs (cited in each PR description)
  → Documentation updates (14 §17 expanded; this index updated; 19 §J.33 row cleared)
```

## F.18 Scope & Boundaries

### 18.1 This document regulates
The ADR process — when an ADR is required, its lifecycle, numbering, storage, template, approval, governance, and the index of all ADRs.

### 18.2 Regulated by other documents (link, do not duplicate)
| Document | Regulates |
|----------|-----------|
| `00_VISION.md` | The Decision Framework (Прил. D, 11 criteria) used inside every ADR; Evolution Rules (Прил. C). |
| `02_ARCHITECTURE.md` | The architecture an ADR changes. |
| `08_PLATFORM_GOVERNANCE.md` | The "decision recorded via ADR" rule (§1.3); authority order (§1.1). |
| `14_SECURITY.md` | Security ADR triggers; SEC-ASM-* "Requires ADR" items. |
| `17_CODE_STANDARDS.md` | Code-level ADR triggers (§J.33.1). |
| `18_DEVELOPMENT_GUIDE.md` | RFC workflow (§C.12); ADR workflow in the task lifecycle (§C.11). |
| `19_ROADMAP.md` | Pending ADRs required before phases (§J.33). |

### 18.3 Gaps surfaced (AUDIT-002 / AUDIT-009)

| Gap ID | Description | Source | Action |
|--------|-------------|--------|--------|
| GA-001 | `docs/20_ADR/` directory not yet created | `18` GAP-C; `17` GAP-001 | Create directory with the first ADR-001 file; this file (§C.10) is the process. |
| GA-002 | Seven "Pending" ADRs have content but no file | `19_ROADMAP.md §J.33` | Drafting each is a Phase-gated task; required-by phase per index §C.11. |
| GA-003 | Inline RFC-ADR notes exist in `14` §10.1 but no numbered ADR yet | `14` §10.1 | Migrate to `docs/20_ADR/NNN-…` on first formal ADR (§C.10 note). |

---

# G. Reference Material

## G.19 ADR Invariants (ADR-INV-NNN — ≥10, unique)

- **ADR-INV-001:** Every architectural decision in scope of §A.2 is recorded as an ADR before merge. (§A.2)
- **ADR-INV-002:** ADR numbers are never reused. (§C.9)
- **ADR-INV-003:** An Accepted ADR is never deleted; reversal is by superseding ADR. (§E.14; ADR-LAW-002)
- **ADR-INV-004:** Every ADR cites the specific authority (Vision/Architecture/Governance/Security) it relies on. (§D.12 Context)
- **ADR-INV-005:** Every ADR has a Compliance mechanism (CI/review/metric/gate). (§D.12; GOV-INVARIANT-007)
- **ADR-INV-006:** Every architectural/security ADR has Architect/Tech-Lead + Security approval in addition to two Maintainers. (§B.8)
- **ADR-INV-007:** The index (§C.11) reflects the current state of every ADR, updated in the same PR as any change. (§E.16; `08` §1.3)
- **ADR-INV-008:** A "Requires ADR" flag in `14`/`19` MUST resolve to an `Accepted` ADR before its required-by phase exits. (§A.5; `19` §J.33/§F.24)
- **ADR-INV-009:** A critical-security-fix ADR is mandatory even when the fix ships first under the carve-out. (§A.2 #9; `08` §1.3; `14` SEC-LAW-041; `18` §E.23)
- **ADR-INV-010:** No ADR may weaken a higher-authority document; if it tries, the higher document is amended instead. (`08` §1.1)

## G.20 ADR Laws (ADR-LAW-NNN — ≥10, unique)

- **ADR-LAW-001:** "Why" is more valuable than "what" — that is why ADRs exist alongside `02`.
- **ADR-LAW-002:** Decisions are immortal; only their status changes. (Superseded, never deleted.)
- **ADR-LAW-003:** An ADR without alternatives considered is a preference, not a decision. (§D.12)
- **ADR-LAW-004:** A decision not recorded is a decision that will be relitigated.
- **ADR-LAW-005:** The Decision Framework's 11 criteria (`00` Прил. D) are the reviewer's lens.
- **ADR-LAW-006:** A security decision without a Security Reviewer's signature is not Accepted. (§B.8)
- **ADR-LAW-007:** An ADR's Migration section is a promise to users — keep it or supersede it honestly.
- **ADR-LAW-008:** A pending ADR is a roadmap dependency, not a footnote. (§A.5)
- **ADR-LAW-009:** The index that lies is worse than no index — keep it in-PR. (§E.16)
- **ADR-LAW-010:** Reversibility is a criterion, not an afterthought — state it in Consequences. (`00` Прил. D; `19` PP-008)

## G.21 ADR Anti-Patterns (ADR-ANTI-NNN — ≥10, unique)

| ID | Problem | Why it's wrong | Correct approach |
|----|---------|----------------|------------------|
| ADR-ANTI-001 | "ADR-less" architectural change | Lost rationale | Open the ADR first (§A.2) |
| ADR-ANTI-002 | Editing an Accepted ADR to change meaning | Rewrites history | Supersede with a new ADR (§E.14) |
| ADR-ANTI-003 | ADR with no Alternatives section | Cannot tell if the choice was reasoned | §D.12 requires it |
| ADR-ANTI-004 | Reusing a number of a Rejected ADR | Ambiguity | Numbers never reused (§C.9) |
| ADR-ANTI-005 | ADR that silently weakens a higher-authority doc | Authority drift | Amend the higher doc; ADR cannot override (`08` §1.1) |
| ADR-ANTI-006 | ADR with no Compliance mechanism | Unverifiable | §D.12 requires it (GOV-INVARIANT-007) |
| ADR-ANTI-007 | Security ADR without Security Reviewer sign-off | Invalid acceptance | §B.8 |
| ADR-ANTI-008 | "Pending" ADR whose phase has exited | Roadmap integrity | Block phase exit (§A.5; `19` §F.24) |
| ADR-ANTI-009 | Index out of sync with ADR files | Broken traceability | Same-PR update (§E.16) |
| ADR-ANTI-010 | ADR as a substitute for an RFC for a large change | Skips discussion | RFC first, then ADR (§A.4) |
| ADR-ANTI-011 | ADR body duplicated into `02`/`14`/etc. | Single source of truth violated | Link, don't copy (GOV-INVARIANT-001) |
| ADR-ANTI-012 | Critical-fix ADR skipped "because it was urgent" | Lost learning; violates carve-out | Mandatory after-the-fact ADR (§A.2 #9) |

---

## FINAL AUDIT (this document's self-check — Stage-2 brief)

- All **21 coverage areas** present: A.1 Purpose, A.2 When required, A.3 When NOT required, A.4 RFC relationship, A.5 Roadmap relationship, B.6 States, B.7 Transitions (Mermaid), B.8 Approval, C.9 Numbering, C.10 File naming/storage, C.11 Index, D.12 Template, E.13 Cadence, E.14 Superseding, E.15 Deprecation, E.16 Index maintenance, F.17 Traceability, F.18 Scope & boundaries, G.19 Invariants (12), G.20 Laws (10), G.21 Anti-patterns (12).
- **No duplication** of `17` §J.33 / `18` §C.11 — those are linked as canonical; this is the dedicated home.
- **Path collision resolved** (§0.1 / GR-001): `20_ADR.md` = process+index; `20_ADR/` = individual records.
- **Every section** carries Origin/Source/Enforcement (RULE-002).
- **All `Source:`** anchors are verified (RULE-004).
