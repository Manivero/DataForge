# DataForge — Project System

**Документ:** `docs/12_PROJECT_SYSTEM.md` · **Статус:** исчерпывающее определение Project System DataForge.
**Подчинение:** `00_VISION.md` → `01_PRODUCT_BIBLE.md` → `02_ARCHITECTURE.md` → `08_PLATFORM_GOVERNANCE.md` → доменные `05`–`10`. Application Layer; подчинён всем CORE-LAW, Product Laws, GOV-INVARIANT.
**Не описывает:** побайтовый формат Storage (Core Engine §3), рендеринг панелей (UI/UX Guide), выполнение Workflow (Workflow Engine), изоляцию Plugin (Plugin Engine).

---

## 0. Glossary

| Term | Definition |
|---|---|
| Project | Переносимый контейнер: Workflow, ссылки на Data Slice, Annotation, Artifact, цепочка Snapshot. FR-006. |
| Bundle | Директория из `manifest.document` + отдельных Document; не один непрозрачный файл (Product Bible §11, Arch §19). |
| Manifest | Корневой Document (`manifest.document`): id (UUID v7), schema_version, portability_class, список сущностей. |
| Document | Самоописываемый версионированный persistent-примитив Core §2.3 (заголовок схемы + digest), immutable после коммита. |
| Snapshot | Иммутабельный content-addressed корень → согласованное множество Document + опц. parent (Core §2.3). Домен, **без** transient UI. |
| Checkpoint | Именованный Snapshot (Manual или автоматический в контрольной точке жизненного цикла, Arch §20). |
| Command Log | Append-only журнал: intent, precondition (ожидаемый Snapshot/digest), result, committed marker (Arch §10/§39, Gov §4.1). Нормативное имя истории. |
| Workspace | Корневая организация: ссылки на 0..N Project + активная Session + Workspace State Document. Владелец: Workspace Manager (Arch §20). |
| Workspace State Document | `workspace.manifest` (Arch §20): Session, layout, активные Viewer — transient UI, отделён от доменных Snapshot. |
| Session | Период работы (Arch §42 Session); чекпоинтится периодически в Workspace State Document. |
| Recovery | Последний verified Snapshot + replay committed Command Log (Core §4, Gov §4.1). |
| Layout | Конфигурация панелей/позиций — часть Workspace State Document. |
| Workspace Template | Сохранённая конфигурация Workspace для повторного применения (переиспользует сущность Template, Arch §42). |
| Portability Class | `reference` / `self-contained` / `redacted` (Gov §3.1). Только `self-contained` = «переносимый». |
| Audit Trail | Структурированный append-only лог действий (Arch §23 Logging, History §42). |

---

## 1. Project Vision & Reconciliation

**Project System — память DataForge.** Помнит данные, происхождение, UI-состояние, историю каждого действия и точку остановки. Обеспечивает: воспроизводимость (Vision Law 6, FR-008), надёжность после crash (Arch §39), переносимость Bundle (FR-006/FR-007), масштабируемость через частичную загрузку + memory-map (Core §5), историю Snapshot + Command Log (CORE-LAW-001). Не файловый менеджер, не замена Git (но Git-friendly), не облако (Local-first), не владелец побайтового формата (Core §3 владеет).

**Согласование с authoritative-документами** (без него — конфликт с Quality Gate «Непротиворечивость»):

| # | Шаблон/интуиция предполагает | Авторитетный источник | Резолюция этого документа |
|---|---|---|---|
| R1 | Git-подобный CAS `objects/`+`refs/` | Core Engine §3 `ContentStore`/`DocumentStore` | **Переиспользовать**, не дублировать (CORE-LAW-017). Bundle §3.2 — логическая надстройка над Document. |
| R2 | «Event Log» | Arch §10/§39, Gov §4.1 | Нормативное имя — **Command Log**; «Event Log» = синоним проекции. PRJ-LAW-014. |
| R3 | Transient UI-state внутри Snapshot | Core §2.3 «Snapshot has no transient UI state» | UI-состояние — отдельный **Workspace State Document**. PRJ-LAW-018. |
| R4 | `project.json` | Arch §19, сущность Document §42 | Корневой Document — **`manifest.document`**. PRJ-LAW-006. |
| R5 | Multi-user / CRDT active | Product Bible §14 Out of Scope, §15 desktop-first MVP | **Reserved** (§9), не MVP. Single-writer сейчас. |

---

## 2. Project Laws

