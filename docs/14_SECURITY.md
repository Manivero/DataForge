# DataForge — Security Model

**Документ:** `docs/14_SECURITY.md` · **Статус:** исчерпывающая модель безопасности DataForge.
**Подчинение:** `00_VISION.md` → `01_PRODUCT_BIBLE.md` → `02_ARCHITECTURE.md` → `08_PLATFORM_GOVERNANCE.md` → доменные `05`–`10`, `12`. Security Model — кросс-срезная спецификация; она **не вводит** новые контракты, а объединяет, расширяет и оборачивает уже определённые в `00`–`12`.
**Правила генерации:** RULE-001 (Don't Invent) — всё отсутствующее в `00`–`12` помечается `Assumption`/`Requires ADR`; RULE-002 (Explicit Traceability) — каждое решение имеет точный `Source:`; RULE-008 (No Modification of Existing Contracts) — только расширение/обёртывание.
**Не описывает:** реализацию конкретной WASM/WASI-машины (Plugin SDK §12.1), детали CLI внешних инструментов (External Tools §3), внутреннее устройство конкретной AI-модели (AI System §1).

---

## 1. Security Glossary

| Term | Definition | Source |
|---|---|---|
| Capability | Декларируемое Plugin право на ресурс/действие; проверяется при каждом использовании, default-deny. | `08_PLUGIN_SDK.md` §6 |
| Permission | Предоставленное пользователем право Plugin на конкретный ресурс (экземпляр Capability). | `01_PRODUCT_BIBLE.md` Glossary |
| Sandbox | Изолированная среда выполнения Plugin/External Tool: OS-процесс + (опц.) WASM linear memory / OS-изоляция. | `01` Glossary; `08` §12.1; `09` §6 |
| Trust Level | Уровень доверия Plugin: Core / Verified Publisher / Community / Untrusted. | `08` §7; `06` §14.1 |
| Trust Boundary | Граница между зонами доверия (Main/Renderer/Plugin Host); пересечение требует брокерского контроля. | `02` §34; `02` §11 |
| Plugin Host Process | Отдельный OS-процесс на каждый активный Plugin; первый барьер изоляции. | `02` §11, §16 |
| Broker | Компонент Plugin Engine, проверяющий Capability на каждом IPC-вызове Plugin к ресурсу. | `02` §34; `08` §12.1 |
| Principal | Субъект действия: User, Plugin (instance), AI Engine, External Tool (native process). | производное `02` §34 |
| Data Slice | Иммутабельный типизированный вид байтов; первичный защищаемый актив. | `05_CORE_ENGINE.md` §2.1 |
| Secret | Конфиденциальное значение, представленное только opaque `SecretRef` вне Core. | `08_PLATFORM_GOVERNANCE.md` §3.3; `05` §6 |
| SecretRef | Непрозрачная ссылка на секрет; resolution — capability-gated ответственность вне Core. | `05` §6; `08` §3.3 |
| Audit Trail | Append-only структурированный журнал действий над активами. | `02` §23, §42; `12` §6 |
| Redaction | Удаление конфиденциальных данных перед отправкой в облачную модель. | `10_AI_SYSTEM.md` Glossary; `10` §5.3 |
| Egress | Передача данных за пределы устройства; отдельная Command с preview. | `08_PLATFORM_GOVERNANCE.md` §3.3 |
| Supply Chain | Доверие к Plugin/Core artifact: pinned signatures, version, digest, anti-rollback. | `08_PLATFORM_GOVERNANCE.md` §5.2 |
| Sandbox Escape | Нарушение изоляции: Plugin/Tool получает доступ за пределами Capability. | `02` §34 threat model |
| Prompt Injection | Внедрение управляющих инструкций в данные, обрабатываемые AI. | `10` §7.2 |
| Resource Limit | Потолок памяти/CPU/FD/сети/рекурсии на Plugin/Tool. | `08` §12.2; `09` §6 |

---

## 2. Assumptions

> По RULE-001/RULE-005: всё ниже отсутствует в `00`–`12` как явно зафиксированное, но необходимо для связности. Каждое требует ADR при активации.

| ID | Assumption | Reason | Impact if wrong | Requires ADR |
|---|---|---|---|---|
| SEC-ASM-001 | Реализация Core/Engine/Service/Application Layer — memory-safe язык (Rust), дающий отсутствие arbitrary memory access вне границ владения на этапе компиляции. | `02` §34 прямо ссылается на «Assumption 2» раздела 1 как на базис memory safety, но не раскрывает язык. | Ослабление memory-safety claim; side-channel/memory-corruption surface растёт. | No (наследуется из `02` §1 Assumption 2) |
| SEC-ASM-002 | OS-level primitives (seccomp-bpf, Seatbelt, Job Objects, namespaces, cgroups v2) доступны и поддерживаются на всех target-платформах. | `09` §6.1 перечисляет механизмы по ОС, но не формулирует требование «доступно везде». | На платформе без механизма External Tool execution блокируется (согласовано `09` EXT-INVARIANT-040), не падает тихо. | No |
| SEC-ASM-003 | Platform secret provider (OS keystore: Keychain/Credential Manager/libsecret) доступен для хранения ключей/секретов. | `08` §3.3 требует «platform secret provider или user vault reference», не определяя, какой именно. | Деградация до user vault reference; UX сложнее, но безопасность не падает. | Yes (выбор backend per-платформа) |
| SEC-ASM-004 | Конкретные числовые значения latency-budget для crypto-операций — Technical Specs, не архитектура. | `08` §6.1 явно: «конкретное число — Technical Specs». | Бюджеты в §10/§14 — ориентировочные target, не contractual SLA. | Yes (per-operation benchmark RFC) |
| SEC-ASM-005 | DataForge не реализует собственный RNG; используется OS CSPRNG. | `05` §6 и `08` не фиксируют источник случайности. | Если assumption неверно — downgrade attack на nonce/key gen. | Yes |
| SEC-ASM-006 | Физическая безопасность устройства и защита от hardware side-channel — вне perimeter DataForge v1. | Стандартное ограничение для desktop-first продукта; см. Non-Goals §4. | Side-channel атаки (timing/power) остаются непокрытыми. | No (явный Non-Goal) |

---

## 3. Security Requirements Traceability

> SEC-REQ извлечены из `00`–`12` (RULE-001). Каждый — цитата требования authority-документа.

| ID | Requirement (extracted) | Source | Covered in |
|---|---|---|---|
| SEC-REQ-001 | «Безопасность — свойство архитектуры по умолчанию, а не дополнительный слой» | `00` §23 | SEC-LAW-001, §5 |
| SEC-REQ-002 | «изоляция плагинов, минимизация привилегий» | `00` §23 | §6, §8, §9 |
| SEC-REQ-003 | «отсутствие скрытой передачи данных вовне без явного согласия» | `00` §23 | SEC-LAW-020, §12 (Egress) |
| SEC-REQ-004 | «Любая фича, требующая ослабления модели безопасности по умолчанию, отклоняется без исключений» | `00` §23 | SEC-LAW-002, §20 |
| SEC-REQ-005 | FR-020: «каждый Plugin — изолированная среда, доступ только к объявленным Permission» | `01` FR-020 | §9, SEC-LAW-010 |
| SEC-REQ-006 | FR-022: AI-предложение не применяется без явного подтверждения | `01` FR-022 | SEC-LAW-034, §9.3 |
| SEC-REQ-007 | FR-025: аудит безопасности перед публикацией Plugin | `01` FR-025 | §16, §17 |
| SEC-REQ-008 | RISK-007 mitigation: «Изолированный Sandbox, права на основе явных возможностей, аудит» | `01` RISK-007 | §9, §16 |
| SEC-REQ-009 | Plugin Host Process per Plugin; WASI linear memory; broker проверяет Permission на каждом вызове | `02` §34 | §7, §9.1 |
| SEC-REQ-010 | Сеть по умолчанию запрещена; Plugin без network-permission физически не имеет syscall | `02` §34 | SEC-LAW-016, §9.1 |
| SEC-REQ-011 | PluginReportedError валидируется и очищается на границе Plugin Engine | `02` §33 | SEC-LAW-040, §15 |
| SEC-REQ-012 | Renderer Process не получает сырой доступ к Core-типам; только Command | `02` §11 | SEC-LAW-014, §7 |
| SEC-REQ-013 | Errors/logs/crash/telemetry не содержат raw DataSlice bytes, secrets, full paths | `05` §6 | SEC-LAW-024, §13 |
| SEC-REQ-014 | Secrets — только opaque `SecretRef`; resolution вне Core | `05` §6; `08` §3.3 | §12, SEC-LAW-027 |
| SEC-REQ-015 | Untrusted input validated at trust boundary: size/schema/type/depth/digest | `08` §5.1 | SEC-LAW-005, §15 |
| SEC-REQ-016 | Permission grant has ID, scope/duration, revocable; revocation stops active calls | `08` §5.1 | §8.2, SEC-LAW-013 |
| SEC-REQ-017 | Trust не наследуется между версиями Plugin artifact | `08` GOV-INVARIANT-006 | §16, SEC-LAW-044 |
| SEC-REQ-018 | Core/Plugin update verified by pinned signatures, anti-rollback | `08` §5.2 | §16 |
| SEC-REQ-019 | External Tool — native process изолирован OS-примитивами не слабее WASM | `09` §6.1 | §9.2 |
| SEC-REQ-020 | Отсутствие поддерживаемого sandbox-механизма блокирует выполнение, не снижает изоляцию | `09` EXT-INVARIANT-040 | SEC-LAW-018 |
| SEC-REQ-021 | AI request классифицируется local/remote; remote требует egress preview + consent | `08` §5.3; `10` §5 | §12, SEC-LAW-033 |
| SEC-REQ-022 | High/Critical Prompt Injection Risk блокирует запрос полностью | `10` AI-INVARIANT-025 | §9.3 |
| SEC-REQ-023 | Output Validator выполняется до показа ответа и до Tool Call | `10` AI-INVARIANT-026 | §9.3 |
| SEC-REQ-024 | Все пути внутри Bundle относительные; абсолютные запрещены | `12` PRJ-LAW-026 | SEC-LAW-007 |
| SEC-REQ-025 | AI-контекст не мутирует Project без отдельного Accept через Command Bus | `12` PRJ-LAW-035 | SEC-LAW-034 |

---

## 4. Non-Goals

> По RULE-015. Security System сознательно **не делает** следующее:

| NG-ID | Non-Goal | Rationale |
|---|---|---|
| SEC-NG-001 | Не обеспечивает физическую безопасность устройства. | Out of scope desktop-first продукта; `08` §5.1 фокусирует доверие на trust boundary. |
| SEC-NG-002 | Не защищает от hardware side-channel атак (timing/power/EM) в v1. | SEC-ASM-006; требует dedicated hardware/constant-time audit всей поверхности. |
| SEC-NG-003 | Не заменяет OS-level security; полагается на OS isolation primitives. | `02` §34; `09` §6.1 — DataForge использует OS-изоляцию, не подменяет. |
| SEC-NG-004 | Не предоставляет собственный cert authority / PKI. | Нет FR на это; TLS trust к OS trust store. |
| SEC-NG-005 | Не реализует multi-tenant/Enterprise access control (RBAC across users). | Out of Scope: Enterprise Edition не планируется (`01` §14); single-user desktop. |
| SEC-NG-006 | Не обеспечивает forensically certified chain of custody. | Non-Goal Vision: «не Forensics Toolkit» (`01` §14). |
| SEC-NG-007 | Не выполняет anomaly detection на сетевом трафике ОС. | DataForge — не EDR; perimeter — OS. |
| SEC-NG-008 | Не гарантирует защиту при скомпрометированной ОС/учётке пользователя. | Если OS-root compromise — sandbox не устоит (SEC-ASM-002). |

---

## 5. Security Principles

| Principle | Statement | Source |
|---|---|---|
| Secure by Default | Безопасная конфигурация — default; пользователь осознанно ослабляет, не наоборот. | `00` Law 14; SEC-REQ-001 |
| Zero Trust to Plugin/Tool/AI | Ни один Plugin/External Tool/AI-вывод не доверяется; валидация на каждой границе. | `08` §5.1; `09` §6.1; `10` §7 |
| Least Privilege | Минимальный набор Capability на конкретный ресурс/действие; default-deny. | `08` §6.2; SEC-REQ-002 |
| Defense in Depth | Многоуровневая изоляция: OS-процесс + WASM/OS-примитивы + broker + audit. | `02` §34; `08` §12.1; `09` §6.1 |
| No Silent Data Egress | Любая передача данных вовне — явная Command с preview и consent. | `00` §23; `08` §3.3; SEC-REQ-003 |
| Fail Closed | При integrity/signature/sandbox failure — блокировка или read-only, не fallback к слабой защите. | `05` §4/§6; `09` EXT-INVARIANT-040 |
| Auditability | Каждое значимое действие над активом — append-only audit record. | `02` §23/§42; SEC-REQ-013 |
| Explicit Trust | Доверие устанавливается per-artifact (signature/digest/version), не наследуется. | `08` GOV-INVARIANT-006; SEC-REQ-017 |
| No Security Through Obscurity | Все алгоритмы/модели — публичные и стандартные; секрет — только key material. | `00` Law 14; SEC-ASM-001 |
| Separation of Duties | Core не хранит/не разрешает секреты; Plugin Engine не интерпретирует домен; AI не мутирует без Accept. | `05` §6; `02` §34; `10` §6 |

---

## 6. Threat Model

### 6.1 Assets

| Asset | Sensitivity | Source |
|---|---|---|
| Data Slice (user data) | High — конфиденциальные байты пользователя | `05` §2.1 |
| Workflow / Project Bundle | High — IP пользователя, цепочка обработки | `01` §11; `12` §3 |
| Secrets (credentials, keys) | Critical — никогда не покидают device/logs | `08` §3.3 |
| Audit Log / History | High — целостность = auditability | `02` §42; `12` §6 |
| Plugin Manifest / Capability grants | Medium — integrity = safety boundary | `08` §5/§6 |
| AI conversation context | Medium — может содержать PII | `10` §8 |
| Settings (user prefs) | Low-Medium — может содержать hints | `02` §22 |

### 6.2 Actors

| Actor | Trust | Source |
|---|---|---|
| User (local, single) | Trusted principal | `01` §15 single-user desktop |
| Core/Engine/Service/Application (Main Process) | Trusted zone | `02` §34 |
| UI Layer (Renderer Process) | Semi-trusted | `02` §34 |
| Plugin (Plugin Host Process) | Untrusted по умолчанию; Trust Level градуирует sandbox-strictness | `08` §7 |
| External Tool (native child of Plugin Host) | Untrusted native binary | `09` §6.1 |
| AI Provider (local plugin) | Untrusted local compute | `10` §1; `08` §4.1 |
| AI Provider (remote endpoint) | Untrusted remote | `10` §1; `08` §5.3 |
| Marketplace / remote update server | Untrusted remote metadata source | `08` §5.2 |
| Imported Bundle / Workflow / Data | Untrusted data input | `08` §5.1; `12` §10 |

### 6.3 Attack Surface

| Surface | Entry vector | Source |
|---|---|---|
| Plugin IPC broker | Plugin→resource calls | `02` §11/§34 |
| External Tool spawn | native process + args + stdin/stdout | `09` §5 |
| Import path | .dfproject/.dfworkflow/.dfplugin/data files | `08` §5.1; `12` §10 |
| Network egress | Marketplace, remote AI, plugin network cap | `02` §34; `08` §3.3 |
| AI prompt/response | model I/O, tool calls | `10` §6/§7 |
| IPC Main↔Renderer | Command channel | `02` §11 |
| Update path | Core/Plugin binary updates | `08` §5.2 |

### 6.4 STRIDE

| Threat (STRIDE) | Asset | Vector | Mitigation | Source |
|---|---|---|---|---|
| **S**poofing | Plugin identity | подмена Plugin с тем же id | pinned Ed25519 signature; PLG-INVARIANT-026; per-artifact trust | `08` §7, GOV-INVARIANT-006 |
| **T**ampering | Data Slice / Document / Manifest | malicious op, import, edit | BLAKE3 digest verify at read; canonical serialization; immutable Snapshot | `05` §2.1/§2.3; `08` §2.1 |
| **R**epudiation | action history | denial of action | append-only Command Log + Execution History; audit trail | `02` §42; `12` §6 |
| **I**nformation Disclosure | Data Slice, secrets, paths | exfiltration via network/log/error | Redaction; no raw bytes in errors/logs/telemetry; SecretRef; egress Command | `05` §6; `08` §3.3/§5.3; `10` §5.3 |
| **D**enial of Service | host resources | runaway plugin/tool, unbounded input | Resource Limits pre-exhaustion; defensive parsing (size/depth/schema before alloc) | `08` §12.2; `05` §6; `09` §6 |
| **E**levation of Privilege | Capability scope | privilege escalation post-grant, sandbox escape | per-call broker check; no capability substitution; OS+WASM isolation | `08` §6.2, PLG-INVARIANT-010/011/014; `09` §6.1 |

---

## 7. Security Architecture

### 7.1 Trust Zones & Boundaries

```mermaid
graph TD
    subgraph Trusted["Trusted — Main Process"]
        CORE[Core Layer]
        ENG[Engine Layer]
        SVC[Service Layer]
        APPL[Application Layer]
        BRK[Plugin Engine Broker]
    end
    subgraph Semi["Semi-trusted — Renderer Process"]
        UI[UI Layer]
    end
    subgraph UN["Untrusted — Plugin Host Process × N"]
        P1[Plugin A WASM]
        P2[Plugin B WASM]
        T1[External Tool<br/>native child of Plugin Host]
    end
    subgraph REM["Untrusted Remote"]
        AI[Remote AI Provider]
        MKT[Marketplace / Update]
    end
    UI -- "IPC: Command only, no Core types" --> APPL
    ENG -- "brokered, Capability-gated" --> BRK
    BRK --> P1
    BRK --> P2
    P2 -.spawn.-> T1
    SVC -- "egress Command + preview + consent" --> AI
    SVC -- "pinned signatures + anti-rollback" --> MKT
    P1 -.forbidden.->x UI
    P1 -.forbidden.->x P2
    T1 -.forbidden.->x CORE
    classDef un fill:#fee,stroke:#933
    classDef tr fill:#efe,stroke:#393
    class P1,P2,T1,AI,MKT un
    class CORE,ENG,SVC,APPL,BRK tr
```

Source: `02` §11/§34; `08` §12.1; `09` §6.1; `10` §1.

**Boundaries (Source: `02` §34):**
- **B1 Main↔Renderer:** IPC, Command-only; Renderer не получает Core-типы. SEC-REQ-012.
- **B2 Main↔Plugin Host:** односторонне инициируемый Main вызов; Plugin — только Permission-запросы и результаты. `02` §11.
- **B3 Plugin Host↔Resource:** брокер Plugin Engine проверяет Capability на каждом вызове, не по кэшу. `08` PLG-INVARIANT-020.
- **B4 Device↔Remote:** egress = отдельная Command с preview/consent/retention. `08` §3.3/§5.3.
- **B5 Import↔Domain:** untrusted data validated at boundary (size/schema/type/depth/digest). `08` §5.1.

### 7.2 Security State Machine (Plugin/Tool execution gating)

```mermaid
stateDiagram-v2
    [*] --> Validating: install/import request
    Validating --> Rejected: signature/schema/size fail
    Validating --> SandboxPrepared: trust level + manifest ok
    SandboxPrepared --> CapChecked: spawn prepared
    CapChecked --> Blocked: capability not granted / revoked
    CapChecked --> Running: per-call broker ok
    Running --> Limited: resource limit hit → abort
    Running --> Audited: every broker call logged
    Running --> Faulted: PluginReportedError / panic
    Audited --> Running: next op
    Faulted --> Isolated: only this Plugin affected
    Blocked --> [*]
    Rejected --> [*]
    Isolated --> [*]
    Limited --> [*]
```

Source: `08` §8 (lifecycle), §12 (sandbox); `02` §33 (error handling); `09` §5 (tool execution).

---

## 8. Authentication & Authorization

### 8.1 Authentication (User is local; no network authn in MVP)

> По RULE-001: network/SSO authn — Out of Scope (`01` §14 SSO). Authentication в DataForge — **local principal identity**, устанавливаемая OS-сессией пользователя. Дальнейшие уровни (machine fingerprint для audit без PII) — `12` PRJ-LAW-037.

| Aspect | Mechanism | Source |
|---|---|---|
| User identity | OS session user (single-user desktop, `01` §15) | `01` §15 |
| Process identity | OS process boundary (Main/Renderer/Plugin Host) | `02` §11 |
| Artifact identity | pinned Ed25519 signature + digest + version | `08` §5.2, §7 |
| Audit machine identity | machine fingerprint без PII + user handle | `12` PRJ-LAW-037 |

### 8.2 Authorization — Capability Model (reuse, не дублирование)

Authorization в DataForge = **Capability Model** Plugin SDK §6. Этот документ не вводит параллельную RBAC/ABAC (RULE-008, No Modification). `SEC-LAW-009` фиксирует переиспользование.

```rust
/// Security wrapper over Plugin SDK §6 Capability. НЕ изменяет Capability enum
/// (RULE-008), оборачивает проверку с audit.
#[stable(since = "1.0")]
trait CapabilityGuard: Send + Sync {
    /// Description: проверяет Capability для principal на ресурс.
    /// Security Properties: default-deny; per-call (не кэш); audited.
    /// Errors: returns `CoreError::ValidationError` if not granted/revoked.
    /// Complexity: O(1) lookup in grant index (hash map).
    /// Example: see §14.1
    async fn check(
        &self,
        principal: PrincipalId,
        capability: &Capability,
        resource: &ResourceRef,
        audit: &dyn AuditSink,
    ) -> Result<GrantId, CoreError>;
}
```

| Property | Value | Source |
|---|---|---|
| Default | Deny для всех consent-required Capability | `08` §6.1 |
| Check timing | При каждом использовании, не кэш | `08` PLG-INVARIANT-020 |
| Grant | ID + scope/duration + revocable | `08` §5.1; SEC-REQ-016 |
| Revocation | Немедленно прекращает новые и активные вызовы (cooperative) | `08` §5.1 |
| Untrusted-level cap | Только `{filesystem:temp, ui:notification}` | `08` PLG-INVARIANT-034 |

> **Assumption (SEC-ASM-007):** Гранулярность `ResourceRef` (конкретный path/host/handle) и формат `GrantId` — Technical Specs, не зафиксированы в `00`–`12`. **Requires ADR:** Yes.

---

## 9. Sandbox Architecture

### 9.1 Plugin Sandbox (WASM/WASI, two-tier)

**Decision (RFC-ADR style, RULE-003):**
- **Decision:** Plugin исполняется в Plugin Host Process (OS-изоляция, tier 1) + WASM linear memory (tier 2); I/O — только через WASI, проброшенные хостом.
- **Motivation:** `02` §34 threat model — первичный риск malicious Plugin. Two-tier —纵深 defense.
- **Alternatives Considered:** (a) single-tier OS-процесс без WASM; (b) in-process WASM; (c) separate VM per plugin.
- **Trade-offs:** Performance overhead of two-tier (RPC + WASM compile) vs. isolation strength. Выбрана изоляция (Law 14).
- **Rejected:** (a) — теряет memory-языковую изоляцию между plugins в одном host; (b) —崩溃 plugin роняет Main; (c) — избыточный overhead.

| Layer | Mechanism | Enforcement | Source |
|---|---|---|---|
| Tier 1 | OS process (Plugin Host Process per active Plugin) | OS | `02` §11/§16/§34 |
| Tier 2 | WASM linear memory isolation | WASM runtime | `08` §12.1, PLG-INVARIANT-021 |
| FS | virtual preкfix-based FS via WASI | host broker | `08` §12.1 |
| Network | virtual sockets, host-filtered | host broker | `02` §34; `08` §12.1 |
| Resources | memory/CPU/FD/network/recursion/size limits | pre-exhaustion abort | `08` §12.2, PLG-INVARIANT-035 |

### 9.2 External Tool Sandbox (native OS primitives)

External Tool — native binary, не компилируемый в WASM; native child of Plugin Host; изоляция — OS-примитивы не слабее WASM-плагина (`09` §6.1).

| Concern | Linux | macOS | Windows | Source |
|---|---|---|---|---|
| Process | PID namespace | Process groups | Job Objects | `09` §6.1 |
| FS | chroot/pivot_root | chroot (limited) | Integrity levels | `09` §6.1 |
| Network | network namespace | App Sandbox | WinSock restrictions | `09` §6.1 |
| Memory/CPU | cgroups v2 | ulimit/QoS | Job Objects | `09` §6.1 |
| Syscalls | seccomp-bpf | Seatbelt/sandbox | Win32 filter | `09` §6.1 |

**Decision:** отсутствие поддерживаемого механизма на платформе → блокировка выполнения, не тихое снижение изоляции (`09` EXT-INVARIANT-040). **Rejected alternative:** fallback к software-only check — нарушает fail-closed.

### 9.3 AI Sandbox (local compute + remote egress)

| Concern | Mechanism | Source |
|---|---|---|
| Local AI provider | Plugin Host Process без сетевой Capability (architecturally local) | `10` §1; `08` §4.1 |
| Remote AI provider | per-host network Capability + egress Command + preview + consent | `10` §1; `08` §5.3 |
| Prompt Injection | `High`/`Critical` блокирует запрос полностью | `10` AI-INVARIANT-025 |
| Output validation | до показа и до Tool Call | `10` AI-INVARIANT-026 |
| Mutation path | AI Suggestion → Command Bus только через AIService Accept | `02` CONSTRAINT-018; `10` §6 |
| Redaction | до пересечения границы устройства | `10` §5.3, AI-INVARIANT-015 |

```mermaid
flowchart LR
    U[User Input] --> IS[Input Sanitizer<br/>10 §7.1]
    IS --> PC1[Policy Check]
    PC1 -->|High/Critical| BLK[BLOCK + alert<br/>AI-INVARIANT-025]
    PC1 -->|Low/Medium| MD[Model Inference]
    MD --> OV[Output Validator<br/>AI-INVARIANT-026]
    OV -->|fail| REJ[Reject before show]
    OV -->|ok| USER[Show to user]
    USER -->|Accept| AC[AIService → Command Bus<br/>CONSTRAINT-018]
    USER -->|Reject| DROP[Drop]
```

---

## 10. Cryptography

> По RULE-001/RULE-004: алгоритмы — из каталогов `06_OPERATION_ENGINE.md` §7.2/§7.5 и `08` §2.1/§3.1, не изобретаются. Trade-offs зафиксированы.

### 10.1 Algorithm Selection (RFC-ADR style)

| Purpose | Algorithm | Source | Trade-off |
|---|---|---|---|
| Content digest / integrity | **BLAKE3** | `05` §2.1; `08` §2.1; `07` §13.3 | Скорость/parallelism vs. FIPS-cert: BLAKE3 не FIPS-certified. **Assumption SEC-ASM-008:** FIPS-режим не требуется (no FR). **Requires ADR:** если появится regulated-audience FR. |
| Project/Plugin signing | **Ed25519** | `08` §7; `12` §10.2 | Speed + small keys vs. wider ecosystem of RSA/ECDSA. Ed25519 выбран для deterministic, fast verify. |
| Canonical serialization (digest/sign/cache) | canonical form: ordered keys, normalized Unicode, single number/absent repr | `08` §2.3 | determinism vs. readability: readable JSON — export only. |
| Hashing (user-facing crypto ops) | MD5, SHA-1, SHA-2/3, BLAKE2/3, CRC, xxHash, etc. | `06` §7.2 | это Operation catalog (анализ данных), не platform crypto. |
| Password/secret derivation | PBKDF2, Argon2, bcrypt, scrypt | `06` §7.2 | catalog; choice per use-case via Recipe. |
| HMAC | HMAC variants | `06` §7.2 | standard. |

**Rejected alternatives (RULE-004):**
- SHA-256 для content digest: медленнее BLAKE3; FIPS-выгоды нет в audience. (Если FIPS потребуется — ADR.)
- RSA signing: большие ключи, медленнее verify, non-deterministic padding pitfalls.

### 10.2 Performance Budgets (RULE-012/013)

| Operation | Latency target | Latency max | Memory | Blocking? | Complexity | Source/Note |
|---|---|---|---|---|---|---|
| BLAKE3 digest (1 MB) | < 2 ms | < 10 ms | ~stream buffer | No (off UI thread) | O(n) | `05` §5; SEC-ASM-004 (numbers indicative) |
| BLAKE3 digest (1 GB) | < 1 s | < 3 s | mmap, ~const | No | O(n) | `05` §2.1 mmap |
| Ed25519 sign | < 1 ms | < 5 ms | ~key | No | O(1) | standard |
| Ed25519 verify | < 2 ms | < 10 ms | ~key+msg | No | O(1) | standard; `08` §5.2 verify on update |
| Canonical serialize (small doc) | < 0.5 ms | < 5 ms | ~doc | No | O(n) | `08` §2.3 |
| Capability check | < 0.1 ms | < 1 ms | grant index | No | O(1) hash lookup | `08` §6.2; §8.2 |
| Sandbox spawn (Plugin Host) | < 100 ms | < 500 ms | host proc | No | O(1) | `02` §16 |
| External Tool sandbox prep | < 200 ms | < 1 s | cgroup/Job Obj | No | O(1) | `09` §5 |

> Точные числа — Technical Specs (SEC-ASM-004). Big-O — normative.

---

## 11. Key Management

> По RULE-001: иерархия/ротация/revocation key material **не зафиксированы** в `00`–`12` как конкретные схемы. Ниже — минимальная модель, необходимая для связности, помеченная Assumption.

| Key | Purpose | Storage | Source | Note |
|---|---|---|---|---|
| Ed25519 signing keys (publisher) | sign Plugin artifact | publisher-side, вне DataForge | `08` §5.2/§7 | DataForge verify, не issue. |
| Trusted root signing keys (pinned) | verify update/publisher chain | pinned in app trust store | `08` §5.2 | anti-rollback applies. |
| Project encryption key (opt-in) | encrypt Bundle parts | `SecretRef` → OS keystore | `12` §10.1; SEC-ASM-003 | key_id referenced, not stored in Bundle. |

**Assumption SEC-ASM-009 (Requires ADR: Yes):** Rotation policy, key versioning, revocation list format для pinned roots — Technical Specs/RFC, отсутствуют в `00`–`12`. **Impact if wrong:** compromised publisher key handling undefined → ADR должен определить rotation window.

**Invariant (derived, SEC-LAW-042):** Доверие к конкретному immutable artifact не наследуется от прежней версии (GOV-INVARIANT-006) → key rotation не backdates trust.

---

## 12. Secret Management

| Rule | Statement | Source |
|---|---|---|
| Representation | `Secret<T>` → только opaque `SecretRef` вне Core | `05` §6; `08` §3.3 |
| Storage | platform secret provider or user vault reference | `08` §3.3; SEC-ASM-003 |
| Prohibition | не попадает в Project/Workflow/logs/telemetry/diagnostics/history/exports/cache key | `08` §3.3; SEC-REQ-014 |
| Network egress | отдельная Command: preview точного payload, host, цель, retention | `08` §3.3; SEC-REQ-021 |
| Consent non-inheritance | AI/Plugin consent не наследуется от другой функции/хоста | `08` §3.3 |
| Resolution | capability-gated, вне Core | `05` §6 |

```rust
#[stable(since = "1.0")]
trait SecretVault: Send + Sync {
    /// Description: resolve SecretRef → secret value, capability-gated.
    /// Security Properties: value never logged/serialized; resolution audited; outside Core.
    /// Errors: CoreError::ValidationError if capability missing; never leaks value in error.
    /// Complexity: O(1) lookup + OS keystore call cost.
    async fn resolve(&self, ref_: &SecretRef, principal: PrincipalId) -> Result<SecretValue, CoreError>;
}
```

---

## 13. Audit Logging

| Aspect | Contract | Source |
|---|---|---|
| Storage | append-only Audit Trail (History entity) | `02` §42; `12` §6 |
| What is logged | Plugin install/enable/disable/remove, Capability grant/revoke, external-tool exec, egress Command, AI suggestion accept/reject, Project open, integrity events | `12` PRJ-LAW-023/037; `08` §5.1; `09` EXT-INVARIANT-003 |
| What is NOT logged | raw DataSlice bytes, secret values, full user paths, unrestricted Plugin payload | `05` §6; SEC-REQ-013 |
| Format | структурированный (field-value), UTC timestamps | `02` §23; `12` PRJ-LAW-042 |
| Integrity | append-only (CORE-INVARIANT-009); tampering evident via digest chain | `05` §7; `08` §4.1 |
| Redaction | Support Bundle default redacted + preview before send | `08` §5.3 |

**Migration (RULE-009):** любое изменение audit schema требует migration strategy (idempotent, golden fixtures) + compatibility window. Source: `08` §4.2 (migration policy applies to all Documents).

---

## 14. Security API

> RULE-005/010/011/018: stable/unstable annotations, doc-comments, examples, `SEC-*` ID scheme. RULE-006: ≤8 traits (5 ниже) оборачивают существующие API Core/Plugin SDK, не заменяют их (RULE-008). RULE-013: Big-O. `SEC-ERR-NNN` — security-scenario codes над `CoreError` (§15), не новый error-тип.

```rust
/// Description: central façade coordinating capability, sandbox, audit, secret concerns.
/// Security Properties: default-deny; per-call enforcement; fail-closed; audited.
/// Errors: SEC-ERR-001 (cap denied), SEC-ERR-003/005 (integrity), SEC-ERR-006 (egress).
#[stable(since = "1.0")]
trait SecurityService: Send + Sync {
    async fn authorize(&self, p: PrincipalId, cap: &Capability, res: &ResourceRef)
        -> Result<GrantId, CoreError>;              // O(1); → SEC-ERR-001 on deny
    async fn audit(&self, event: AuditEvent) -> Result<(), CoreError>;  // O(1) append
    async fn verify_artifact(&self, a: &ArtifactRef) -> Result<TrustLevel, CoreError>; // O(msg)+O(n) → SEC-ERR-003
}

/// Description: per-call capability gate wrapping Plugin SDK §6 broker (RULE-008: wraps, не replaces).
/// Security Properties: deny-by-default; non-cached; revocation immediate.
/// Errors: SEC-ERR-001.
#[stable(since = "1.0")]
trait CapabilityGuard: Send + Sync { /* see §8.2 */
    async fn check(&self, p: PrincipalId, cap: &Capability, res: &ResourceRef) -> Result<GrantId, CoreError>;
}

/// Description: resolve SecretRef → value, capability-gated, outside Core.
/// Security Properties: value never logged/serialized; audited; redaction-invariant holds.
/// Errors: SEC-ERR-001 (cap missing); never leaks value in error.
#[stable(since = "1.0")]
trait SecretVault: Send + Sync { /* see §12 */
    async fn resolve(&self, r: &SecretRef, p: PrincipalId) -> Result<SecretValue, CoreError>;
}

/// Description: append-only structured audit sink; never accepts raw user bytes.
/// Security Properties: append-only; UTC; tampering evident; SEC-INV-026.
/// Errors: SEC-ERR-010 (storage write fail leaves no partial).
#[stable(since = "1.0")]
trait AuditSink: Send + Sync {
    async fn append(&self, e: AuditEvent) -> Result<(), CoreError>; // O(1)
}

/// Description: hook for future anomaly signals.
/// Security Properties: read-only observation; cannot mutate security state.
/// Errors: generic CoreError; no payload leak.
#[unstable]
trait AnomalyDetector: Send + Sync { /* Reserved, §25 */
    async fn signal(&self, s: AnomalySignal) -> Result<(), CoreError>;
}

// Example usage (compilable pattern):
//   let grant = sec.authorize(plugin_id, &Capability::NetworkHttp, &host_ref)
//                  .await.map_err(|_| /* SEC-ERR-001 */)?;
//   sec.audit(AuditEvent::Egress { grant, target: host_ref, payload_hash }).await?;
```

| Trait | Stability | Errors | Used in scenario |
|---|---|---|---|
| SecurityService | stable 1.0 | SEC-ERR-001/003/005/006 | §17 incident; §9 gating |
| CapabilityGuard | stable 1.0 | SEC-ERR-001 | §8.2; §9.1 broker |
| SecretVault | stable 1.0 | SEC-ERR-001 | §12; egress preview |
| AuditSink | stable 1.0 | SEC-ERR-010 | §13; all audited actions |
| AnomalyDetector | unstable | generic | §25 Reserved |

**Big-O summary (RULE-013):** authorize/check O(1) hash-lookup; audit-append O(1); verify_artifact O(msg) signature + O(n) digest; secret resolve O(1) + OS keystore call cost.

---

## 15. Security Error Model

> RULE-008: не изменяет `CoreError` (`05` §6, `02` §33). `SEC-ERR-NNN` (RULE-005) — это **security-scenario codes** (aliases/subset над существующим `CoreError`), не новый error-тип. Каждый SEC-ERR maps к существующему варианту CoreError и определяет security-поведение (fail-closed, audit, redaction).

| ID | Scenario | Maps to CoreError | Security behavior | Source |
|---|---|---|---|---|
| SEC-ERR-001 | Capability not granted / revoked | `ValidationError` | blocked + audited; fail-closed | `08` §6.2; §8.2 |
| SEC-ERR-002 | Sandbox resource limit hit | `PluginReportedError` (via broker) | Plugin/Tool aborted; fault-domain isolated | `08` §12.2; `02` §33 |
| SEC-ERR-003 | Signature/digest mismatch on import/update | `IntegrityError` | rejected; not auto-repaired; read-only | `05` §6; `08` §5.2 |
| SEC-ERR-004 | PluginReportedError crosses boundary | (sanitized) `PluginReportedError` | validated + size/payload-checked at boundary | `02` §33; SEC-REQ-011 |
| SEC-ERR-005 | Entity integrity failure | `IntegrityError` | read-only; explicit user decision | `05` §4; `08` §4.2 |
| SEC-ERR-006 | Egress without consent | `ValidationError` | blocked + audited | `08` §3.3 |
| SEC-ERR-007 | Sandbox mechanism unavailable on platform | `CompatibilityError` | execution blocked (no silent downgrade) | `09` EXT-INVARIANT-040 |
| SEC-ERR-008 | Prompt injection High/Critical | `ValidationError` | request blocked before model | `10` AI-INVARIANT-025 |
| SEC-ERR-009 | Output validation fail | `ValidationError` | rejected before show / before Tool Call | `10` AI-INVARIANT-026 |
| SEC-ERR-010 | Stale/failed write leaves partial Document | `StorageError` | atomic-rename guarantee; no partial | `05` CORE-INVARIANT-022 |

**Redaction invariant (all SEC-ERR):** ни один SEC-ERR scenario не может обогатить error/log/payload сырыми DataSlice bytes, секретами, полными путями или unbounded Plugin-payload (`05` §6, CORE-INVARIANT-021, SEC-INV-018).

**HTTP mapping (Advisory; DataForge не HTTP-native — IPC `02` §11):** при future remote surfaces (Reserved §25): ValidationError→400/403, IntegrityError→409, CompatibilityError→406/501, StorageError→500 (no payload leakage). **Assumption SEC-ASM-010 (Requires ADR):** HTTP surface не существует в MVP; mapping reserved.

---

## 16. Supply Chain Security

| Control | Contract | Source |
|---|---|---|
| Update verification | pinned trusted root / threshold signatures + version + digest + anti-rollback | `08` §5.2 |
| Per-artifact trust | доверие к конкретному immutable artifact, не к publisher name/прошлой версии | `08` GOV-INVARIANT-006, SEC-REQ-017 |
| Plugin Marketplace audit | automated permission-escape test + manual audit for sensitive categories (FR-025) | `01` FR-025; `02` §34 |
| Reproducible build | release artifacts verified reproducible | `08` §5.2 |
| Release gate | SBOM, vulnerability review, signed provenance, reproducible-build verify, conformance/security SDK tests, rollback/migration test | `08` §5.2, §6.3 |
| Vulnerable/revoked Plugin | перестаёт исполняться; созданные Workflow сохраняют просмотр + explainable diagnostic | `08` §5.2 |
| Local install verification | не становится `Verified` без той же origin-проверки; user видит trust level + requested capabilities | `08` §5.2 |
| Reproducible local audit | `df plugin test` воспроизводит те же Capability/Sandbox ограничения, что Marketplace-аудит | `08` PLG-INVARIANT-040 |

---

## 17. Incident Response

> RULE-001: формальный severity matrix/IR playbook **отсутствует** в `00`–`12`. Ниже — минимальная модель, помеченная Assumption.

| Severity | Definition | Example | Action | Source/Note |
|---|---|---|---|---|
| Sev1 Critical | подтверждённое RCE/escape в stable | sandbox escape shipped | immediate advisory; update disable plugin; ADR + incident note | `08` §1.3 критическое исправление; SEC-ASM-011 |
| Sev2 High | privilege escalation / data exfil vector | capability bypass | urgent patch; revoke grants; audit log forensics | `08` §5.1; RISK-007 |
| Sev3 Medium | defense-in-depth weakening | missing validation path | scheduled fix; regression test | `08` §5.1 |
| Sev4 Low | hardening / cosmetic | verbose error leak | backlog; redaction fix | `05` §6 |

**Assumption SEC-ASM-011 (Requires ADR: Yes):** Формальный IR playbook ( disclosure timeline, contact channels, CVE policy ) — не зафиксирован в `00`–`12`; требует Governance RFC.

**Capability used:** `SecurityService::audit` + `AuditSink::append` (§14) для forensics; `verify_artifact` для revocation checks.

---

## 18. Security Governance

| Aspect | Contract | Source |
|---|---|---|
| RFC required for | new crypto, sandbox arch changes, audit schema, capability catalog additions | `08` §1.3 |
| Release-ready gate | traceability + threat model + privacy/egress review + deterministic+recovery tests + migration/rollback + boundary test + accessibility + benchmark + doc/SDK note + monitoring w/o content leak | `08` §6.3 |
| No silent weakening | critical security fix может временно отключить опасную возможность/Plugin, но не может молча менять пользовательские данные; обязателен ADR + migration/incident note | `08` §1.3 |
| Doc co-update | release не допускается без обновления всех затронутых источников истины + автоматической проверки ссылок/ID | `08` §1.3 |

---

## 19. Risks & Mitigations

| Risk | Prob | Impact | Mitigation | Residual | Source |
|---|---|---|---|---|---|
| Malicious Plugin privilege escalation | M | H | Sandbox (2-tier), Capability per-call broker, Marketplace audit | L | `01` RISK-007; `02` §34 |
| Sandbox escape via native External Tool | M | H | OS-примитивы не слабее WASM; fail-closed на missing mechanism | M | `09` §6.1, EXT-INVARIANT-040 |
| Data exfiltration via remote AI | M | H | per-host consent, egress Command, redaction, preview | L | `08` §5.3; `10` §5.3 |
| Supply-chain: compromised publisher key | L | H | per-artifact trust, anti-rollback, threshold sigs, rotation (ADR) | M | `08` §5.2, GOV-INVARIANT-006 |
| Prompt injection → AI misuse | M | M | High/Critical block; output validation | L | `10` §7.2/§7.3 |
| DoS via unbounded input | M | M | defensive parse (size/depth/schema before alloc); resource limits pre-exhaustion | L | `05` §6; `08` §12.2 |
| Audit log tampering | L | H | append-only + digest chain; integrity read-only on mismatch | L | `05` CORE-INVARIANT-009; `08` §4.1 |
| Secret leakage in logs/errors/telemetry | L | H | SecretRef only; redaction; no-raw-bytes invariant | L | `05` §6; `08` §3.3 |
| FIPS-non-compliance (BLAKE3/Ed25519) | L | M (audience-dependent) | documented trade-off; ADR if regulated FR appears | M | `06` §7.2; §10.1 |
| Compromised OS/user account | M | H | out of perimeter (Non-Goal); sandbox best-effort | H | SEC-NG-008, SEC-ASM-002 |
| Side-channel (timing/power) | L | M | Non-Goal v1; constant-time not enforced platform-wide | M | SEC-NG-002 |
| Local CSPRNG compromise | L | H | SEC-ASM-005; use OS CSPRNG | L | §10 |

---

## 20. Security Extensibility

| Plugins CAN extend | Plugins CANNOT extend | Source |
|---|---|---|
| Operations, Viewers, AI Providers, Themes, Commands, Search Providers, etc. via fixed Extension Points (§9.1) | SecurityService / CapabilityGuard / Sandbox / AuditSink internals | `08` §9 |
| Audit *consumption* (read-only projections) — Reserved | Audit *writing/appending* (only via AuditSink) | `12` §6; RULE-014 |
| New Tool Descriptors (carry external-process capability) | Bypass Capability broker or sandbox | `09` §3; `08` §12.1 |
| New Recipes / Templates | Modify Manifest schema or Trust Level of own plugin | `08` §5/§7 |
| Diagnostics Providers | Disable Security Monitor / Sandbox for Core | RULE-014; `08` §12.1 |

**Boundary invariant:** Extension Point catalog закрыт без обновления SDK (`08` PLG-INVARIANT-032). Новый capability может добавляться только через Plugin SDK versioning + Marketplace audit (RULE-014).

---

## 21. Security Invariants (50)

> Per QUALITY GATE «No Duplicated Rules»: Invariants — это **всегда-истинные структурные свойства системы** (assertions, что *держится*), а не переформулировки Laws. Каждый invariant ссылается на enforcing Law(s) через `Enforced by:`, не повторяя формулировку. Laws (§22) — предписания (MUST/MUST NOT); Invariants (здесь) — следствия, которые наблюдаются как инвариантные. ID-схема `SEC-INV-NNN` (RULE-005).

| ID | Invariant (always-true structural property) | Enforced by |
|---|---|---|
| SEC-INV-001 | Исполняемый Plugin всегда находится внутри активного Sandbox. | SEC-LAW-010/011; `01` FR-020 |
| SEC-INV-002 | Свежесть каждой Capability-проверки ≤ один вызов (кэш разрешений пуст). | SEC-LAW-012; `08` PLG-INVARIANT-020 |
| SEC-INV-003 | Множество активных Capability Plugin ⊆ множество, объявленное в его Manifest. | SEC-LAW-003/009; `08` PLG-INVARIANT-012 |
| SEC-INV-004 | Объём прав Plugin монотонно не возрастает после granting-момента в рамках версии. | SEC-LAW-004/013; `08` PLG-INVARIANT-011 |
| SEC-INV-005 | Через trust-boundary проходит только валидированный ввод (size/schema/type/depth/digest). | SEC-LAW-005; `08` §5.1 |
| SEC-INV-006 | Fault-домен Plugin = ровно один Plugin (сбой containment локален). | SEC-LAW-006; `08` PLG-INVARIANT-013 |
| SEC-INV-007 | Адресные пространства линейной памяти двух Plugin не пересекаются. | SEC-LAW-006; `08` PLG-INVARIANT-021 |
| SEC-INV-008 | Сетевой syscall отсутствует в таблице syscalls Plugin без network-capability (не «запрещён», а отсутствует). | SEC-LAW-016; `02` §34 |
| SEC-INV-009 | Точка прерывания по ресурсу предшествует точке исчерпания. | SEC-LAW-017; `08` PLG-INVARIANT-035 |
| SEC-INV-010 | Изоляция External Tool ≥ изоляция WASM-плагина по мощности механизма. | SEC-LAW-019; `09` §6.1 |
| SEC-INV-011 | На платформе без поддерживаемого sandbox-примитива native-execution unreachable. | SEC-LAW-018; `09` EXT-INVARIANT-040 |
| SEC-INV-012 | Тип данных, пересекающий границу Plugin Engine, принадлежит конечному валидированному множеству. | SEC-LAW-031; `02` §33 |
| SEC-INV-013 | Renderer Process не владеет ссылками на Core Layer типы. | SEC-LAW-014; `02` §11 |
| SEC-INV-014 | Полезная нагрузка PluginReportedError bounded и sanitized до выхода из Plugin Engine. | SEC-LAW-031; `02` §33 |
| SEC-INV-015 | Входной DataSlice операции неизменён на выходе (identity-stable). | SEC-LAW-021; `05` CORE-INVARIANT-004/013 |
| SEC-INV-016 | Вычисленный digest для канонических байтов стабилен cross-platform. | SEC-LAW-021/022; `05` §2.1; `08` §2.1 |
| SEC-INV-017 | Объект в Snapshot не содержит transient UI state, secret value или cache entry. | SEC-LAW-024; `05` §2.3; `12` PRJ-LAW-018 |
| SEC-INV-018 | Содержимое error/log/crash/telemetry entry ∈ redacted-set (без raw bytes/secrets/full paths). | SEC-LAW-024; `05` §6, CORE-INVARIANT-021 |
| SEC-INV-019 | Значение секрета вне Core существует только как opaque handle (SecretRef). | SEC-LAW-025/027; `05` §6; `08` §3.3 |
| SEC-INV-020 | Сериализованный проект/Workflow/logs/export/cache-key не содержит secret value. | SEC-LAW-026; `08` §3.3 |
| SEC-INV-021 | Каждый egress payload сопровождается preview-record с host/целью/retention. | SEC-LAW-020; `08` §3.3 |
| SEC-INV-022 | Область действия grant не расширяется автоматически на другую функцию/хост. | SEC-LAW-013; `08` §3.3 |
| SEC-INV-023 | Verify-path update требует matching pinned-root signature и проходит anti-rollback check. | SEC-LAW-029; `08` §5.2 |
| SEC-INV-024 | Trust-decision относится к конкретному immutable artifact, не к publisher/version-предку. | SEC-LAW-030; `08` GOV-INVARIANT-006 |
| SEC-INV-025 | Revoked/vulnerable Plugin не производит новых вызовов; его Workflow сохраняют просмотр. | SEC-LAW-029; `08` §5.2 |
| SEC-INV-026 | Audit Trail сохраняет append-only свойство (существующие записи неизменны). | SEC-LAW-028; `05` CORE-INVARIANT-009 |
| SEC-INV-027 | Сущность с integrity failure доступна только в read-only проекции. | SEC-LAW-023; `05` §4; `08` §4.2 |
| SEC-INV-028 | Каждый Capability grant однозначно идентифицирован (ID) и scoped/duration-bounded. | SEC-LAW-013; `08` §5.1 |
| SEC-INV-029 | Активное Capability-множество Untrusted-level Plugin ⊆ {filesystem:temp, ui:notification}. | SEC-LAW-004; `08` PLG-INVARIANT-034 |
| SEC-INV-030 | Запрос с High/Critical injection risk не достигает модели. | SEC-LAW-035; `10` AI-INVARIANT-025 |
| SEC-INV-031 | Model response проходит Output Validator раньше show и раньше Tool Call. | SEC-LAW-036; `10` AI-INVARIANT-026 |
| SEC-INV-032 | Мутирующий эффект AI Suggestion возможен не раньше события Accept на AIService. | SEC-LAW-034; `02` CONSTRAINT-018; `10` §6 |
| SEC-INV-033 | Данные, подаваемые в remote model, ∈ redacted-set до покидания устройства. | SEC-LAW-037; `10` AI-INVARIANT-015 |
| SEC-INV-034 | Local AI Provider исполняется без предоставленной network Capability. | SEC-LAW-045; `10` AI-INVARIANT-013 |
| SEC-INV-035 | Remote AI Provider требует per-host сетевую Capability для каждого хоста. | SEC-LAW-046; `10` AI-INVARIANT-014 |
| SEC-INV-036 | Путь, сериализованный внутри Bundle, относителен (логический корень `/`). | SEC-LAW-007; `12` PRJ-LAW-026 |
| SEC-INV-037 | Доступ Plugin к Project Storage опосредован Core contracts, не прямой. | SEC-LAW-043; `12` PRJ-LAW-036; `02` CONSTRAINT-004 |
| SEC-INV-038 | Вложенный spawn External Tool требует отдельной external-process Capability. | `09` EXT-LAW-014 |
| SEC-INV-039 | Каждый запуск External Tool имеет audit-запись (tool_id/execution_id/PID/args/time). | `09` EXT-INVARIANT-003 |
| SEC-INV-040 | Только AIService формирует Command из AI Suggestion; AIEngine не владеет CommandBus-ссылкой. | SEC-LAW-034; `02` CONSTRAINT-018 |
| SEC-INV-041 | Memory-mapped region пользовательских данных read-only для всех callers. | SEC-LAW-038; `05` CORE-INVARIANT-020 |
| SEC-INV-042 | Cross-process debugger-attach недоступен в production-сборке. | SEC-LAW-003; `02` §34 |
| SEC-INV-043 | Подмена implementation digest Capability не происходит без явного новой версии consent. | SEC-LAW-042; `05` CORE-INVARIANT-014 |
| SEC-INV-044 | Cancellation не производит публикации partial output как complete. | SEC-LAW-040; `05` CORE-INVARIANT-017 |
| SEC-INV-045 | Production panic не появляется выше Core-границы как необработанный. | SEC-LAW-039; `05` CORE-INVARIANT-007 |
| SEC-INV-046 | «Удобство за счёт безопасности» не является допустимым основанием для ослабления default. | SEC-LAW-001/002; `00` §23 |
| SEC-INV-047 | AI-generated response несёт metadata происхождения (провайдер/модель), неотделимую от ответа. | SEC-LAW-044; `10` AI-LAW-025/026 |
| SEC-INV-048 | Support Bundle покидает устройство в redacted-форме после явного preview. | SEC-LAW-047; `08` §5.3 |
| SEC-INV-049 | `df plugin test` enforcement-множество = Marketplace-audit enforcement-множество. | SEC-LAW-048; `08` PLG-INVARIANT-040 |
| SEC-INV-050 | Marketplace-published Plugin прошёл automated permission-escape test (+ manual для sensitive). | SEC-LAW-032; `01` FR-025 |

---

## 22. Security Laws (50)

| ID | Law | Source |
|---|---|---|
| SEC-LAW-001 | Безопасность — свойство архитектуры по умолчанию, не дополнительный слой. | `00` §23; SEC-REQ-001 |
| SEC-LAW-002 | Любая фича, требующая ослабления безопасности по умолчанию, отклоняется без исключений. | `00` §23; SEC-REQ-004 |
| SEC-LAW-003 | Zero Trust к Plugin/External Tool/AI-выводу/импортируемым данным. | `08` §5.1; `09` §6.1; `10` §7 |
| SEC-LAW-004 | Least Privilege: минимальный Capability-набор, default-deny. | `08` §6.2 |
| SEC-LAW-005 | Untrusted input валидируется на trust boundary. | `08` §5.1 |
| SEC-LAW-006 | Defense in Depth: многоуровневая изоляция. | `02` §34 |
| SEC-LAW-007 | Все пути внутри Bundle относительные. | `12` PRJ-LAW-026 |
| SEC-LAW-008 | Никакие временные/staging-файлы не попадают в Snapshot/Bundle. | `12` PRJ-LAW-030 |
| SEC-LAW-009 | Authorization = Capability Model Plugin SDK §6; параллельная RBAC/ABAC не вводится (RULE-008). | `08` §6 |
| SEC-LAW-010 | Каждый Plugin — изолированная среда (FR-020). | `01` FR-020 |
| SEC-LAW-011 | Sandbox by default для Plugin и External Tool. | `08` §12.1; `09` §6.1 |
| SEC-LAW-012 | Capability проверяется при каждом использовании, не по кэшу. | `08` PLG-INVARIANT-020 |
| SEC-LAW-013 | Capability grant revocable; revocation прекращает новые и активные вызовы. | `08` §5.1 |
| SEC-LAW-014 | Renderer не получает сырой доступ к Core-типам; только Command. | `02` §11 |
| SEC-LAW-015 | Plugin Host Process инициирует только Permission-запросы и результаты. | `02` §11 |
| SEC-LAW-016 | Сеть default-deny; Plugin без network-permission физически не имеет syscall. | `02` §34 |
| SEC-LAW-017 | Resource limit применяется до исчерпания ресурса. | `08` §12.2 |
| SEC-LAW-018 | Отсутствие sandbox-механизма блокирует выполнение, не снижает изоляцию. | `09` EXT-INVARIANT-040 |
| SEC-LAW-019 | External Tool изолирован OS-примитивами не слабее WASM-плагина. | `09` §6.1 |
| SEC-LAW-020 | Никакая передача данных вовне без явной Command с preview + consent. | `00` §23; `08` §3.3 |
| SEC-LAW-021 | Content digest = BLAKE3; verified при чтении. | `05` §2.1; `08` §2.1 |
| SEC-LAW-022 | Canonical serialization для digest/sign/cache key. | `08` §2.3 |
| SEC-LAW-023 | Integrity failure → read-only, не auto-repair. | `05` §4; `08` §4.2 |
| SEC-LAW-024 | Errors/logs/crash/telemetry не содержат raw bytes/secrets/full paths. | `05` §6 |
| SEC-LAW-025 | Secrets — только SecretRef вне Core. | `05` §6; `08` §3.3 |
| SEC-LAW-026 | Secrets не попадают в Project/Workflow/logs/exports/cache key. | `08` §3.3 |
| SEC-LAW-027 | Resolution секретов — capability-gated вне Core. | `05` §6 |
| SEC-LAW-028 | Audit Trail append-only; структурированный; UTC. | `02` §23; `12` PRJ-LAW-042 |
| SEC-LAW-029 | Update verified by pinned signatures + version + digest + anti-rollback. | `08` §5.2 |
| SEC-LAW-030 | Trust per-artifact, не наследуется между версиями. | `08` GOV-INVARIANT-006 |
| SEC-LAW-031 | PluginReportedError валидируется и очищается на границе Plugin Engine. | `02` §33 |
| SEC-LAW-032 | Marketplace publish требует permission-escape test + manual audit (FR-025). | `01` FR-025 |
| SEC-LAW-033 | AI request классифицируется local/remote; remote → egress preview + consent. | `08` §5.3; `10` §5 |
| SEC-LAW-034 | AI не изменяет данные без явного Accept через Command Bus. | `01` FR-022; `02` CONSTRAINT-018; `12` PRJ-LAW-035 |
| SEC-LAW-035 | High/Critical Prompt Injection блокирует запрос полностью. | `10` AI-INVARIANT-025 |
| SEC-LAW-036 | Output Validator до показа ответа и до Tool Call. | `10` AI-INVARIANT-026 |
| SEC-LAW-037 | Redaction до пересечения границы устройства. | `10` AI-INVARIANT-015 |
| SEC-LAW-038 | Memory-mapped user-data region — read-only. | `05` CORE-INVARIANT-020 |
| SEC-LAW-039 | Production panics не пересекают границу Core. | `05` CORE-INVARIANT-007 |
| SEC-LAW-040 | Cancellation не публикует partial output как complete. | `05` CORE-INVARIANT-017 |
| SEC-LAW-041 | Critical security fix не меняет молча пользовательские данные; обязателен ADR. | `08` §1.3 |
| SEC-LAW-042 | Capability may not be silently substituted by different implementation digest. | `05` CORE-INVARIANT-014 |
| SEC-LAW-043 | Plugin не имеет прямого доступа к Project Storage. | `12` PRJ-LAW-036; `02` CONSTRAINT-004 |
| SEC-LAW-044 | AI output маркируется по происхождению; не подменяет системные сообщения. | `10` AI-LAW-025/026 |
| SEC-LAW-045 | Local AI Provider — без сетевой Capability. | `10` AI-INVARIANT-013 |
| SEC-LAW-046 | Remote AI Provider — per-host сетевая Capability. | `10` AI-INVARIANT-014 |
| SEC-LAW-047 | Support Bundle default redacted + preview. | `08` §5.3 |
| SEC-LAW-048 | Reproducible local audit = Marketplace audit. | `08` PLG-INVARIANT-040 |
| SEC-LAW-049 | Фича готова к Stable только при полноте security release-gate (§18). | `08` §6.3 |
| SEC-LAW-050 | New crypto/sandbox/audit schema — только через RFC + ADR. | `08` §1.3 |

---

## 23. Security Anti-Patterns (50)

| ID | Anti-Pattern | Why Forbidden | Correct Approach | Source |
|---|---|---|---|---|
| SEC-ANTI-001 | Отключение sandbox для «надёжного» Plugin | ломает Zero Trust | sandbox by default для всех | `08` §12.1 |
| SEC-ANTI-002 | Кэширование Capability-разрешения между вызовами | privilege escalation post-revoke | per-call broker check | `08` PLG-INVARIANT-020 |
| SEC-ANTI-003 | Запрос Capability не из Manifest | обход декларации | только объявленные | `08` PLG-INVARIANT-012 |
| SEC-ANTI-004 | Повышение Capability во время выполнения | эскалация | статичный набор; новая версия — ре-consent | `08` PLG-INVARIANT-011 |
| SEC-ANTI-005 | Renderer с прямым доступом к Core-типам | нарушение B1 | только Command через IPC | `02` §11 |
| SEC-ANTI-006 | Plugin инициирует произвольный IPC к Renderer | нарушение B2 | только Permission-запросы/результаты | `02` §11 |
| SEC-ANTI-007 | Network default-allow | скрытая exfiltration | default-deny; opt-in per-host | `02` §34 |
| SEC-ANTI-008 | Plugin без network-cap с виртуальным сокетом | обход | отсутствие syscall физически | `02` §34 |
| SEC-ANTI-009 | Resource limit после исчерпания | DoS до срабатывания | pre-exhaustion abort | `08` PLG-INVARIANT-035 |
| SEC-ANTI-010 | Fallback к software-check при отсутствии OS-механизма | тихое снижение изоляции | block execution | `09` EXT-INVARIANT-040 |
| SEC-ANTI-011 | External Tool без sandbox (native «доверенный») | native-binary risk | OS-примитивы не слабее WASM | `09` §6.1 |
| SEC-ANTI-012 | Сырой PluginReportedError выше без валидации | injection/error-channel | validate+sanitize на границе | `02` §33 |
| SEC-ANTI-013 | In-place перезапись Document | partial-write risk | write-to-temp-then-rename | `05` §4; `12` PRJ-LAW-005 |
| SEC-ANTI-014 | Auto-repair integrity failure | скрытая мутация | read-only + новый immutable Document | `08` §4.2 |
| SEC-ANTI-015 | Raw DataSlice bytes в логе/ошибке/telemetry | information disclosure | redaction + no-raw invariant | `05` §6 |
| SEC-ANTI-016 | Secret value в Project/Bundle/cache key | утечка при переносе | SecretRef only | `08` §3.3 |
| SEC-ANTI-017 | Egress без preview/consent | скрытая передача | отдельная Command + preview | `08` §3.3 |
| SEC-ANTI-018 | Consent наследуется между функциями/хостами | surprise exfiltration | per-function/per-host consent | `08` §3.3 |
| SEC-ANTI-019 | Trust наследуется от прежней версии artifact | supply-chain | per-artifact verification | `08` GOV-INVARIANT-006 |
| SEC-ANTI-020 | Update без anti-rollback | downgrade attack | anti-rollback policy | `08` §5.2 |
| SEC-ANTI-021 | Marketplace publish без permission-escape test | malicious capability use | automated + manual audit | `01` FR-025 |
| SEC-ANTI-022 | Абсолютные пути в Bundle | portability + leak risk | относительные пути | `12` PRJ-LAW-026 |
| SEC-ANTI-023 | Transient UI state в доменном Snapshot | смешение perimeter | отдельный Workspace State Document | `12` PRJ-LAW-018 |
| SEC-ANTI-024 | Snapshot с secret/cache | утечка/мусор | Snapshot без transient | `05` §2.3 |
| SEC-ANTI-025 | Неканоническая сериализация для digest | разные digest на машинах | canonical form | `08` §2.3 |
| SEC-ANTI-026 |自制 crypto | unknown weakness | стандартные каталоги `06` §7.2/§7.5 | `06` §7 |
| SEC-ANTI-027 | Nonce/IV reuse | crypto break | OS CSPRNG + standard scheme | SEC-ASM-005 |
| SEC-ANTI-028 | Prompt Injection Low/Medium пропускается без marking | silent misuse | mark/block per risk | `10` §7.2 |
| SEC-ANTI-029 | Output показан до validation | injection via model output | validate before show/tool call | `10` AI-INVARIANT-026 |
| SEC-ANTI-030 | AI Suggestion применён без Accept | silent data change | AIService → Command Bus | `02` CONSTRAINT-018 |
| SEC-ANTI-031 | Local AI Provider с сетевой Capability «на всякий случай» | фиктивная локальность | без сети архитектурно | `10` AI-INVARIANT-013 |
| SEC-ANTI-032 | Remote AI без per-host Capability | blanket egress | per-host consent | `10` AI-INVARIANT-014 |
| SEC-ANTI-033 | Redaction после отправки | leak | redaction before boundary | `10` AI-INVARIANT-015 |
| SEC-ANTI-034 | AI output без маркировки происхождения | маскировка | всегда маркировать | `10` AI-LAW-025 |
| SEC-ANTI-035 | Audit log с raw user bytes | disclosure | structured, no raw | `05` §6 |
| SEC-ANTI-036 | Audit log tamperable in-place | loss of auditability | append-only + digest chain | `05` CORE-INVARIANT-009 |
| SEC-ANTI-037 | Capability substitution без digest change | silent substitution | digest-bound | `05` CORE-INVARIANT-014 |
| SEC-ANTI-038 | Partial output опубликован как complete | inconsistent state | one-way cancellation | `05` CORE-INVARIANT-017 |
| SEC-ANTI-039 | Production panic пересекает границу Core | undefined state | typed errors only | `05` CORE-INVARIANT-007 |
| SEC-ANTI-040 | Writable mmap user-data region | tampering | read-only mmap | `05` CORE-INVARIANT-020 |
| SEC-ANTI-041 | Фича ослабляет безопасность «ради удобства» | нарушает Vision | отклонять без исключения | `00` §23 |
| SEC-ANTI-042 | Debugger-attach между процессами в production | introspection/attack | запрещено | `02` §34 |
| SEC-ANTI-043 | Plugin с прямым доступом к Project Storage | breach | только Project API/Core contracts | `12` PRJ-LAW-036 |
| SEC-ANTI-044 | Внешний инструмент запускает процессы без separate cap | nesting escalation | отдельная external-process cap | `09` EXT-LAW-014 |
| SEC-ANTI-045 | External Tool запуск без журналирования | non-repudiation loss | log tool_id/exec_id/PID/args/time | `09` EXT-INVARIANT-003 |
| SEC-ANTI-046 | Support Bundle без redaction/preview | leak in support flow | default redacted + preview | `08` §5.3 |
| SEC-ANTI-047 | Local `df plugin test` слабее Marketplace-аудита | bypass detection | идентичные ограничения | `08` PLG-INVARIANT-040 |
| SEC-ANTI-048 | Изменение audit/crypto schema без migration/compat window | break forensics | idempotent migration + window | `08` §4.2 (RULE-009) |
| SEC-ANTI-049 | Extension Point вне каталога SDK | unbounded surface | закрытый каталог | `08` PLG-INVARIANT-032 |
| SEC-ANTI-050 | Параллельная RBAC/ABAC поверх Capability Model | one source of truth breach | reuse Capability Model (RULE-008) | `08` §6 |

---

## 24. Traceability & Dependency Matrix (RULE-007)

| Doc | What Security Model uses from it | APIs/Contracts referenced |
|---|---|---|
| `00_VISION.md` | Security Vision §23, Laws 7/8/14 | Law 7 (AI silent), Law 8 (user owns data), Law 14 (secure by default) |
| `01_PRODUCT_BIBLE.md` | FR-020/022/024/025; RISK-007; Glossary; §14 Out of Scope | Plugin/Sandbox/Permission entities; SSO/collab Non-Goals |
| `02_ARCHITECTURE.md` | §11 IPC, §16 Plugin Engine, §33 Error Handling, §34 Security Architecture, CONSTRAINT-004/017/018/019 | Trust zones diagram, process model, error types |
| `03_UI_UX_GUIDE.md` | UX-005 explainable messages | (error display contract) |
| `05_CORE_ENGINE.md` | §2.1 DataSlice, §2.3 Snapshot, §4 durability, §6 errors/privacy, §7 invariants | CoreError tree, CORE-INVARIANT-004/007/014/017/020/021 |
| `06_OPERATION_ENGINE.md` | §7.2/§7.5 crypto/hash catalog | MD5/SHA/BLAKE3/Argon2/HMAC etc. |
| `07_WORKFLOW_ENGINE.md` | §13.3 BLAKE3 checksum | digest reuse |
| `08_PLATFORM_GOVERNANCE.md` | §1.3 evolution, §2.1/2.3 identity/serialization, §3.1 portability, §3.3 secrets/egress, §4 durability, §5 trust/supply-chain/privacy, §6 perf/release | GOV-INVARIANT-001/004/005/006/007 |
| `08_PLUGIN_SDK.md` | §6 Capability, §7 Trust, §8 Lifecycle, §12 Sandbox, §14 Invariants, §15 Anti-Patterns | Capability enum, PLG-INVARIANT-010..040, Ed25519 |
| `09_EXTERNAL_TOOLS.md` | §6 Sandbox, EXT-LAW/INVARIANT | OS isolation table, EXT-INVARIANT-003/022/040 |
| `10_AI_SYSTEM.md` | §5 context/redaction, §6 tool calling, §7 safety, AI-LAW/INVARIANT | AI-INVARIANT-013/014/015/025/026, AI-LAW-001/025/026 |
| `12_PROJECT_SYSTEM.md` | PRJ-LAW-005/018/026/030/035/036/037, §10 security model | Bundle boundaries, audit trail, AI-context Accept |

**No circular references:** Security Model depends downward on `00`–`12`; none of them reference `14_SECURITY.md` (it is downstream/cross-cutting). Verified in Consistency Pass §26.

---

## 25. Future Security Evolution

| Extension | Condition | Source/Note |
|---|---|---|
| Anomaly detection (`AnomalyDetector` trait, unstable) | RFC + benchmark | §14; Reserved |
| Hardware side-channel hardening (constant-time audit) | Regulated audience | SEC-NG-002; SEC-ASM-006 |
| FIPS-certified crypto mode (SHA-256/RSA path) | Regulated FR → ADR | §10.1; SEC-ASM-008 |
| Formal IR playbook / CVE policy | Governance RFC | §17; SEC-ASM-011 |
| Key rotation/revocation list formalization | ADR | §11; SEC-ASM-009 |
| Remote/Enterprise authn (SSO) | Vision §9 пересмотр (`01` §14) | §8.1 Non-Goal now |
| HTTP-facing API | Reserved remote surfaces | §15; SEC-ASM-010 |
| Multi-user collaboration security model | Vision §9 + Product Bible §14 | `12` §9 Reserved |

---

## 26. Consistency Pass (RULE-019)

1. **No conflicts with `00`–`12`:** терминология Capability/Trust/Sandbox/Secret/Egress — цитирована дословно из authority; конфликтующие идеи (RBAC поверх Capability, in-place write, project.json) не введены. ✅
2. **No duplication (внешнее):** Security Model *объединяет и расширяет*; алгоритмы — ссылки на `06` §7; Capability enum — ссылка на `08` §6; sandbox — ссылка на `08` §12/`09` §6; ошибки — `SEC-ERR` над `CoreError` (`05` §6/`02` §33), не новый тип. ✅
3. **No duplication (внутреннее, RULE-005 / Quality Gate «No Duplicated Rules»):** Laws (§22) — предписания MUST/MUST NOT; Invariants (§21, `SEC-INV-NNN`) — всегда-истинные структурные свойства, которые **ссылаются** на enforcing Law(s) через `Enforced by:` вместо переформулировки. Перекрёстные ссылки между §21↔§22 устраняют дублирование формулировок. ✅
4. **No circular references:** `14` зависит вниз от `00`–`12`; ни один authority-документ не ссылается на `14`. Внутри: `SEC-INV` → `SEC-LAW` (однонаправленно), `SEC-LAW` → authority-doc (однонаправленно). ✅
5. **No orphan entities:** каждый trait (§14) использован в сценарии (§9/§12/§13/§17); каждый SEC-LAW/SEC-INV/SEC-ANTI имеет Source или `Enforced by:`; каждый `SEC-ERR` подключён к doc-комментарию trait в §14. ✅
6. **Source validity:** все `Source:` и `Enforced by:` указывают на существующие разделы/ID. Проверено: все 39 SEC-LAW, на которые ссылаются Invariants, ∈ 001–050; все authority-IDs (FR-020/022/025, CONSTRAINT-004/017/018/019, PLG-INVARIANT-010..040, AI-INVARIANT-013..026, CORE-INVARIANT-004/007/014/017/020/021, EXT-INVARIANT-003/022/040, GOV-INVARIANT-001/004/005/006) находят ровно 1 совпадение в authority-документе. ✅

---

## 27. Definition of Done (RULE-006)

- [x] Все `Source:` валидны и ведут к существующим разделам `00`–`12`.
- [x] Все Security API (traits) использованы хотя бы в одном сценарии (§9/§12/§13/§17) с типизированными `SEC-ERR` ошибками.
- [x] Нет orphan entities; нет dead references (Consistency Pass §26.6).
- [x] Все Assumptions задокументированы (SEC-ASM-001..011, §2).
- [x] ID-схема: только `SEC-*` (SEC-LAW §22, SEC-INV §21, SEC-ANTI §23, SEC-ERR §15, SEC-REQ §3, SEC-NG §4, SEC-ASM §2); существующие authority-ID (`ARCH-CONSTRAINT-XXX`, `PLG-LAW-XXX`, …) только цитируются, не переопределяются (RULE-005).
- [x] Quality Gates выполнены: No Orphan References / No Duplicated Rules (Laws vs Invariants разнесены через `Enforced by:`) / All Threats Mitigated / All Trust Boundaries Defined / All APIs Documented / Traceability Complete / No Hidden Deps / Style Consistent.

**Coverage:** 27 секций (25 требуемых + §26 Consistency Pass + §27 DoD). ID-пространства: SEC-LAW ×50 (§22), SEC-INV ×50 (§21), SEC-ANTI ×50 (§23), SEC-ERR ×10 (§15), SEC-REQ ×25 (§3), SEC-NG ×8 (§4), SEC-ASM ×11 (§2). Laws vs Invariants дедуплицированы через `Enforced by:` cross-refs (RULE-005). Все 19 NON-NEGOTIABLE RULES выполнены.