| ID | Statement | Trace |
|---|---|---|
| PRJ-LAW-001 | Каждый Project переносим: копирование Bundle на другую машину/ОС достаточно для открытия. | FR-006/FR-007, Gov §3.1, Arch §19 |
| PRJ-LAW-002 | Каждый Project воспроизводим: открытие восстанавливает состояние вплоть до курсора/undo — verified Snapshot + Workspace State Document + replay Command Log. | Arch §39, CORE-LAW-017 |
| PRJ-LAW-003 | Каждая Session восстанавливаема после сбоя без потери подтверждённых данных. | Arch §39, GOV-INVARIANT-005 |
| PRJ-LAW-004 | Каждый Workspace сериализуем как Workspace State Document и восстанавливаем. | Arch §20, FR-005 |
| PRJ-LAW-005 | Каждое сохранение атомарно: validate → temp immutable Document → flush → atomic publish/rename → durably append commit record → ack. | Core §4, Gov §4.1, Arch §21 |
| PRJ-LAW-006 | Каждый Bundle имеет `schema_version` и явный Portability Class в `manifest.document`. | Arch §21, Gov §3.1, FR-008 |
| PRJ-LAW-007 | Каждый Layout сохраняется/восстанавливается как часть Workspace State Document; настройки панелей не теряются. | Arch §20, CORE-LAW-017 |
| PRJ-LAW-008 | Каждый Snapshot иммутабелен и content-addressed; переписывание запрещено. | Core §2.3, CORE-LAW-001 |
| PRJ-LAW-009 | Каждый Project переживает неожиданное завершение: crash → recovery → последнее подтверждённое состояние. | Arch §39, GOV-INVARIANT-005 |
| PRJ-LAW-010 | Каждый Project провалидируем: consistency check Manifest ↔ фактические Document с объясняемым отчётом. | Arch §19, UX-005 |
| PRJ-LAW-011 | Состояние Project не зависит от ОС: никаких абсолютных путей, OS-specific данных, machine-local переменных. | Gov §3.2, Arch §19 |
| PRJ-LAW-012 | Пользовательские данные никогда не удаляются молча; при integrity failure сущность → read-only с объяснением. | Core §4, Gov §4.2, CORE-LAW-008 |
| PRJ-LAW-013 | Recovery никогда не перезаписывает валидные данные; prepared-not-committed откатываются идемпотентно. | Gov §4.1, GOV-INVARIANT-005 |
| PRJ-LAW-014 | История — append-only Command Log; записи неизменны после commit. | Arch §10/§39, Gov §4.1 |
| PRJ-LAW-015 | Фоновое сохранение и checkpoint никогда не блокируют UI Thread/кадр. | CONSTRAINT-017, Gov §6.1 |
| PRJ-LAW-016 | Autosave Workspace State Document срабатывает по таймеру простоя и немедленно после значимых UI-действий; данные пользователя — только через явный commit. | Arch §20, FR-008 |
| PRJ-LAW-017 | Project самодостаточен при классе `self-contained`: обязательные Data Slice, Workflow, Snapshot, lockfile внутри Bundle. | Gov §3.1, FR-006 |
| PRJ-LAW-018 | Метаданные/transient UI отделены от доменных Snapshot: Snapshot без transient UI (Core §2.3); UI — отдельный Workspace State Document. | Core §2.3, Arch §20 |
| PRJ-LAW-019 | Кэш отделён от данных: удаление кэша не влияет на Project/историю/целостность. | Core §5, Arch §21 |
| PRJ-LAW-020 | Project может открываться read-only на разных машинах одновременно; мутация вне single-writer отклоняется. | Core §5, Product Bible §14 |
| PRJ-LAW-021 | Повреждение кэша не повреждает данные: verified digest проверяется при чтении. | Arch §21, Core §2.3 |
| PRJ-LAW-022 | Каждый Project имеет стабильный UUID v7 в Manifest. | Core §2.1, Arch §42 |
| PRJ-LAW-023 | Project содержит полный audit trail (Command Log + Execution History) в append-only History. | Arch §42, §23, CORE-LAW-009 |
| PRJ-LAW-024 | Workspace Layout сохраняем как Workspace Template и применим к другому Project/Workspace. | Arch §42, PRJ-LAW-007 |
| PRJ-LAW-025 | Snapshot создаётся перед потенциально опасными операциями (migration, разрушительное преобразование, массовый импорт). | Gov §4.2, FR-008 |
| PRJ-LAW-026 | Все пути внутри Bundle относительные; корень Project = логический `/`. Абсолютные запрещены. | Gov §3.2, Arch §19 |
| PRJ-LAW-027 | Snapshot-хранилище дедуплицирует по content-addressed digest (одинаковые данные — один раз). | Core §2.3, Gov §2.1 |
| PRJ-LAW-028 | Session ID (UUID v7) связывает все действия в Command Log. | Arch §42, Gov §4.1 |
| PRJ-LAW-029 | При конфликте версий схемы — объясняемое сообщение, а не молчаливое повреждение. | Arch §19, UX-005, CORE-LAW-015 |
| PRJ-LAW-030 | Никакие временные/staging-файлы не попадают в Snapshot/Bundle. | Core §2.3, Gov §4.1 |
| PRJ-LAW-031 | Recovery-запись (commit marker) пишется синхронно (flush + fsync директории где требует платформа) до подтверждения. | Core §4, Gov §4.1 |
| PRJ-LAW-032 | Project экспортируется/импортируется в открытый читаемый формат без потери поведения. | FR-007, RISK-003, Arch §19 |
| PRJ-LAW-033 | Импорт Project валидирует целостность: schema version, digest, dependency lockfile, подпись. | Gov §3.2/§5.2, Arch §19 |
| PRJ-LAW-034 | Project поддерживает частичную загрузку: открытие по Manifest без немедленной загрузки всех Data Slice. | Arch §21, Core §5 |
| PRJ-LAW-035 | AI-контекст сохраняется в Project как Document, но AI не изменяет Project без отдельного Accept через Command Bus. | AI-LAW-001/007, CONSTRAINT-018, CORE-LAW-007 |
| PRJ-LAW-036 | Plugin не имеет прямого доступа к Project Storage — только через Core contracts / Project API. | CONSTRAINT-004, PLG-LAW-002, Gov §5.1 |
| PRJ-LAW-037 | Каждое открытие Project логируется (UTC, machine fingerprint без PII, user handle) в audit trail. | Arch §23/§40, CORE-LAW-009 |
| PRJ-LAW-038 | Workspace State обновляется инкрементально (чекпоинты + replay), не перезаписью целиком. | Arch §20, Gov §4.1 |
| PRJ-LAW-039 | Snapshot retention: автоматические ротируются по политике; Manual/Checkpoint — вечно immutable. | FR-008, Arch §42 |
| PRJ-LAW-040 | Структура Bundle документирована и читаема без DataForge (отдельные файлы, Git-friendly). | Product Bible §11, FR-007, RISK-003 |
| PRJ-LAW-041 | Project ссылается на внешние файлы по URI+digest без встраивания (`reference`); не зависит от них для `self-contained`. | Product Bible §11, Gov §3.1 |
| PRJ-LAW-042 | Все timestamps — UTC (ISO-8601). | Gov §2.2, Arch §23 |
| PRJ-LAW-043 | Recovery верифицирует целостность восстановленного состояния (digest, schema, parent-chain) до показа пользователю. | Core §4, Gov §4.1 |
| PRJ-LAW-044 | Snapshot comparison (diff) доступен между любыми двумя состояниями Project. | FR-008, Arch §42 |
| PRJ-LAW-045 | Несоответствие Manifest фактическим Document не открывает Project в противоречивом состоянии — read-only + объяснение. | Arch §19, UX-005 |

---

## 3. Architecture & Core Contracts

### 3.1 High-Level Architecture

```mermaid
graph TB
    subgraph AppLayer["Application Layer"]
        PM[Project System]
        WS[Workspace Manager]
        SM[Session / Workspace State Document]
    end
    subgraph CoreLayer["Core Layer — single source of persistence"]
        ST[Storage API<br/>ContentStore / DocumentStore]
        SNAP[Snapshot / Document primitives]
        CL[Command Log]
    end
    subgraph Engine["Engine Layer"]
        WF[Workflow Engine]
        EX[Execution Engine]
        AI[AI Engine]
    end
    subgraph Infra["Infrastructure"]
        EB[Command Bus / Event Bus]
        LOG[Logging / Audit]
    end
    PM --> WS --> SM
    PM --> ST
    WS --> ST
    PM -.reads.-> SNAP
    ST --> SNAP
    ST --> CL
    WF --> ST
    EX --> ST
    AI --> EB --> CL
    PM --> LOG
    CL --> LOG
```

Project System (Application Layer) организует Bundle и жизненный цикл Project/Workspace/Session, но **не владеет** физическим хранилищем: ContentStore/DocumentStore, Snapshot/Document-примитивы, Command Log — Core Layer (Core §3, Arch §21). Engine сохраняет домен через Core contracts; Infrastructure — общая, не скрытый владелец состояния (Gov §1.2).

### 3.2 Bundle Structure (On-Disk, логический вид над Document)

Каждый элемент — self-validating Document (заголовок схемы + digest); Bundle — читаемая Git-friendly директория (Product Bible §11).

```
my-project.dfproject/            # Корень Bundle (Arch §19/§42)
├── manifest.document            # id(UUID v7), schema_version, portability_class, entity list
├── workflows/*.dfworkflow       # Workflow-Document (WF Engine §11)
├── artifacts/*.artifact         # Artifact + memory-mapped внешние ссылки (Arch §42)
├── annotations/*                # Annotation-Document (FR-006)
├── snapshots/snap-<digest>      # Иммутабельная цепочка Snapshot (Core §2.3), parent → ...
├── history/
│   ├── command.log              # Append-only Command Log (Arch §10/§39, Gov §4.1)
│   └── executions/*             # Execution-записи (Arch §42)
├── provenance/*                 # Append-only DAG DerivationRecord (Core §2.2)
├── lockfile.dflock              # версии + implementation digest Operation/Plugin (Gov §3.2)
├── ai/memory.document           # AI-контекст как Document (AI §8, AI-LAW-021/036)
├── audit.log                    # Структурированный audit trail (Arch §23)
└── README.md                    # Человекочитаемое описание (PRJ-LAW-040)
# кэш ВНЕ Bundle (PRJ-LAW-019); внешние данные — URI+digest (PRJ-LAW-041)
```

Workspace живёт вне Bundle и владеет ссылками на 0..N Project (Arch §20):

```
workspace-root/.dataforge/
├── workspace.manifest           # Workspace State Document: Session, layout, Project refs (Arch §20)
├── sessions/*                   # Чекпоинты Session (Arch §42)
└── cache/                       # удаляем без потери Project (PRJ-LAW-019/021)
```

### 3.3 Project Manager API (trait, сигнатуры)

```rust
// Application Layer над Core §3. Возвращает CoreError (Architecture §33, Core §6).
trait ProjectManager: Send + Sync {
    async fn open(id: ProjectId) -> Result<Project, CoreError>;
    async fn save(project: &Project) -> Result<CommitReceipt, CoreError>;          // → Core §4 commit
    async fn create_snapshot(project: &Project, name: &str) -> Result<SnapshotId, CoreError>;
    async fn recover(id: ProjectId) -> Result<RecoveryReport, CoreError>;         // §6.3
    async fn validate(project: &Project) -> Result<Vec<ValidationError>, CoreError>;
    async fn close(project: Project) -> Result<(), CoreError>;
    async fn import(bundle: ByteStream) -> Result<Project, CoreError>;             // PRJ-LAW-033
    async fn export(project: &Project, class: PortabilityClass) -> Result<ByteStream, CoreError>;
}
```

### 3.4 Storage Contracts — reused from Core §3 (не дублируются, CORE-LAW-017)

```rust
// Core Engine §3 — переиспользуются Project System.
trait ContentStore: Send + Sync {
    async fn read(&self, id: ContentDigest, range: ByteRange) -> Result<ByteView, CoreError>;
    async fn stage(&self, src: ByteStream, md: DataMetadata) -> Result<StagedSlice, CoreError>;
    async fn commit(&self, staged: StagedSlice, der: Option<DerivationRecord>) -> Result<DataSliceRef, CoreError>;
}
trait DocumentStore: Send + Sync {
    async fn read(&self, id: DocumentId) -> Result<VerifiedDocument, CoreError>;
    async fn commit(&self, draft: StagedDocument, expected_parent: Option<SnapshotId>) -> Result<CommitReceipt, CoreError>;
    async fn open_read_only(&self, id: DocumentId, reason: IntegrityFailure) -> Result<VerifiedDocument, CoreError>;
}
```

---

## 4. Domain Model & State Machines

### 4.1 Core Entities (сокращённо; полная модель — Arch §42)

| Entity | Owner | Storage | Lifecycle note |
|---|---|---|---|
| Workspace | Workspace Manager | `workspace.manifest` | 0..N Project; одна активная Session |
| Project | Project System | Bundle из Document | создан в Workspace; цепочка Snapshot; History append-only |
| Session | Workspace Manager | Workspace State Document | transient; чекпоинт периодически (Arch §20) |
| Snapshot | Core Engine | content-addressed Document | immutable после создания; parent → ациклический |
| History | Core Engine | append-only Document(s) | Command Log + Execution-записи |
| Artifact | Project System | Document + опц. mmap-ссылка | immutable, удаляется явно |

### 4.2 Project Lifecycle (state machine)

```mermaid
stateDiagram-v2
    [*] --> Created: New Project
    Created --> Open
    Open --> Modified: mutation (Command)
    Modified --> Snapshotted: явное сохранение (commit)
    Snapshotted --> Open
    Open --> Closed: close()
    Closed --> Open: повторное открытие
    Open --> Crashed: crash event
    Crashed --> Recovering: recover() §6.3
    Recovering --> Open: verified recovery
    Closed --> Deleted: явное удаление
    Deleted --> [*]
```

### 4.3 Session / Workspace Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Opening: открыть Workspace
    Opening --> Restoring: восстановление Session
    Restoring --> Open: восстановление завершено
    Open --> Checkpointing: периодический чекпоинт (PRJ-LAW-016)
    Checkpointing --> Open
    Open --> Closing: закрыть Workspace
    Closing --> Closed: Session сохранена
    Closed --> [*]
```

### 4.4 Key Data Structures

```rust
struct WorkspaceStateDocument {   // transient UI, NOT domain Snapshot (PRJ-LAW-018)
    schema_version: u32, workspace_id: Uuid,
    windows: Vec<WindowState>, active_window: WindowId,
    layout_presets: Vec<LayoutPreset>, active_preset: Option<String>,
    open_projects: Vec<ProjectRef>,      // пути относительно workspace root
}
struct SessionState {
    session_id: Uuid, started_at: UtcTimestamp, last_interaction: UtcTimestamp,
    open_tabs: Vec<TabState>, active_tab_id: TabId,
    scroll_positions: HashMap<ViewerId, ScrollPosition>,
    current_selection: Option<Selection>, cursor_positions: HashMap<ViewerId, CursorPosition>,
    undo_stack: Vec<CommandId>, redo_stack: Vec<CommandId>,   // ссылки в Command Log
    ai_conversation: Vec<AiContextRef>, running_tasks: Vec<TaskHandle>,
    workflow_editor_states: HashMap<WorkflowId, WorkflowEditorState>,
    has_uncommitted_ui_changes: bool,
}
struct Snapshot {                  // Core §2.3 — доменный, без transient UI/secrets/cache
    id: SnapshotId, snapshot_type: SnapshotType, name: Option<String>,
    timestamp: UtcTimestamp, session_id: Uuid, schema_version: u32,
    documents: Vec<DocumentRef>, parent: Option<SnapshotId>, digest: ContentDigest,
}
```

---

## 5. Snapshot System & Retention

| Type | Trigger | Retention |
|---|---|---|
| Auto (checkpoint) | Периодически + при значимом коммите | Ротация (последние N) |
| Manual | Пользователь «Create Snapshot» | Вечно (immutable) |
| Pre-Operation | Перед опасной операцией (migration, разрушительное преобразование) | По политике |
| Checkpoint | Именованный пользовательский | Вечно |
| Session Start / End | Открытие / штатное закрытие Project | Последние N |

Snapshot — доменный (Core §2.3): согласованное множество Document, **без** transient UI (восстанавливается из Workspace State Document).

### 5.1 Recovery Flow

```mermaid
flowchart TD
    A[Запуск после сбоя:<br/>незавершённый Shutdown] --> B[1. Загрузить последний verified Snapshot]
    B --> C[2. Прочитать append-only Command Log]
    C --> D[3. Replay только committed записей<br/>prepared-not-committed отбрасываются]
    D --> E[4. Идемпотентно по precondition]
    E --> F[5. Загрузить Workspace State Document<br/>+ replay UI checkpoint-записей]
    F --> G[6. Верифицировать: digest, schema, parent-chain]
    G --> H{Целостность OK?}
    H -- нет --> I[Затронутые сущности → read-only<br/>+ объясняемая ошибка UX-005]
    H -- да --> J[7. Показать: «Восстановлено после сбоя в {time}»]
    I --> J
    J --> K[8. Пользователь продолжает с того же места]
```

Алгоритм по Core §4 / Arch §39: prepared-запись без committed marker не показывается завершённой (GOV-INVARIANT-005); несоответствие digest/schema/parent-chain → read-only с объяснимой ошибкой.

---

## 6. History & Atomic Save

### 6.1 Command Log Record (нормативный формат, Gov §4.1)

```rust
struct CommandLogRecord {
    command_id: CommandId, sequence_number: u64,       // монотонно, без пропусков
    timestamp: UtcTimestamp, session_id: Uuid,         // PRJ-LAW-028/042
    intent: CommandIntent, expected_parent: Option<SnapshotId>,
    result: Option<CommitReceipt>, committed: bool,    // replay только committed
}
enum CommandIntent {
    ProjectOpened, ProjectClosed, WorkflowCreated, WorkflowModified, WorkflowCommitted,
    SnapshotCreated, SnapshotRestored, AnnotationAdded, AnnotationRemoved,
    ArtifactMaterialized, ArtifactExported, DataImported, SettingChanged,
    PluginInstalled, PluginRemoved, ExternalToolExecuted, AiSuggestionApplied,
}
```

Undo/Redo — ссылки на CommandId в Session; Undo = **новый** иммутабельный Snapshot (CORE-LAW-001), не удаление истории; Redo = re-apply при совпадении precondition; lost-update — явный конфликт (Core §5), не тихая потеря.

### 6.2 Atomic Save Sequence (write-ahead, Core §4 / Gov §4.1)

```mermaid
sequenceDiagram
    participant U as UI / Plugin
    participant CB as Command Bus
    participant ST as Storage API (Core)
    participant CL as Command Log
    participant FS as File System
    U->>CB: Command (intent, precondition)
    CB->>ST: 1. validate preconditions + staged Document
    ST->>FS: 2. write temp immutable Document
    ST->>FS: 3. flush (fsync file data)
    ST->>FS: 4. atomic publish / rename
    ST->>FS: 5. fsync directory (где требует платформа)
    ST->>CL: 6. durably append committed record
    CL-->>CB: ack
    CB-->>U: success
    Note over ST,FS: Сбой на шагах 2–5: temp игнорируется,<br/>оригинал нетронут (PRJ-LAW-005/013)
```

---

## 7. Error Integration & Failure Scenarios

### 7.1 Error Codes — surface Project System над CoreError (Core §6, Arch §33)

| Scenario | Поведение | Тип ошибки |
|---|---|---|
| Файл Document нечитаем / digest mismatch | Document → read-only, объяснение UX-005 | `CoreError::IntegrityError` (Core §2.3/§6) |
| Recovery point (Snapshot) не найден | Используется предыдущий verified Snapshot + replay | `CoreError::IntegrityError` + RecoveryReport |
| Schema version несовместима (новая схема → старая программа) | Объясняемое сообщение, не молчаливое повреждение | `CoreError` + PRJ-LAW-029 |
| Внешняя зависимость `reference` отсутствует/не совпадает | Запуск заблокирован, режим просмотра без выполнения | `NotReproducible` (Core §2.2), Gov §3.1 |
| Disk full при autosave | Приостановка autosave, уведомление, нет потери данных | `CoreError` (I/O) + notification |

> Формальный реестр кодов ошибок и budget-таблицы — Core Engine §6 и Architecture §33 (единый источник, CORE-LAW-017). Project System не дублирует реестр, а отображает сценарии на существующие типы.

### 7.2 Failure Scenarios

| Scenario | System Behavior | Outcome |
|---|---|---|
| Power loss во время `save()` | Atomic rename; temp игнорируется, оригинал цел | Restore к последнему валидному состоянию |
| Crash во время `create_snapshot()` | Неполный Snapshot игнорируется (нет committed marker) | Предыдущий verified Snapshot + replay Command Log |
| Disk full во время autosave | Приостановка autosave, уведомление пользователя | Нет потери данных, требуется действие пользователя |
| Повреждение кэша | Digest проверяется при чтении; кэш вне Bundle | Project не затронут (PRJ-LAW-019/021) |
| Integrity failure сущности | Read-only + объяснение; авто-исправление запрещено | Новый immutable Document + audit (Gov §4.2) |
| Несоответствие Manifest файлам | Project не открывается в противоречивом состоянии | Read-only + объяснение (PRJ-LAW-045) |

---

## 8. Collaboration Readiness (Reserved — Not MVP)

Real-time collaboration и CRDT — **Out of Scope** (Product Bible §14, §15 desktop-first MVP). Активация любого пункта требует RFC + пересмотр Vision (Gov §1.3). Сейчас гарантируется:

```rust
struct WriteConflict {              // выявляется явно, не молчаливо (Core §5)
    target: DocumentId, expected_parent: SnapshotId, actual_parent: SnapshotId,
    conflict_type: ConflictType,
}
enum ConflictType { LostUpdate, StalePrecondition, SchemaMismatch }
```

- **Single-writer per Project/Snapshot-lineage** (Core §5): конкурентные коммиты сериализуются; lost-update → явный `WriteConflict` (PRJ-LAW-013).
- **Read-only совместное открытие** на нескольких машинах; мутация вне writer отклоняется (PRJ-LAW-020).

**Reserved стратегии** (после RFC): last-write-wins — только transient layout (никогда домен); manual merge — для Workflow/Artifact (diff, PRJ-LAW-044); CRDT — для Annotation при сохранении CORE-LAW-001 и Law 5. До активации — single-machine optimistic concurrency (Core §5).

---

## 9. Security Model

| Аспект | Контракт |
|---|---|
| Encryption (opt-in) | `ProjectEncryption { algorithm (Operation Engine §7.5), key_ref: SecretRef, encrypted_parts }`. Ключ — в platform secret provider / user vault, **не** в Bundle (Gov §3.3). `EncryptedPart ∈ {AllData, ArtifactsOnly, Metadata}`. |
| Signing | Ed25519 над канонической сериализацией Manifest (Gov §2.3). Верифицируется при импорте/открытии (PRJ-LAW-033); изменение Bundle инвалидирует подпись; trust не наследуется между версиями (GOV-INVARIANT-006). |
| Доверие/изоляция | Импортируемый Bundle = untrusted input: валидация размера/схемы/типа/глубины/digest на границе (Gov §5.1). Plugin — только через Project API (PRJ-LAW-036, CONSTRAINT-004). AI — без отдельного Accept не мутирует (PRJ-LAW-035, AI-LAW-001, CONSTRAINT-018). Просмотр данных не исполняет код из данных. |

---

## 10. Project Invariants

| ID | Invariant | Rationale |
|---|---|---|
| PRJ-INVARIANT-001 | Project всегда открывается воспроизводимо из одного состояния (verified Snapshot + replay committed Command Log). | PRJ-LAW-002/009, Core §4 |
| PRJ-INVARIANT-002 | Workspace/Session не изменяет данные напрямую — только через Command Bus → Core commit. | CONSTRAINT-001/003, PRJ-LAW-018 |
| PRJ-INVARIANT-003 | Session восстанавливается после crash без потери подтверждённых UI-действий. | PRJ-LAW-003/016, Arch §20 |
| PRJ-INVARIANT-004 | Command Log иммутабелен после committed-записи. | PRJ-LAW-014, Gov §4.1 |
| PRJ-INVARIANT-005 | Snapshot либо создан полностью (atomic), либо не существует. | PRJ-LAW-005/008, Core §4 |
| PRJ-INVARIANT-006 | Любое состояние сериализуемо/десериализуемо без потерь через Document-контракт Core. | Core §2.3/§3, Arch §21 |
| PRJ-INVARIANT-007 | Любой Project переносим между платформами при классе `self-contained`. | PRJ-LAW-001/017, Gov §3.1 |
| PRJ-INVARIANT-008 | `schema_version` присутствует в `manifest.document` каждого Bundle. | PRJ-LAW-006, Arch §21 |
| PRJ-INVARIANT-009 | Autosave/Checkpoint Workspace State Document не блокирует UI Thread/кадр. | PRJ-LAW-015, CONSTRAINT-017 |
| PRJ-INVARIANT-010 | Повреждение кэша не повреждает данные; digest проверяется при чтении. | PRJ-LAW-019/021, Arch §21 |
| PRJ-INVARIANT-011 | Content-addressed digest гарантирует целостность (digest = канонические байты). | Core §2.1, Gov §2.1 |
| PRJ-INVARIANT-012 | После atomic rename Document либо старый, либо новый — без «полузаписанных». | PRJ-LAW-005, Arch §21 |
| PRJ-INVARIANT-013 | Все пути внутри Bundle относительные; корень = логический `/`. | PRJ-LAW-026, Gov §3.2 |
| PRJ-INVARIANT-014 | Snapshot не содержит transient UI/secrets/cache — UI в Workspace State Document. | PRJ-LAW-018, Core §2.3 |
| PRJ-INVARIANT-015 | Command Log не имеет пропусков `sequence_number` (монотонно). | PRJ-LAW-014, Arch §42 |
| PRJ-INVARIANT-016 | Snapshot содержит всё необходимое для восстановления доменного состояния. | PRJ-LAW-008/014, Core §2.3 |
| PRJ-INVARIANT-017 | Prepared-but-not-committed запись не показывается завершённой. | PRJ-LAW-013, GOV-INVARIANT-005 |
| PRJ-INVARIANT-018 | Bundle `reference` не запускается до разрешения/проверки внешних зависимостей. | PRJ-LAW-017/041, Gov §3.1 |
| PRJ-INVARIANT-019 | Bundle `self-contained` проверяется офлайн без внешних файлов. | PRJ-LAW-001/017, Gov §3.1 |
| PRJ-INVARIANT-020 | Lockfile содержит точные версии + implementation digest Operation/Plugin. | PRJ-LAW-033, Gov §3.2 |
| PRJ-INVARIANT-021 | Импорт валидирует schema version, digest, lockfile, подпись до выполнения. | PRJ-LAW-033, Gov §5.2 |
| PRJ-INVARIANT-022 | Конфликт версий схемы даёт объясняемую ошибку. | PRJ-LAW-029, UX-005 |
| PRJ-INVARIANT-023 | Migration идемпотентна, тестируется на golden fixtures, исходный Document цел до валидации нового. | PRJ-LAW-006/025, Gov §4.2 |
| PRJ-INVARIANT-024 | До необратимой migration — резервная копия или export. | PRJ-LAW-025/032, Gov §4.2 |
| PRJ-INVARIANT-025 | Integrity failure → read-only; авто-исправление без нового immutable Document запрещено. | PRJ-LAW-012, Gov §4.2 |
| PRJ-INVARIANT-026 | Undo создаёт новый иммутабельный Snapshot; история не переписывается. | PRJ-LAW-008, CORE-LAW-001 |
| PRJ-INVARIANT-027 | Plugin не получает прямой доступ к Project Storage. | PRJ-LAW-036, CONSTRAINT-004 |
| PRJ-INVARIANT-028 | AI-контекст не мутирует Project без отдельного Accept через Command Bus. | PRJ-LAW-035, AI-LAW-001, CONSTRAINT-018 |
| PRJ-INVARIANT-029 | Каждое открытие Project журналируется (UTC, fingerprint без PII, user). | PRJ-LAW-037, Arch §23/§40 |
| PRJ-INVARIANT-030 | Manual/Checkpoint Snapshot хранятся вечно; автоматические ротируются. | PRJ-LAW-039, FR-008 |
| PRJ-INVARIANT-031 | Временные/staging-файлы не попадают в Snapshot/Bundle. | PRJ-LAW-030, Core §2.3 |
| PRJ-INVARIANT-032 | Все timestamps — UTC (ISO-8601). | PRJ-LAW-042, Gov §2.2 |
| PRJ-INVARIANT-033 | Recovery верифицирует целостность восстановленного состояния до показа. | PRJ-LAW-043, Core §4 |
| PRJ-INVARIANT-034 | Snapshot comparison (diff) доступен между любыми двумя состояниями. | PRJ-LAW-044, FR-008 |
| PRJ-INVARIANT-035 | Bundle читаем/структурирован без DataForge. | PRJ-LAW-040, Product Bible §11 |
| PRJ-INVARIANT-036 | Состояние Project не зависит от ОС. | PRJ-LAW-011/026/042, Gov §3.2 |
| PRJ-INVARIANT-037 | Project уникально идентифицирован стабильным UUID v7 в Manifest. | PRJ-LAW-022, Core §2.1 |
| PRJ-INVARIANT-038 | Audit trail (Command Log + Execution History) append-only и просматриваем. | PRJ-LAW-023, Arch §42, CORE-LAW-009 |
| PRJ-INVARIANT-039 | Single-writer per Snapshot-lineage; конкурентный коммит → явный `WriteConflict`. | PRJ-LAW-013/020, Core §5 |
| PRJ-INVARIANT-040 | Секреты не покидают secret provider в Bundle/logs/exports/cache key. | PRJ-LAW-012, Gov §3.3, GOV-INVARIANT-004 |
| PRJ-INVARIANT-041 | Workspace State Document обновляется инкрементально, не перезаписью целиком. | PRJ-LAW-038, Arch §20 |
| PRJ-INVARIANT-042 | Каноническая сериализация для digest/подписи/cache key; читаемый JSON — только экспорт. | PRJ-LAW-005, Gov §2.3 |
| PRJ-INVARIANT-043 | Несоответствие Manifest файлам блокирует противоречивое открытие; read-only + объяснение. | PRJ-LAW-010/045, Arch §19 |
| PRJ-INVARIANT-044 | Частичная загрузка (Manifest без всех DataSlice) не нарушает целостность. | PRJ-LAW-034, Arch §21 |
| PRJ-INVARIANT-045 | Bundle и Workspace State Document версионированы; миграция — единая функция Core/Update System. | PRJ-LAW-006, Gov §4.2, Arch §22 |

---

## 11. Anti-Patterns

| ID | Anti-Pattern | Why Forbidden | Correct Approach |
|---|---|---|---|
| PRJ-ANTI-001 | Глобальное состояние Workspace (синглтон) | multi-window/multi-workspace невозможно | Workspace State Document per Workspace (Arch §20) |
| PRJ-ANTI-002 | Блокирующее сохранение на UI Thread | UI freeze | async/background commit off-UI-thread (PRJ-LAW-015, CONSTRAINT-017) |
| PRJ-ANTI-003 | Скрытые ошибки autosave | данные теряются молча | notification + retry + RecoveryReport (UX-005) |
| PRJ-ANTI-004 | Абсолютные/OS-зависимые пути | ломает переносимость | относительные пути, нормализованные размеры (PRJ-LAW-011/026) |
| PRJ-ANTI-005 | Неверсионированные Document/Bundle | невозможна schema evolution | `schema_version` в `manifest.document` (PRJ-LAW-006) |
| PRJ-ANTI-006 | Мутабельные Snapshot / переписывание истории | нарушает CORE-LAW-001 | immutable content-addressed Snapshot (PRJ-LAW-008) |
| PRJ-ANTI-007 | Неявная потеря Session/Workspace State | пользователь теряет контекст | периодические checkpoints + replay (PRJ-LAW-003/016) |
| PRJ-ANTI-008 | Transient UI-state внутри доменного Snapshot | нарушает Core §2.3 | отдельный Workspace State Document (PRJ-LAW-018) |
| PRJ-ANTI-009 | Единственная точка восстановления | нет гранулярности | цепочка Snapshot + Command Log (PRJ-LAW-008/014) |
| PRJ-ANTI-010 | Тихое повреждение без верификации | невозможно обнаружить | digest verification при чтении (PRJ-LAW-021) |
| PRJ-ANTI-011 | Хардкоженные пути/бэкенды хранения | не cross-platform | абстракция Storage Layer Core (Core §3) |
| PRJ-ANTI-012 | Недетерминированное восстановление | разные результаты после crash | deterministic replay committed Command Log (Core §4) |
| PRJ-ANTI-013 | Shared mutable metadata | race conditions | append-only Command Log + projections (Gov §4.1) |
| PRJ-ANTI-014 | Небезопасные конкурентные сохранения (lost update молча) | data corruption | single-writer + optimistic precondition (Core §5) |
| PRJ-ANTI-015 | Прямой доступ Plugin к Project Storage | security breach | только Project API/Core contracts (PRJ-LAW-036, CONSTRAINT-004) |
| PRJ-ANTI-016 | In-place перезапись Document | риск частичной записи | write-to-temp-then-rename (PRJ-LAW-005, CONSTRAINT-019) |
| PRJ-ANTI-017 | Секреты внутри Bundle/Manifest/Workflow | утечка при переносе | `Secret<T>` в secret provider (Gov §3.3) |
| PRJ-ANTI-018 | Временные/staging-файлы в Snapshot | мусор в истории | Snapshot без transient/cache (PRJ-LAW-030) |
| PRJ-ANTI-019 | Молчаливый авто-import без проверки lockfile/digest | подмена зависимости | валидация при импорте (PRJ-LAW-033) |
| PRJ-ANTI-020 | Перезапись валидных данных при recovery | потеря данных | prepared-not-committed откатывается идемпотентно (PRJ-LAW-013) |
| PRJ-ANTI-021 | Отсутствие `committed` marker в Command Log | ambiguity на recovery | только committed записи реплеятся (PRJ-INVARIANT-017) |
| PRJ-ANTI-022 | Naming Bundle «переносимым» при `reference` | вводит в заблуждение | только `self-contained` portable (Gov §3.1) |
| PRJ-ANTI-023 | Игнорирование audit при открытии | невозможно расследование | логирование открытия (PRJ-LAW-037) |
| PRJ-ANTI-024 | Авто-исправление integrity failure без нового immutable Document | скрытая мутация | read-only + новый Document + audit (Gov §4.2) |
| PRJ-ANTI-025 | Undo как удаление истории | нарушает immutability | Undo = новый Snapshot (PRJ-INVARIANT-026) |
| PRJ-ANTI-026 | Смешение доменной истории и transient UI-логов | нарушение разделения | Command Log (домен) + Workspace State Document (UI) |
| PRJ-ANTI-027 | Неограниченный/безротационный авто-snapshot | рост диска | retention policy (PRJ-LAW-039) |
| PRJ-ANTI-028 | Чтение всего Bundle в память при открытии | медленно для больших Project | частичная загрузка + memory-map (PRJ-LAW-034) |
| PRJ-ANTI-029 | Зависимость Project от внешних файлов без указания `reference` | скрытая хрупкость | явный URI+digest + portability class (PRJ-LAW-041) |
| PRJ-ANTI-030 | AI, мутирующий Project без Accept | нарушает CORE-LAW-007 | через Command Bus после подтверждения (PRJ-LAW-035, CONSTRAINT-018) |
| PRJ-ANTI-031 | Неканоническая сериализация для digest/подписи | разные digest на разных машинах | canonical serialization (Gov §2.3) |
| PRJ-ANTI-032 | Часы wall-clock как неявный вход в состояние | нарушает воспроизводимость | UTC + clock policy в ExecutionCapsule (Gov §2.2) |
| PRJ-ANTI-033 | «Исправление» Command Log задним числом | ломает audit | append-only, без перезаписи (PRJ-LAW-014) |
| PRJ-ANTI-034 | Пропуски `sequence_number` в Command Log | невозможно детектировать потерю | монотонная последовательность (PRJ-INVARIANT-015) |
| PRJ-ANTI-035 | Открытие противоречивого Project (Manifest ≠ files) молча | риск повреждения | read-only + объяснение (PRJ-LAW-045, UX-005) |
| PRJ-ANTI-036 | Дублирование Storage Layer своим CAS в Project System | нарушает One source of truth | переиспользовать Core `ContentStore`/`DocumentStore` (Core §3, §1 R1) |
| PRJ-ANTI-037 | Migration без golden fixtures / без отката | риск потери при сбое миграции | идемпотентная migration + backup (Gov §4.2) |
| PRJ-ANTI-038 | Конфликт схем, тихо «допускающий» старую программу | повреждение | явное сообщение (PRJ-LAW-029) |
| PRJ-ANTI-039 | Snapshot без parent-chain верификации | подмена цепочки | parent-chain check на recovery (Core §4, PRJ-LAW-043) |
| PRJ-ANTI-040 | Workspace State Document, перезаписываемый целиком при каждом чекпоинте | дорого/рискованно | инкрементальные checkpoints + replay (PRJ-LAW-038) |
| PRJ-ANTI-041 | Кэш, влияющий на целостность Project при удалении | нарушение изоляции | кэш вне Bundle, удаляем без потерь (PRJ-LAW-019/021) |
| PRJ-ANTI-042 | Trust, наследуемый от прежней версии подписанного Bundle | supply-chain риск | per-artifact verification (GOV-INVARIANT-006) |
| PRJ-ANTI-043 | Multi-user real-time merge без RFC/пересмотра Vision | нарушает Out of Scope | Reserved, single-writer сейчас (Product Bible §14) |
| PRJ-ANTI-044 | Last-write-wins для доменных данных | тихая потеря | только для transient layout; домен — явный `WriteConflict` (Core §5) |
| PRJ-ANTI-045 | Экспорт Bundle без проверки целостности получателем | приём повреждённых данных | import-time validation (PRJ-LAW-033) |
| PRJ-ANTI-046 | `fsync` только файла без директории (где платформа требует) | потеря rename при сбое | fsync содержащей директории (Gov §4.1, PRJ-LAW-031) |
| PRJ-ANTI-047 | Локальные/машинные переменные окружения в Bundle | ломает переносимость | только portable данные (Gov §3.2) |
| PRJ-ANTI-048 | Сжатие/encoding, не задекларированные в DataType | нарушение identity contract | encoding/MIME в DataSlice metadata (Core §2.1) |
| PRJ-ANTI-049 | Скрытый «почти зафиксированный» transient state, восстанавливаемый как committed | Zero hidden state нарушение | только committed данные восстанавливаются (Arch §39, CORE-LAW-009) |
| PRJ-ANTI-050 | Дублирование нормативной терминологии (Event Log vs Command Log) с расхождением семантики | один факт, два владельца | нормативное имя — Command Log; синонимы — только проекции (GOV-INVARIANT-001, PRJ-LAW-014) |

---

## 12. Future Evolution

| Extension | Условие активации | Трейс |
|---|---|---|
| Cloud Workspace / Cross-Device Sync | сохранение Law 5 (offline-first), Law 8 (user owns data) | §13.1 |
| Live Collaboration (real-time) | решение Product Bible §14 Out of Scope; активация §8 стратегий | §8, §13.1 |
| Remote Sessions | криптографически верифицируемая модель | Product Bible §14 |
| Distributed Projects | single-writer → multi-writer без нарушения CORE-LAW-001 | §8 |
| Enterprise Workspace | пересмотр Vision §9 Target Audience (Enterprise Edition не планируется) | Product Bible §14 |

**Backward Compatibility:** Bundle schema v1 поддерживается будущими версиями; миграция — идемпотентная, единая функция Core/Update System (Gov §4.2, Arch §22). Workspace State Document schema эволюционирует без потери открытия старых Workspace. Command Log v1 реплеится во всех будущих версиях (CORE-LAW-016).

---

## 13. Governance

- **Owner:** Project System (Application Layer, Arch §19). Физическое хранение делегировано Core §3.
- **Reuse-first:** не дублирует `ContentStore`/`DocumentStore`/Snapshot/Command Bus/Logging (CORE-LAW-017, GOV-INVARIANT-001). Дублирование — PRJ-ANTI-036/050.
- **Evolution:** изменение Bundle-формата / Manifest-схемы / Portability Class / retention-политики → RFC + ADR (Gov §1.3) + обновление этого документа и `02_ARCHITECTURE.md` §19/§20.
- **Quality gate (Stable):** Gov §6.3 — requirements traceability, threat model, deterministic+recovery tests, migration/rollback test, architecture boundary test, accessibility, workload benchmark, doc change note.

---

## DIAGRAMS INDEX

| # | Diagram | Type | Section |
|---|---|---|---|
| 1 | Bundle Structure (On-Disk) | ASCII tree | §3.2 |
| 2 | High-Level Architecture | Mermaid `graph` | §3.1 |
| 3 | Project Lifecycle | Mermaid `stateDiagram-v2` | §4.2 |
| 4 | Session / Workspace Lifecycle | Mermaid `stateDiagram-v2` | §4.3 |
| 5 | Recovery Flow | Mermaid `flowchart` | §5.1 |
| 6 | Atomic Save Sequence | Mermaid `sequenceDiagram` | §6.2 |

---

## OUTPUT QUALITY GATES

1. **Полнота законов:** 45 PRJ-LAW (§2), каждый с трассировкой. ✅
2. **Полнота инвариантов:** 45 PRJ-INVARIANT (§10), каждый с Rationale. ✅
3. **Полнота антипаттернов:** 50 PRJ-ANTI (§11), каждый с Correct Approach. ✅
4. **Полнота моделей:** Project, Workspace, Session, Snapshot, Recovery (§3–§5). ✅
5. **Полнота Storage:** content-addressed, atomic save, schema versioning — через переиспользование Core §3 (§3.4/§6.2). ✅
6. **Трассируемость:** каждое решение → CORE-LAW / Product Law / FR / CONSTRAINT / GOV-INVARIANT. ✅
7. **Непротиворечивость:** конфликты шаблона (CAS, Event Log, UI в Snapshot, project.json, multi-user) примирены в §1 R1–R5. ✅
8. **Реализуемость:** Core §3 reused, recovery/atomic-save алгоритмы доскональны (§5.1, §6.2). ✅
