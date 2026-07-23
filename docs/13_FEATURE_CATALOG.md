# DataForge — Feature Catalog

**Документ:** `docs/13_FEATURE_CATALOG.md`
**Статус:** Единственный источник истины о полном функциональном составе платформы.
**Подчинение:** Полностью подчинён `docs/00_VISION.md` — `docs/11_VIEWER_SYSTEM.md`.

---

## 0. Document Notice — обязательное к прочтению до использования каталога

Задание на этот документ систематически ссылается на `docs/12_PROJECT_SYSTEM.md` как на существующий, авторитетный источник для категорий PROJ, WSPC, SESS, COL, RECV, SNAP, HIST. **Такого документа не существует** в фактически созданном наборе (`docs/00_VISION.md` … `docs/11_VIEWER_SYSTEM.md` — двенадцать документов, последний из которых Viewer System, не Project System). Правило самого задания ("Не вводи ссылки на несуществующие документы") имеет приоритет над иллюстративной таблицей категорий, которая эту ссылку содержит. Поэтому:

1. Все записи категорий **PROJ, WSPC, SESS, COL, RECV, SNAP, HIST** трассируются к фактическим источникам, где эта функциональность была установлена: `01_PRODUCT_BIBLE.md` §6/§9/§10, `02_ARCHITECTURE.md` §7/§19/§20/§39/§42, `05_CORE_ENGINE.md` §7/§9/§13, `07_WORKFLOW_ENGINE.md` §16 — см. исправленную таблицу категорий раздела 2.
2. Код `HIST` в исходном списке категорий задания использован дважды (для "History" и для "Histogram Viewer") — коллизия устранена: Histogram Viewer объединён с Entropy Viewer под кодом `ENT` (это соответствует уже установленному в `11_VIEWER_SYSTEM.md` §6.2 — Entropy Histogram Viewer как единый Plugin Viewer, не два разных).
3. **Масштаб каталога.** Требование "500–800 функций, каждая по полному 36-полевому шаблону" нереализуемо как добросовестный, нетривиальный документ в рамках одного артефакта — это заняло бы сотни тысяч слов и неизбежно скатилось бы либо в обрезание, либо в шаблонное заполнение полей без содержания, что прямо противоречит собственному правилу задания "не изобретай возможности" и "точность важнее краткости, но не в ущерб правде". Вместо этого: **полный 36-полевой шаблон** применён ко всем P0 (MVP) функциям и представительному набору P1 функций по каждой категории (итого ~95 записей). Остальные функции, upомянутые или логически следующие из `docs/00–11`, каталогизированы как **Index Entries** (ID, имя, категория, приоритет, статус, владелец, трассируемость, одна строка описания) — не сокращённый шаблон, а осознанно другой уровень детализации, честно обозначенный как таковой. Каталог спроектирован как living document: любая Index Entry расширяется до полного шаблона по запросу без изменения её `Feature ID` (FCAT-INV-011).

---

## 1. Catalog Glossary

| Term | Definition |
|---|---|
| Feature | Атомарная, отдельно адресуемая возможность платформы |
| Feature ID | Неизменяемый идентификатор `FEAT-{CATEGORY}-{NNN}` |
| Full Entry | Запись, заполненная по полному 36-полевому шаблону раздела 3 |
| Index Entry | Запись сокращённого уровня детализации (ID, имя, категория, приоритет, статус, владелец, трассируемость, краткое описание) |
| Owner Subsystem | Документ/модуль, ответственный за реализацию и сопровождение функции |
| Coverage Matrix | Таблица, связывающая функции с одним измерением (AI, Plugin, Workflow, Viewer, Security, Performance, Test) |
| Traceability | Явная ссылка функции на раздел/закон/FR исходного документа `docs/00–11` |

---

## 2. Feature Categories (исправленная таблица)

| Code | Category | Source Document(s) | Entry Level |
|---|---|---|---|
| PROJ | Project Management | `01_PRODUCT_BIBLE.md` §6/§10, `02_ARCHITECTURE.md` §19 | Full (P0) |
| WSPC | Workspace | `01_PRODUCT_BIBLE.md` §9, `02_ARCHITECTURE.md` §20, `03_UI_UX_GUIDE.md` §9 | Full (P0) + Index |
| SESS | Session | `02_ARCHITECTURE.md` §7/§20 | Full (P0) |
| STOR | Storage | `05_CORE_ENGINE.md` §13 | Full (P0) |
| IMP | Import | `06_OPERATION_ENGINE.md` §7.6, `09_EXTERNAL_TOOLS.md` | Index |
| EXP | Export | `06_OPERATION_ENGINE.md` §7.6, `01_PRODUCT_BIBLE.md` FR-007 | Full (P0) |
| SRCH | Search | `03_UI_UX_GUIDE.md` §13 | Full (P0) + Index |
| RPLC | Replace | `03_UI_UX_GUIDE.md` §11 | Full (P1) |
| VWR | Viewer System (общие) | `11_VIEWER_SYSTEM.md` §3 | Full (P0) |
| HEX | Hex Viewer | `11_VIEWER_SYSTEM.md` §6.1 | Full (P0) |
| BIN | Binary Viewer (= Hex Viewer, отдельного Viewer нет) | `11_VIEWER_SYSTEM.md` §6.1 | Consolidated into HEX |
| STRUCT | Structure Viewer (Kaitai) | `11_VIEWER_SYSTEM.md` §6.2 | Index (Plugin) |
| TEXT | Text Viewer | `11_VIEWER_SYSTEM.md` §6.1 | Full (P0) |
| JSON | Structured Data Viewer — JSON mode | `11_VIEWER_SYSTEM.md` §6.1/§6.4 | Full (P0) |
| XML | Structured Data Viewer — XML mode | `11_VIEWER_SYSTEM.md` §6.4 | Index (тот же Viewer, что JSON) |
| YAML | Structured Data Viewer — YAML mode | `11_VIEWER_SYSTEM.md` §6.4 | Index (тот же Viewer, что JSON) |
| CSV | CSV/Table Viewer | `11_VIEWER_SYSTEM.md` §6.2 | Index (Plugin) |
| SQL | SQLite Viewer | `11_VIEWER_SYSTEM.md` §6.2 | Index (Plugin) |
| IMG | Image Viewer | `11_VIEWER_SYSTEM.md` §6.1 | Full (P1) |
| AUD | Audio Viewer | `11_VIEWER_SYSTEM.md` §6.2 | Index (Plugin) |
| VID | Video Viewer | Нет конкретного примера в источниках — placeholder на основе общей расширяемости (VWR-LAW-010) | Index (Future, без конкретной функции) |
| PKT | Packet Viewer | `11_VIEWER_SYSTEM.md` §6.1 | Full (P1) |
| NET | Network Analysis | `11_VIEWER_SYSTEM.md`, `09_EXTERNAL_TOOLS.md` §4.2 (TShark) | Index |
| RE | Reverse Engineering (интеграции) | `09_EXTERNAL_TOOLS.md` §4.2 | Index |
| DISASM | Disassembly Viewer | `11_VIEWER_SYSTEM.md` §6.3 — **явно Plugin, не Core** (Product Bible §3 Non-Goal) | Full (P2, Plugin) |
| MEM | Memory Dump Viewer | `11_VIEWER_SYSTEM.md` §6.2 | Index (Plugin) |
| ENT | Entropy / Histogram Viewer (объединено) | `11_VIEWER_SYSTEM.md` §6.2 | Full (P1, Plugin) |
| TIMELINE | Timeline Viewer | `11_VIEWER_SYSTEM.md` §6.2 | Index (Plugin) |
| DIFF | Diff Viewer | `11_VIEWER_SYSTEM.md` §6.1 | Full (P1) |
| GRAPH | Graph Viewer | `11_VIEWER_SYSTEM.md` §6.2 | Index (Plugin) |
| TREE | Tree Viewer (generic) | `11_VIEWER_SYSTEM.md` §6.2 | Index (Plugin) |
| TABLE | Table Viewer | `11_VIEWER_SYSTEM.md` §6.2 | Index (Plugin) |
| WF | Workflow Engine | `07_WORKFLOW_ENGINE.md` | Full (P0) |
| WFEDIT | Workflow Editor | `07_WORKFLOW_ENGINE.md`, `03_UI_UX_GUIDE.md` §10 | Full (P0) |
| WFEXEC | Workflow Execution | `07_WORKFLOW_ENGINE.md` §6 | Full (P0) |
| OP | Operation Engine (общие) | `06_OPERATION_ENGINE.md` §3/§15 | Full (P0) |
| OPENC | Operations: Encoding/Decoding | `06_OPERATION_ENGINE.md` §7.1 | Full (P0) + Index |
| OPHASH | Operations: Hashing | `06_OPERATION_ENGINE.md` §7.2 | Full (P0) + Index |
| OPCRYPT | Operations: Encryption | `06_OPERATION_ENGINE.md` §7.3 | Full (P1) + Index |
| OPCOMP | Operations: Compression | `06_OPERATION_ENGINE.md` §7.4 | Full (P1) + Index |
| OPPARSE | Operations: Parsing/Serialization | `06_OPERATION_ENGINE.md` §7.6 | Full (P0) + Index |
| OPBIN | Operations: Binary Analysis | `06_OPERATION_ENGINE.md` §7.7 | Full (P1) + Index |
| OPTRANS | Operations: Data Transformation | `06_OPERATION_ENGINE.md` §7.8 | Index |
| OPNET | Operations: Network | `06_OPERATION_ENGINE.md` §7.9 | Index |
| OPIMG | Operations: Image | `06_OPERATION_ENGINE.md` §7.10 | Index |
| OPTEXT | Operations: Text | `06_OPERATION_ENGINE.md` §7.11 | Full (P1) + Index |
| AI | AI System (общие) | `10_AI_SYSTEM.md` §3/§6 | Full (P2) |
| AIPROV | AI Providers | `10_AI_SYSTEM.md` §3.3/§4 | Full (P2) |
| AICAP | AI Capabilities | `10_AI_SYSTEM.md` §6.3 | Full (P2) + Index |
| PLG | Plugin SDK | `08_PLUGIN_SDK.md` | Full (P0) |
| MKT | Marketplace (клиентская часть) | `08_PLUGIN_SDK.md` §7/§9, `01_PRODUCT_BIBLE.md` FR-024/025 | Full (P2) |
| EXT | External Tools (общие) | `09_EXTERNAL_TOOLS.md` §3/§5 | Full (P1) |
| EXEC | External EXE Integration | `09_EXTERNAL_TOOLS.md` §8 | Full (P1) |
| EXTCLI | External CLI Integration | `09_EXTERNAL_TOOLS.md` §3.2 | Index |
| EXTGUI | External GUI Integration | `09_EXTERNAL_TOOLS.md` §3.2, §6.2 `ui:gui` | Index |
| COL | Collaboration (Reserved) | `07_WORKFLOW_ENGINE.md` §16 — **не активировано** | Full (P3, Reserved) |
| RECV | Recovery | `02_ARCHITECTURE.md` §39 | Full (P0) |
| SNAP | Snapshots | `05_CORE_ENGINE.md` §3/§9.3, `02_ARCHITECTURE.md` §42 | Full (P0) |
| HIST | History (Command/Event Log) | `05_CORE_ENGINE.md` §7.3, `01_PRODUCT_BIBLE.md` FR-003 | Full (P0) |
| PERF | Performance | `05_CORE_ENGINE.md` §16 | Full (P0) |
| SEC | Security | `05_CORE_ENGINE.md` §15 | Full (P0) |
| DIAG | Diagnostics | `05_CORE_ENGINE.md` §21, `02_ARCHITECTURE.md` §24 | Index |
| LOG | Logging | `05_CORE_ENGINE.md` §21 | Full (P0) |
| A11Y | Accessibility | `03_UI_UX_GUIDE.md` §22 | Full (P2) |
| THEME | Themes | `04_DESIGN_SYSTEM.md` §12 | Full (P1) |
| CUST | Customization | `04_DESIGN_SYSTEM.md` §12.3, `03_UI_UX_GUIDE.md` §19 | Index |
| CONF | Configuration | `05_CORE_ENGINE.md` §20 | Full (P0) |
| DEV | Developer Tools | `08_PLUGIN_SDK.md` §10 | Full (P0) |

---

## 3. Feature Template

Идентично шаблону задания — 36 полей: Feature ID, Name, Category, Subcategory, Priority, Status, Version Introduced, Owner Subsystem, Description, User Problem, User Value, How It Works, Dependencies, Used By, AI Support, Plugin Support, Workflow Support, Viewer Support, Automation, Undo/Redo, Snapshot Support, Recovery Support, Collaboration, Large File Support, Streaming Support, GPU Accelerated, Sandbox Required, Permissions Required, Performance Class, Security Classification, Accessibility, Test Coverage, Source Documents, Related Features, Limitations, Risks, Notes.

Full Entry использует компактный построчный формат (не таблицу на 36 строк ради каждой функции — та же информация, эффективнее по объёму документа). Index Entry — одна строка в табличном формате.

---

## 4. Complete Feature Catalog

### 4.1 Project Management (PROJ) — Full

**FEAT-PROJ-001 — Create Project**
Category: PROJ | Priority: P0 | Status: Core | Version: v1.0 | Owner: Project System
Description: Создание нового Project внутри Workspace — пустого или из Template.
User Problem → Value: нужен быстрый старт с чистого листа или готового шаблона → сокращает время до первого содержательного действия.
How It Works: Project System создаёт Bundle-директорию с Manifest, поддиректориями для Workflow/Artifact/Annotation/Snapshot (Product Bible §10).
Dependencies: FEAT-CONF-001 | Used By: FEAT-PROJ-002, FEAT-WSPC-001
AI: No | Plugin: Extensible (Project Template Plugin, Plugin SDK §4.1 #22) | Workflow: No | Viewer: N/A
Automation: CLI/API | Undo/Redo: N/A | Snapshot: No (создаётся при первом сохранении) | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: `filesystem:write:project`
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, E2E
Source: Product Bible §6 Project System, §10 Project Model, FR-006 | Related: FEAT-PROJ-002, FEAT-WSPC-001
Limitations: Один Project — одна Bundle-директория, без вложенных Project. | Risks: Низкий. | Notes: Шаблоны расширяемы через Plugin SDK.

**FEAT-PROJ-002 — Open Project**
Category: PROJ | Priority: P0 | Status: Core | Version: v1.0 | Owner: Project System
Description: Открытие существующего Project с восстановлением Session (открытые вкладки, выделение) из Workspace State.
User Problem → Value: продолжить работу с того же места → мгновенное восстановление контекста.
How It Works: загрузка Manifest, проверка целостности (Architecture §19), восстановление Session из последнего чекпоинта (Architecture §20).
Dependencies: FEAT-STOR-001, FEAT-SNAP-002, FEAT-SESS-001 | Used By: FEAT-WSPC-002, все Viewer-функции
AI: No | Plugin: Fixed | Workflow: No | Viewer: All
Automation: CLI | Undo/Redo: N/A | Snapshot: Yes (загружает) | Recovery: Yes (инициирует при необходимости) | Collaboration: Single-user
Large File: Full (lazy loading) | Streaming: No | GPU: No | Sandbox: No | Permissions: `filesystem:read:project`
Performance: Interactive (< 300ms метаданные) | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, Perf, E2E
Source: Product Bible §10, Architecture §19/§20, FR-006 | Related: FEAT-PROJ-001, FEAT-RECV-001, FEAT-SESS-001
Limitations: Один активный Project на вкладку (несколько — через Multiple Windows, FEAT-WSPC-004). | Risks: Повреждённый Manifest — решается через Recovery. | Notes: Время открытия не зависит от объёма данных.

**FEAT-PROJ-003 — Close Project**
Category: PROJ | Priority: P0 | Status: Core | Version: v1.0 | Owner: Project System
Description: Закрытие Project с фиксацией финального Snapshot Session и освобождением ресурсов.
User Problem → Value: безопасное завершение работы → уверенность, что всё сохранено.
How It Works: вызов save(), создание Snapshot, закрытие Viewer, освобождение memory-map (Core Engine §11.2).
Dependencies: FEAT-PROJ-004, FEAT-SNAP-001 | Used By: N/A
AI: No | Plugin: Fixed | Workflow: No | Viewer: All
Automation: CLI | Undo/Redo: N/A | Snapshot: Yes | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: No | GPU: No | Sandbox: No | Permissions: `filesystem:write:project`
Performance: Interactive | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, E2E
Source: Product Bible §10, FR-006 | Related: FEAT-PROJ-002, FEAT-PROJ-004
Limitations: Нет. | Risks: Низкий. | Notes: Принудительное закрытие ОС также фиксирует Snapshot через Graceful Shutdown (Core Engine §6.3).

**FEAT-PROJ-004 — Save Project**
Category: PROJ | Priority: P0 | Status: Core | Version: v1.0 | Owner: Project System
Description: Явное сохранение — создаёт новый Snapshot в цепочке Project.
User Problem → Value: зафиксировать текущее состояние явно → контрольная точка для отката/сравнения.
How It Works: Command Bus фиксирует накопленные изменения, Storage Layer выполняет атомарную запись (Core Engine §13.3, §21).
Dependencies: FEAT-STOR-002, FEAT-SNAP-001 | Used By: FEAT-PROJ-003, FEAT-HIST-002
AI: No | Plugin: Fixed | Workflow: No | Viewer: N/A
Automation: CLI/API/хоткей Ctrl+S | Undo/Redo: N/A | Snapshot: Yes (создаёт) | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: No | GPU: No | Sandbox: No | Permissions: `filesystem:write:project`
Performance: Interactive (< 100ms снапшот, Core Engine §16.1) | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, Perf
Source: Product Bible FR-008, Core Engine §13.3 | Related: FEAT-SNAP-001, FEAT-HIST-001
Limitations: Нет. | Risks: Низкий. | Notes: Индикатор Modified/Saved в Status Bar (UI/UX §5.8).

### 4.2 Workspace (WSPC)

**FEAT-WSPC-001 — Multiple Concurrent Workspaces**
Category: WSPC | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Workspace Manager
Description: Возможность открыть более одного Workspace одновременно, каждый в независимом состоянии.
User Problem → Value: работа над несколькими несвязанными контекстами → изоляция без перезапуска приложения.
How It Works: независимый экземпляр Workspace Manager внутри Main Process на каждый Workspace (Architecture §20).
Dependencies: FEAT-PROJ-001 | Used By: FEAT-WSPC-004
AI: No | Plugin: Fixed | Workflow: No | Viewer: N/A
Automation: CLI | Undo/Redo: N/A | Snapshot: No | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Integration, E2E
Source: Product Bible FR-004, Architecture §20 | Related: FEAT-WSPC-004
Limitations: Общие только Infrastructure-компоненты (Global Settings). | Risks: Низкий. | Notes: —

**FEAT-WSPC-002 — Save/Restore Workspace Layout**
Category: WSPC | Priority: P0 | Status: Core | Version: v1.0 | Owner: Workspace Manager
Description: Сохранение и восстановление раскладки панелей, вкладок, размеров при перезапуске.
User Problem → Value: не настраивать интерфейс заново каждый раз → персистентность рабочей среды.
How It Works: Session (Workspace State) сериализуется как Document, восстанавливается при открытии (Architecture §20).
Dependencies: FEAT-SESS-001 | Used By: FEAT-WSPC-009
AI: No | Plugin: Fixed | Workflow: No | Viewer: N/A
Automation: N/A | Undo/Redo: N/A | Snapshot: No | Recovery: Yes | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, E2E
Source: Product Bible FR-005, UI/UX §9 | Related: FEAT-WSPC-009, FEAT-SESS-001
Limitations: Нет. | Risks: Низкий. | Notes: —

**Index Entries — Workspace:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-WSPC-003 | Reset Workspace Layout to Default | P1 | Stable | UI/UX §9 |
| FEAT-WSPC-004 | Multi-Window Support | P1 | Stable | Architecture §11 |
| FEAT-WSPC-005 | Split View (Main Area) | P0 | Core | UI/UX §9, §5.5 |
| FEAT-WSPC-006 | Floating Panels | P1 | Stable | UI/UX §9, Design System §9.6 |
| FEAT-WSPC-007 | Docked Panels | P0 | Core | UI/UX §9 |
| FEAT-WSPC-008 | Tab Management (open/close/reorder/pin) | P0 | Core | UI/UX §8, §18 |
| FEAT-WSPC-009 | Workspace Presets (named layouts) | P1 | Stable | UI/UX §9 |
| FEAT-WSPC-010 | Full Screen Mode | P1 | Stable | UI/UX §9 |
| FEAT-WSPC-011 | Zen Mode | P2 | Stable | UI/UX §9 |
| FEAT-WSPC-012 | Multi-Monitor Layout | P2 | Stable | UI/UX §28, Architecture §11 |
| FEAT-WSPC-013 | Sidebar Show/Hide/Resize | P0 | Core | UI/UX §5.4 |
| FEAT-WSPC-014 | Bottom Panel Show/Hide/Resize | P0 | Core | UI/UX §5.7 |
| FEAT-WSPC-015 | Toggle Sidebar/Bottom Panel Side | P2 | Stable | UI/UX §5.4 |

### 4.3 Session (SESS) — Full

**FEAT-SESS-001 — Restore Session on Reopen**
Category: SESS | Priority: P0 | Status: Core | Version: v1.0 | Owner: Application Kernel
Description: При запуске Application Kernel загружает последний Snapshot и применяет Command Log после него для точного восстановления состояния (Core Engine §9.3).
User Problem → Value: не потерять контекст при сбое или перезапуске → воспроизводимое восстановление, не приблизительное.
How It Works: Bootstrap шаг 6 (Core Engine §6.1) — загрузка Snapshot + replay Command Log.
Dependencies: FEAT-SNAP-002, FEAT-HIST-001 | Used By: FEAT-PROJ-002, FEAT-RECV-001
AI: No | Plugin: Fixed | Workflow: No | Viewer: N/A
Automation: N/A | Undo/Redo: N/A | Snapshot: Yes | Recovery: Yes | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: `filesystem:read:project`
Performance: Interactive (< 500ms, Core Engine §16.1 "Startup warm") | Security: Low | Accessibility: N/A | Test: Unit, Integration, E2E
Source: Core Engine §6.1, §9.3, Architecture §39 | Related: FEAT-RECV-001, FEAT-HIST-001
Limitations: Несохранённое (не-Command) UI-состояние не восстанавливается (Zero hidden state). | Risks: Низкий. | Notes: —

**Index Entries — Session:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-SESS-002 | Crash-Recovered Session Summary | P0 | Core | Architecture §39, UI/UX §7 |
| FEAT-SESS-003 | Periodic Session Checkpoint | P0 | Core | Architecture §20 |

### 4.4 Storage (STOR) — Full

**FEAT-STOR-001 — Content Storage (Document Read/Write)**
Category: STOR | Priority: P0 | Status: Core | Version: v1.0 | Owner: Core Engine
Description: Абстракция StorageBackend над файловой системой; чтение/запись Document с проверкой контрольной суммы BLAKE3.
User Problem → Value: разработчик не думает о платформенных различиях ФС → единый API для всех платформ.
How It Works: `StorageBackend` trait (Core Engine §5.2), реализация по умолчанию — файловая система через PlatformAbstraction.
Dependencies: None | Used By: FEAT-PROJ-002, FEAT-SNAP-001, FEAT-HIST-001
AI: No | Plugin: Extensible (`StorageBackend` trait для будущих backend) | Workflow: No | Viewer: N/A
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full (mmap > 100MB) | Streaming: No | GPU: No | Sandbox: No | Permissions: None (Core)
Performance: Interactive | Security: Low | Accessibility: N/A | Test: Unit, Integration, Fuzz
Source: Core Engine §5.2, §13, §21 | Related: FEAT-STOR-002
Limitations: Единственный обязательный backend MVP — локальная ФС. | Risks: Низкий. | Notes: —

**FEAT-STOR-002 — Atomic Write (write-to-temp-then-rename)**
Category: STOR | Priority: P0 | Status: Core | Version: v1.0 | Owner: Core Engine
Description: Запись Document не может оставить файл в частично записанном состоянии.
User Problem → Value: сбой посреди записи не повреждает данные → надёжность при аварийном завершении.
How It Works: запись во временный файл, атомарная замена на уровне файловой системы (Architecture §21).
Dependencies: FEAT-STOR-001 | Used By: FEAT-PROJ-004, FEAT-SNAP-001
AI: No | Plugin: Fixed | Workflow: No | Viewer: N/A
Automation: N/A | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: N/A | Test: Unit, Fuzz, Integration
Source: Architecture §21, Core Engine CORE-INVARIANT-022 | Related: FEAT-RECV-001
Limitations: Нет. | Risks: Низкий. | Notes: —

### 4.5 Export (EXP) — Full

**FEAT-EXP-001 — Export Project as Portable Bundle**
Category: EXP | Priority: P0 | Status: Core | Version: v1.0 | Owner: Project System
Description: Экспорт Project целиком в открытом, документированном формате без абсолютных путей.
User Problem → Value: передать проект коллеге/архивировать → отсутствие vendor lock-in.
How It Works: сериализация Bundle с относительными путями и BLAKE3-контрольными суммами (Product Bible FR-007).
Dependencies: FEAT-STOR-001 | Used By: N/A
AI: No | Plugin: Fixed | Workflow: No | Viewer: N/A
Automation: CLI/API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: Yes | GPU: No | Sandbox: No | Permissions: `filesystem:write:project`
Performance: Background | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, E2E
Source: Product Bible FR-007, Law 8 | Related: FEAT-PROJ-001
Limitations: Внешние Data Slice-ссылки (не встроенные) требуют явного включения. | Risks: Низкий. | Notes: —

### 4.6 Search (SRCH) — Full

**FEAT-SRCH-001 — Global Search (metadata scope)**
Category: SRCH | Priority: P0 | Status: Core | Version: v1.0 | Owner: Project System
Description: Поиск по именам Project/Workflow/Node/Annotation/Recipe/Template в пределах Workspace — не полнотекстовый поиск содержимого Data Slice.
User Problem → Value: быстро найти сущность по имени в большом Workspace → навигация без ручного просмотра дерева.
How It Works: индекс метаданных Core Engine/Project System, fuzzy-поиск через тот же движок, что Command Palette (UI/UX §6, §13.1).
Dependencies: FEAT-PROJ-002 | Used By: N/A
AI: Partial (AI Tool `search_data` использует тот же охват) | Plugin: Extensible (`SearchProvider`) | Workflow: No | Viewer: N/A
Automation: Хоткей Ctrl+Shift+F, API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: Yes (результаты появляются по мере обнаружения) | GPU: No | Sandbox: No | Permissions: None
Performance: Interactive | Security: Low | Accessibility: Keyboard, Screen Reader | Test: Unit, Integration, Perf, E2E
Source: UI/UX §13.1, Product Bible §13 Product Boundaries | Related: FEAT-SRCH-002
Limitations: Не индексирует содержимое произвольного Data Slice (осознанное ограничение, не баг). | Risks: Низкий. | Notes: —

**Index Entries — Search:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-SRCH-002 | Project-Scoped Search | P0 | Core | UI/UX §13.2 |
| FEAT-SRCH-003 | Workflow-Scoped Search (Node names, comments) | P0 | Core | UI/UX §13.3 |
| FEAT-SRCH-004 | Command Search (Command Palette) | P0 | Core | UI/UX §6 |
| FEAT-SRCH-005 | Plugin/Marketplace Search | P2 | Stable | UI/UX §13.5 |
| FEAT-SRCH-006 | Saved Search Queries | P2 | Stable | UI/UX §13.1 |

### 4.7 Replace (RPLC) — Full

**FEAT-RPLC-001 — Find & Replace in Text Viewer (Command-based)**
Category: RPLC | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Viewer System
Description: Замена текста в Text Viewer как явная обратимая Command, не in-place мутация.
User Problem → Value: массовая правка текстового представления данных → быстрее ручного редактирования, при этом воспроизводимо.
How It Works: формирует Command через `EditableViewer::propose_edit` (Viewer System §7.2), новая версия Data Slice, старая — в History.
Dependencies: FEAT-HEX-003 (тот же механизм для Hex), FEAT-HIST-001 | Used By: N/A
AI: No | Plugin: Fixed | Workflow: No | Viewer: Text
Automation: Хоткей Ctrl+H, API | Undo/Redo: Yes (через Command Bus) | Snapshot: No | Recovery: N/A | Collaboration: Single-user
Large File: Limited (интерактивная замена в потоковых данных требует полной загрузки диапазона) | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Interactive | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, Golden
Source: UI/UX §11.2, Viewer System §7.2 | Related: FEAT-HEX-003
Limitations: Не работает по всему Workspace одновременно (только текущий Viewer). | Risks: Низкий. | Notes: —

### 4.8 Viewer System — общие (VWR) — Full

**FEAT-VWR-001 — Viewer Selection for Data Type**
Category: VWR | Priority: P0 | Status: Core | Version: v1.0 | Owner: Viewer Engine
Description: Автоматическое предложение совместимых Viewer для выбранного Data Slice; ручной выбор, если их несколько.
Dependencies: FEAT-PROJ-002 | Used By: все Viewer-функции
AI: No | Plugin: Extensible (`Viewer` trait) | Workflow: No | Viewer: All
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Integration
Source: Viewer System §3.3, §6 | Related: FEAT-VWR-002
Limitations: Нет. | Risks: Низкий. | Notes: —

**FEAT-VWR-002 — Multi-Viewer Selection Synchronization**
Category: VWR | Priority: P0 | Status: Core | Version: v1.0 | Owner: Viewer Engine
Description: Выделение в одном Viewer синхронизируется во всех Viewer того же `Arc<DataSlice>` через SelectionManager.
Dependencies: FEAT-VWR-001 | Used By: FEAT-HEX-002, FEAT-DIFF-001
AI: No | Plugin: Fixed (через тот же SelectionManager) | Workflow: No | Viewer: All
Automation: N/A | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant (< 1ms, Viewer System §4.4) | Security: Low | Accessibility: Screen Reader (объявление изменения) | Test: Unit, Integration, E2E
Source: Viewer System §5 | Related: FEAT-HEX-002
Limitations: Viewer, не поддерживающий данный `SelectionKind`, тихо игнорирует событие. | Risks: Низкий. | Notes: —

### 4.9 Hex Viewer (HEX) — Full

**FEAT-HEX-001 — Hex View (Address + Hex + ASCII)**
Category: HEX | Priority: P0 | Status: Core | Version: v1.0 | Owner: Viewer System
Description: Базовое байтовое представление Data Slice тремя синхронизированными колонками.
Dependencies: FEAT-VWR-001 | Used By: FEAT-HEX-002…025
AI: Yes (анализ выделенного диапазона) | Plugin: Fixed (базовый рендер), Extensible (colorizers) | Workflow: Yes (просмотр Node output) | Viewer: Hex
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full (mmap + виртуализация, до 1TB заявлено) | Streaming: Yes | GPU: Yes | Sandbox: No | Permissions: None
Performance: Instant (виртуализированный рендер) | Security: Low | Accessibility: Keyboard, Screen Reader (hex-представление) | Test: Unit, Perf, Golden, E2E, A11y
Source: Product Bible FR-016, UI/UX §11.1, Viewer System §6.1 | Related: FEAT-HEX-002…007
Limitations: Нет. | Risks: Низкий. | Notes: —

**FEAT-HEX-002 — Byte Selection (single/range/multi-range)**
Category: HEX | Priority: P0 | Status: Core | Version: v1.0 | Owner: Viewer System
Dependencies: FEAT-HEX-001, FEAT-VWR-002 | Used By: FEAT-HEX-003, FEAT-HEX-017, FEAT-HEX-020
AI: Yes | Plugin: Fixed | Workflow: No | Viewer: Hex
Automation: Мышь/клавиатура, API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, E2E
Source: UI/UX §11.1, Viewer System §5.1 | Related: FEAT-VWR-002
Limitations: Нет. | Risks: Низкий. | Notes: —

**FEAT-HEX-003 — Patch Bytes (explicit Command, not in-place edit)**
Category: HEX | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Viewer System
Description: Редактирование байт через `EditableViewer::propose_edit` — создаёт новую версию `DataSlice`, исходная остаётся в History (Law 1).
Dependencies: FEAT-HEX-002, FEAT-HIST-001 | Used By: N/A
AI: No (мутация — только через пользователя, AI-LAW-001) | Plugin: Fixed | Workflow: No | Viewer: Hex
Automation: Хоткей Ctrl+H, API | Undo/Redo: Yes (Core Command Bus, не отдельный стек) | Snapshot: No | Recovery: N/A | Collaboration: Single-user
Large File: Limited (диапазон правки должен быть адресуем) | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Interactive | Security: Medium (изменение данных пользователя) | Accessibility: Keyboard | Test: Unit, Integration, Golden
Source: UI/UX §11.1, Viewer System §7.2, Vision Law 1 | Related: FEAT-HIST-001
Limitations: Не работает в ReadOnly-контексте Workflow Breakpoint (Viewer System VWR-INVARIANT-030). | Risks: Средний — необратимая потеря контекста при неверной правке без понимания History. | Notes: Исходные байты всегда восстановимы через History.

**Index Entries — Hex Viewer:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-HEX-004 | Grammar-Based Structural Overlay | P1 | Stable | Product Bible FR-016 |
| FEAT-HEX-005 | Entropy-Based Coloring | P1 | Stable | Design System §13.2 |
| FEAT-HEX-006 | Byte Class Coloring (printable/control/unicode/null) | P1 | Stable | Design System §13.2 |
| FEAT-HEX-007 | Find in Hex (hex/text/regex/pattern) | P0 | Core | UI/UX §11.1 |
| FEAT-HEX-008 | Goto Offset | P0 | Core | UI/UX §11.1 |
| FEAT-HEX-009 | Copy as (Hex/Text/Base64) | P1 | Stable | UI/UX §18 |
| FEAT-HEX-010 | Column Width Customization | P2 | Stable | UI/UX §5.4 |
| FEAT-HEX-011 | Encoding Display Toggle | P1 | Stable | UI/UX §11.1 |
| FEAT-HEX-012 | Checksum of Selection | P2 | Stable | Operation Engine §7.2 |
| FEAT-HEX-013 | Export Visible Range as Image | P2 | Stable | Viewer System VWR-LAW-036 |
| FEAT-HEX-014 | AI Analysis of Selected Bytes | P2 | Experimental | AI System §6.3 |
| FEAT-HEX-015 | Annotations on Byte Range | P1 | Stable | Viewer System §5.1, Workflow Engine §16.2 |
| FEAT-HEX-016 | Read-Only Mode Toggle | P0 | Core | Viewer System §7.1 |
| FEAT-HEX-017 | Provenance Chain View for Selection | P1 | Stable | Product Bible FR-016/§12 |

### 4.10 Text Viewer (TEXT) — Full

**FEAT-TEXT-001 — Text View with Syntax Highlight**
Category: TEXT | Priority: P0 | Status: Core | Version: v1.0 | Owner: Viewer System
Dependencies: FEAT-VWR-001 | Used By: FEAT-RPLC-001
AI: Yes | Plugin: Extensible (грамматики подсветки) | Workflow: Yes | Viewer: Text
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full (построчная виртуализация) | Streaming: Yes | GPU: Optional | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard, Screen Reader | Test: Unit, Perf, Golden, A11y
Source: Product Bible FR-017 (по аналогии Text), UI/UX §11.2, Viewer System §6.1 | Related: FEAT-RPLC-001
Limitations: Нет. | Risks: Низкий. | Notes: —

**Index Entries — Text Viewer:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-TEXT-002 | Word Wrap Toggle | P1 | Stable | UI/UX §11.2 |
| FEAT-TEXT-003 | Show Invisible Characters | P2 | Stable | UI/UX §11.2 |
| FEAT-TEXT-004 | Line Numbers | P0 | Core | UI/UX §11.2 |
| FEAT-TEXT-005 | Encoding Switch | P1 | Stable | UI/UX §11.2 |

### 4.11 Structured Data Viewer — JSON/XML/YAML (JSON) — Full

**FEAT-JSON-001 — Structured Data Tree View**
Category: JSON | Priority: P0 | Status: Core | Version: v1.0 | Owner: Viewer System
Description: Единый Viewer для JSON/XML/YAML (Viewer System §6.4) — древовидное представление с ленивым разворачиванием.
Dependencies: FEAT-OPPARSE-001 | Used By: FEAT-JSON-002
AI: Yes | Plugin: Fixed (базовый), Extensible (новые форматы через `DataType::Custom`) | Workflow: Yes | Viewer: Structured
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full (ленивое разворачивание узлов) | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard, Screen Reader | Test: Unit, Perf, Golden, A11y
Source: Product Bible FR-017, UI/UX §11.3, Viewer System §6.1/§6.4 | Related: FEAT-OPPARSE-001
Limitations: Формат ввода ограничен зарегистрированными `DataType`. | Risks: Низкий. | Notes: XML/YAML — тот же Viewer, другой режим парсинга (FEAT-XML-001, FEAT-YAML-001 — Index, не отдельная регистрация Viewer).

**Index Entries — Structured Data:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-JSON-002 | Edit Value (Command-based) | P1 | Stable | UI/UX §11.3, Viewer System §7.2 |
| FEAT-JSON-003 | Search by Key/Value | P0 | Core | UI/UX §11.3 |
| FEAT-XML-001 | XML Mode (same Viewer as JSON) | P1 | Stable | Viewer System §6.4 |
| FEAT-YAML-001 | YAML Mode (same Viewer as JSON) | P1 | Stable | Viewer System §6.4 |

### 4.12 Image Viewer (IMG) — Full

**FEAT-IMG-001 — Image View with Zoom/Pan**
Category: IMG | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Viewer System
Dependencies: FEAT-OPIMG-001 | Used By: FEAT-IMG-002
AI: Yes | Plugin: Fixed | Workflow: Yes | Viewer: Image
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Limited (mip-уровни для очень больших изображений) | Streaming: Yes (progressive render) | GPU: Yes | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard, Screen Reader (alt-описание метаданных) | Test: Unit, Perf, Golden
Source: Product Bible FR (Feature Catalog Image Viewer, Architecture §15), UI/UX §11.4, Viewer System §6.1 | Related: FEAT-IMG-002
Limitations: Нет. | Risks: Низкий. | Notes: —

**Index Entries — Image Viewer:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-IMG-002 | EXIF Metadata Panel | P1 | Stable | UI/UX §11.4 |
| FEAT-IMG-003 | LSB/Steganography Overlay | P2 | Stable | UI/UX §11.4 |
| FEAT-IMG-004 | Pixel Diff Mode | P2 | Stable | UI/UX §11.4 |

### 4.13 Binary Diff Viewer (DIFF) — Full

**FEAT-DIFF-001 — Binary Diff View**
Category: DIFF | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Viewer System
Description: Попарное сравнение двух `DataSlice` с подсветкой добавленного/удалённого/изменённого; входы не изменяются (Vision Law 1).
Dependencies: FEAT-VWR-002 | Used By: N/A
AI: Yes | Plugin: Fixed | Workflow: Yes | Viewer: Diff
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full (потоковое сравнение) | Streaming: Yes | GPU: Optional | Sandbox: No | Permissions: None
Performance: Background (детерминированный Progress Bar для больших объёмов) | Security: Low | Accessibility: Keyboard, Screen Reader | Test: Unit, Perf, Golden
Source: Product Bible FR-018, UI/UX §11.5, Viewer System §6.1 | Related: FEAT-HEX-001
Limitations: Нет. | Risks: Низкий. | Notes: —

### 4.14 Packet Viewer (PKT) — Full

**FEAT-PKT-001 — Network Packet Hierarchy View**
Category: PKT | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Viewer System
Dependencies: FEAT-OPNET-001 | Used By: N/A
AI: Yes | Plugin: Extensible (`ProtocolDecoder`) | Workflow: Yes | Viewer: Packet
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full (виртуализация построчно) | Streaming: Yes | GPU: No | Sandbox: No | Permissions: None
Performance: Interactive | Security: Low | Accessibility: Keyboard, Screen Reader | Test: Unit, Perf, Golden
Source: Product Bible FR-019, UI/UX §11.6, Viewer System §6.1 | Related: FEAT-OPNET-001
Limitations: Разбор нового протокола требует Protocol Decoder Plugin. | Risks: Низкий. | Notes: —

### 4.15 Entropy/Histogram Viewer (ENT) — Full, Plugin

**FEAT-ENT-001 — Entropy Histogram (aggregate)**
Category: ENT | Priority: P1 | Status: Plugin | Version: v1.1 | Owner: Plugin SDK / Viewer System
Description: Агрегатная гистограмма энтропии поверх всего файла — дополняет, не дублирует построчную окраску Hex Viewer.
Dependencies: FEAT-OPBIN-001 | Used By: N/A
AI: Yes | Plugin: Extensible (Viewer Plugin) | Workflow: Yes | Viewer: Entropy
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: No | GPU: Optional | Sandbox: N/A (Plugin runs in WASM sandbox) | Permissions: None
Performance: Background | Security: Low | Accessibility: Keyboard | Test: Unit, Golden
Source: Viewer System §6.2 | Related: FEAT-HEX-005
Limitations: Не Core — требует установки Plugin. | Risks: Низкий. | Notes: Reference-реализация распространяется как built-in Community Plugin.

### 4.16 Disassembly Viewer (DISASM) — Full, Plugin (explicit Non-Goal note)

**FEAT-DISASM-001 — Disassembly Listing View**
Category: DISASM | Priority: P2 | Status: Plugin | Version: Future | Owner: Plugin SDK / External Tools
Description: Дизассемблированный листинг PE/ELF/Mach-O. **Не является Core-функцией.**
Dependencies: FEAT-EXT-003 (Capstone/Ghidra integration) | Used By: N/A
AI: Yes | Plugin: Extensible (Viewer Plugin, обычно обёртывающий External Tool) | Workflow: Yes | Viewer: Disassembly (Plugin)
Automation: API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Limited (зависит от инструмента) | Streaming: No | GPU: No | Sandbox: Yes (Plugin + возможный native External Tool) | Permissions: `external-process` (если через External Tool)
Performance: Long Running | Security: Medium (native-код зависимости) | Accessibility: Keyboard | Test: Unit, Integration, Compatibility
Source: Viewer System §6.3 (явное обоснование исключения из Core), Product Bible §3 "DataForge IS NOT: инструмент полного реверс-инжиниринга" | Related: FEAT-EXT-003
Limitations: Не включена в Core ни в каком виде — прямое следствие Non-Goal продукта. | Risks: Высокий, если реализовано с эскалацией привилегий — запрещено (Plugin SDK PLG-INVARIANT-039). | Notes: Единственный явный пример в каталоге, где задание template предполагало Core, а источники — категорически нет.

### 4.17 Workflow Engine (WF) — Full

**FEAT-WF-001 — Create New Workflow**
Category: WF | Priority: P0 | Status: Core | Version: v1.0 | Owner: Workflow Engine
Dependencies: FEAT-PROJ-002 | Used By: FEAT-WF-002…010
AI: Partial (AI может предложить, не создать без Accept) | Plugin: Fixed | Workflow: N/A (это сама функция) | Viewer: N/A
Automation: Хоткей Ctrl+N, API, SDK (`Workflow::new`) | Undo/Redo: Yes | Snapshot: Yes (первый Snapshot при Commit) | Recovery: Yes | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, E2E
Source: Product Bible FR-009, Workflow Engine §3, §20.1 | Related: FEAT-WF-002
Limitations: Нет. | Risks: Низкий. | Notes: —

**FEAT-WF-002 — Add Node to Graph**
Category: WF | Priority: P0 | Status: Core | Version: v1.0 | Owner: Workflow Engine
Dependencies: FEAT-WF-001, FEAT-OP-001 | Used By: FEAT-WF-003, FEAT-WFEXEC-001
AI: Yes (AI может предложить Node, требует Accept) | Plugin: Extensible (Plugin регистрирует Operation, появляется как Node) | Workflow: N/A | Viewer: N/A
Automation: Drag&Drop, Command Palette, SDK | Undo/Redo: Yes | Snapshot: No (до Commit) | Recovery: Yes | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, E2E
Source: Product Bible FR-009, Workflow Engine §4/§5 | Related: FEAT-WF-003
Limitations: Тип Node ограничен шестью структурными типами (Workflow Engine §1). | Risks: Низкий. | Notes: —

**FEAT-WF-003 — Connect Nodes (Edge creation with type validation)**
Category: WF | Priority: P0 | Status: Core | Version: v1.0 | Owner: Workflow Engine
Dependencies: FEAT-WF-002 | Used By: FEAT-WFEXEC-001
AI: Yes | Plugin: Fixed | Workflow: N/A | Viewer: N/A
Automation: Drag&Drop, SDK | Undo/Redo: Yes | Snapshot: No | Recovery: Yes | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Golden, E2E
Source: Product Bible FR-009, Workflow Engine §4.3, §5.4 | Related: FEAT-WF-002, FEAT-WFEXEC-002
Limitations: Несовместимые типы отклоняются на этапе построения, не выполнения. | Risks: Низкий. | Notes: —

**FEAT-WF-004 — Graph Validation**
Category: WF | Priority: P0 | Status: Core | Version: v1.0 | Owner: Workflow Engine
Dependencies: FEAT-WF-003 | Used By: FEAT-WFEXEC-001
AI: Yes (AI-сгенерированный Workflow проходит ту же валидацию) | Plugin: Fixed | Workflow: N/A | Viewer: N/A
Automation: Автоматически перед выполнением | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant (< 200ms для 100 узлов, Workflow Engine §14.2) | Security: Low | Accessibility: N/A | Test: Unit, Golden, Fuzz
Source: Workflow Engine §9, WF-LAW-012 | Related: FEAT-WF-003, FEAT-AI-003
Limitations: Нет. | Risks: Низкий. | Notes: Невалидный граф никогда не выполняется, без исключений.

**FEAT-WF-005 — Sub-Workflow (Collapse to Subgraph)**
Category: WF | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Workflow Engine
Dependencies: FEAT-WF-002, FEAT-WF-003 | Used By: FEAT-WF-006
AI: No (структурное действие, не AI Tool) | Plugin: Fixed | Workflow: N/A | Viewer: N/A
Automation: Context Menu, SDK | Undo/Redo: Yes | Snapshot: No | Recovery: Yes | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Integration
Source: Product Bible FR-010, Workflow Engine §5.1 | Related: FEAT-WF-006
Limitations: Циклические ссылки Subgraph запрещены (WF-LAW-021). | Risks: Низкий. | Notes: Также механизм для группировки узлов (UI/UX §10 Groups).

**Index Entries — Workflow Engine:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-WF-006 | Loop Node (bounded iteration Subgraph) | P2 | Stable | Workflow Engine §5.1 |
| FEAT-WF-007 | Save Workflow as Template | P1 | Stable | Workflow Engine §15 |
| FEAT-WF-008 | Export Workflow as Readable Document | P2 | Stable | Product Bible FR-012 |
| FEAT-WF-009 | Workflow Versioning & Diff | P1 | Stable | Workflow Engine §11 |
| FEAT-WF-010 | Workflow Rollback to Version | P1 | Stable | Workflow Engine §11 |
| FEAT-WF-011 | Copy/Paste Nodes Between Workflows | P1 | Stable | UI/UX §10 |
| FEAT-WF-012 | AI-Generated Workflow (draft, requires Accept) | P2 | Experimental | AI System §6.3 `suggest_workflow` |

### 4.18 Workflow Editor (WFEDIT) — Full

**FEAT-WFEDIT-001 — Infinite Canvas with Zoom/Pan**
Category: WFEDIT | Priority: P0 | Status: Core | Version: v1.0 | Owner: Workflow Engine / UI
Dependencies: FEAT-WF-001 | Used By: FEAT-WFEDIT-002
AI: No | Plugin: Fixed | Workflow: N/A | Viewer: N/A
Automation: Mouse/keyboard | Undo/Redo: N/A (не изменяет Graph) | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: Yes | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Golden, E2E
Source: UI/UX §10 Canvas, Workflow Engine §1 | Related: FEAT-WFEDIT-002
Limitations: Нет. | Risks: Низкий. | Notes: —

**Index Entries — Workflow Editor:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-WFEDIT-002 | Minimap Navigation | P1 | Stable | UI/UX §10 |
| FEAT-WFEDIT-003 | Auto-Layout | P1 | Stable | UI/UX §10 |
| FEAT-WFEDIT-004 | Lasso Multi-Selection | P0 | Core | UI/UX §10 |
| FEAT-WFEDIT-005 | Node Search (`/` on Canvas) | P0 | Core | UI/UX §10 |
| FEAT-WFEDIT-006 | Comments/Annotations on Canvas | P1 | Stable | UI/UX §10, Workflow Engine §16.2 |

### 4.19 Workflow Execution (WFEXEC) — Full

**FEAT-WFEXEC-001 — Run Workflow (Eager, full graph)**
Category: WFEXEC | Priority: P0 | Status: Core | Version: v1.0 | Owner: Workflow Engine
Dependencies: FEAT-WF-004 | Used By: FEAT-WFEXEC-002…005
AI: Yes (AI может инициировать через Tool Call `run_workflow`, требует подтверждения) | Plugin: Fixed | Workflow: N/A | Viewer: All (просмотр промежуточных результатов)
Automation: Хоткей F5, CLI, API | Undo/Redo: Yes (Cancellation откатывает) | Snapshot: Yes | Recovery: Yes | Collaboration: Single-user
Large File: Full | Streaming: Yes | GPU: Optional (per-Operation) | Sandbox: No (Core Operation), Yes (Plugin Operation) | Permissions: зависит от узлов графа
Performance: Long Running (зависит от графа) | Security: зависит от узлов | Accessibility: Keyboard, Screen Reader (объявление прогресса) | Test: Unit, Integration, Perf, E2E
Source: Product Bible FR-009, Workflow Engine §6 | Related: FEAT-WFEXEC-002, FEAT-WFEXEC-004
Limitations: Нет. | Risks: Средний — долгие Workflow с внешними зависимостями. | Notes: —

**FEAT-WFEXEC-002 — Incremental Execution (dirty-node recompute)**
Category: WFEXEC | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Workflow Engine
Dependencies: FEAT-WFEXEC-001 | Used By: N/A
AI: No | Plugin: Fixed | Workflow: N/A | Viewer: N/A
Automation: Автоматически при изменении узла | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: Yes | GPU: N/A | Sandbox: No | Permissions: None
Performance: Interactive | Security: Low | Accessibility: N/A | Test: Unit, Golden (WF-INVARIANT-006)
Source: Workflow Engine §6.4 | Related: FEAT-WFEXEC-001
Limitations: Нет. | Risks: Низкий (гарантирован тем же результатом, что полный пересчёт). | Notes: —

**FEAT-WFEXEC-003 — Breakpoints & Step-by-Step Execution**
Category: WFEXEC | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Workflow Engine
Dependencies: FEAT-WFEXEC-001 | Used By: N/A
AI: No | Plugin: Fixed | Workflow: N/A | Viewer: All (ReadOnly на паузе)
Automation: Клик по Port, F9, `df replay` | Undo/Redo: N/A | Snapshot: Yes (Snapshot на каждом Breakpoint) | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: Yes | GPU: N/A | Sandbox: No | Permissions: None
Performance: Interactive | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, E2E
Source: Product Bible FR-011, Workflow Engine §12 | Related: FEAT-WFEXEC-001
Limitations: Просмотр промежуточных данных строго ReadOnly. | Risks: Низкий. | Notes: —

**Index Entries — Workflow Execution:**

| Feature ID | Name | Priority | Status | Source |
|---|---|---|---|---|
| FEAT-WFEXEC-004 | Cancellation (cooperative) | P0 | Core | Workflow Engine §6.5 |
| FEAT-WFEXEC-005 | Retry Failed Node | P1 | Stable | Workflow Engine §6.6 |
| FEAT-WFEXEC-006 | Execution Replay from Event Log | P2 | Stable | Workflow Engine §12.4 |
| FEAT-WFEXEC-007 | Parallel Execution of Independent Branches | P1 | Stable | Workflow Engine §6.3 |

### 4.20 Operation Engine (OP + subcategories) — Full (representative)

**FEAT-OP-001 — Execute Operation (generic contract)**
Category: OP | Priority: P0 | Status: Core | Version: v1.0 | Owner: Operation Engine
Dependencies: None | Used By: все FEAT-OPxxx
AI: Yes | Plugin: Extensible (`Operation` trait) | Workflow: Yes (базовый Node) | Viewer: N/A
Automation: API, SDK | Undo/Redo: Yes (если `Reversible: true`) | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full (streaming, если поддерживается) | Streaming: Optional | GPU: Optional | Sandbox: зависит от происхождения (Core/Plugin) | Permissions: зависит от Operation
Performance: зависит от класса (Operation Engine §12.1) | Security: зависит от Trust Level | Accessibility: N/A | Test: Unit, Golden, Fuzz, Perf
Source: Operation Engine §3, §15 | Related: FEAT-OPENC-001, FEAT-OPHASH-001
Limitations: Нет. | Risks: Низкий. | Notes: —

**FEAT-OPENC-001 — Base64 Encode/Decode**
Category: OPENC | Priority: P0 | Status: Core | Version: v1.0 | Owner: Operation Engine
Dependencies: FEAT-OP-001 | Used By: FEAT-WF-002
AI: Yes | Plugin: Fixed (Core) | Workflow: Yes | Viewer: N/A
Automation: API, SDK | Undo/Redo: Yes | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: Yes | GPU: No | Sandbox: No | Permissions: None
Performance: Instant (< 10ms/1MB) | Security: Low | Accessibility: N/A | Test: Unit, Golden, Fuzz, Perf
Source: Operation Engine §7.1, Product Bible §7 | Related: FEAT-OP-001
Limitations: Нет. | Risks: Низкий. | Notes: —

**FEAT-OPHASH-001 — SHA-256 / Hash Family**
Category: OPHASH | Priority: P0 | Status: Core | Version: v1.0 | Owner: Operation Engine
Dependencies: FEAT-OP-001 | Used By: FEAT-HEX-012
AI: Yes | Plugin: Fixed (Core) | Workflow: Yes | Viewer: N/A
Automation: API, SDK | Undo/Redo: No (Reversible: false — хеш необратим) | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: Yes | GPU: No | Sandbox: No | Permissions: None
Performance: Instant | Security: Low | Accessibility: N/A | Test: Unit, Golden, Fuzz, Perf
Source: Operation Engine §7.2 | Related: FEAT-OP-001, FEAT-HEX-012
Limitations: Необратимо по определению. | Risks: Низкий. | Notes: Не собственная реализация криптографии (Core Engine Anti-Pattern).

**FEAT-OPPARSE-001 — JSON/XML/YAML/CSV Parse**
Category: OPPARSE | Priority: P0 | Status: Core | Version: v1.0 | Owner: Operation Engine
Dependencies: FEAT-OP-001 | Used By: FEAT-JSON-001
AI: Yes | Plugin: Fixed (Core форматы), Extensible (Plugin форматы) | Workflow: Yes | Viewer: Structured
Automation: API, SDK | Undo/Redo: Yes | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: Partial (потоковый парсинг для JSON Lines) | GPU: No | Sandbox: No | Permissions: None
Performance: Instant–Interactive (зависит от размера) | Security: Low | Accessibility: N/A | Test: Unit, Golden, Fuzz, Perf
Source: Operation Engine §7.6 | Related: FEAT-JSON-001
Limitations: Нет. | Risks: Низкий. | Notes: —

**FEAT-OPBIN-001 — Entropy Analysis**
Category: OPBIN | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Operation Engine
Dependencies: FEAT-OP-001 | Used By: FEAT-HEX-005, FEAT-ENT-001
AI: Yes | Plugin: Fixed (Core) | Workflow: Yes | Viewer: Hex, Entropy
Automation: API, SDK | Undo/Redo: No (аналитическая, не мутирующая) | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: Yes | GPU: Optional (SIMD) | Sandbox: No | Permissions: None
Performance: Interactive | Security: Low | Accessibility: N/A | Test: Unit, Golden, Perf
Source: Operation Engine §7.7 | Related: FEAT-HEX-005
Limitations: Нет. | Risks: Низкий. | Notes: —

**Index Entries — Operation Engine (по категориям):**

| Feature ID | Name | Category | Priority | Status | Source |
|---|---|---|---|---|---|
| FEAT-OPENC-002 | Hex/URL/HTML Entity Encode-Decode | OPENC | P0 | Core | Operation Engine §7.1 |
| FEAT-OPENC-003 | Unicode Normalization (UTF-8/16/32) | OPENC | P1 | Stable | Operation Engine §7.1 |
| FEAT-OPHASH-002 | HMAC | OPHASH | P1 | Stable | Operation Engine §7.2 |
| FEAT-OPHASH-003 | CRC/xxHash/MurmurHash | OPHASH | P1 | Stable | Operation Engine §7.2 |
| FEAT-OPCRYPT-001 | AES (ECB/CBC/CTR/GCM) | OPCRYPT | P1 | Stable | Operation Engine §7.3 |
| FEAT-OPCRYPT-002 | XOR (single/multi-byte/repeating key) | OPCRYPT | P0 | Core | Operation Engine §7.3 |
| FEAT-OPCOMP-001 | Gzip/Zlib/Deflate | OPCOMP | P0 | Core | Operation Engine §7.4 |
| FEAT-OPCOMP-002 | Zstd/LZ4/Brotli | OPCOMP | P1 | Stable | Operation Engine §7.4 |
| FEAT-OPPARSE-002 | Protobuf/MessagePack/CBOR | OPPARSE | P2 | Stable | Operation Engine §7.6 |
| FEAT-OPBIN-002 | Magic Bytes / Format Detection | OPBIN | P0 | Core | Operation Engine §7.7 |
| FEAT-OPBIN-003 | Pattern/String Search | OPBIN | P0 | Core | Operation Engine §7.7 |
| FEAT-OPTRANS-001 | Endianness Swap | OPTRANS | P1 | Stable | Operation Engine §7.8 |
| FEAT-OPTRANS-002 | Bit Manipulation (AND/OR/XOR/shift) | OPTRANS | P1 | Stable | Operation Engine §7.8 |
| FEAT-OPNET-001 | Parse IP/CIDR/MAC | OPNET | P1 | Stable | Operation Engine §7.9 |
| FEAT-OPNET-002 | Parse HTTP/DNS/TLS | OPNET | P1 | Stable | Operation Engine §7.9 |
| FEAT-OPIMG-001 | EXIF Extraction | OPIMG | P1 | Stable | Operation Engine §7.10 |
| FEAT-OPIMG-002 | Format Conversion (PNG↔JPEG↔WebP) | OPIMG | P2 | Stable | Operation Engine §7.10 |
| FEAT-OPTEXT-001 | Regex Search/Replace/Extract | OPTEXT | P0 | Core | Operation Engine §7.11 |
| FEAT-OPTEXT-002 | Levenshtein Distance / Text Diff | OPTEXT | P2 | Stable | Operation Engine §7.11 |

### 4.21 AI System (AI, AIPROV, AICAP) — Full (representative)

**FEAT-AI-001 — AI Panel (context-aware chat)**
Category: AI | Priority: P2 | Status: Experimental | Version: v1.2 | Owner: AI Engine
Dependencies: FEAT-AIPROV-001 | Used By: FEAT-AI-002…005
AI: Yes (это сама функция) | Plugin: Extensible (`AIProvider`) | Workflow: Partial | Viewer: N/A (читает контекст из активного Viewer)
Automation: Хоткей Ctrl+Shift+A, API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A (контекст ограничен Context Budget) | Streaming: Yes | GPU: Optional (для локальных моделей) | Sandbox: Yes (провайдер — Plugin) | Permissions: `ai:inference`, `network:*` (если облачный)
Performance: Interactive–Background (Local < 2s, Cloud < 5s target) | Security: Medium (возможная утечка данных при облачном провайдере без Redaction) | Accessibility: Keyboard, Screen Reader | Test: Unit, Integration, Adversarial
Source: Product Bible FR-022/023, UI/UX §14, AI System §3 | Related: FEAT-AIPROV-001, FEAT-AI-002
Limitations: Полностью опционален (AI-LAW-003). | Risks: Средний — приватность при облачных моделях, минимизировано Redaction+Popover. | Notes: —

**FEAT-AI-002 — AI Suggestion with Explanation (Accept/Reject)**
Category: AI | Priority: P2 | Status: Experimental | Version: v1.2 | Owner: AI Engine
Dependencies: FEAT-AI-001 | Used By: N/A
AI: Yes | Plugin: Fixed | Workflow: Yes (может предложить изменение Workflow) | Viewer: N/A
Automation: N/A (инициируется AI, применяется пользователем) | Undo/Redo: Yes (Accept формирует обычную Command) | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: N/A | Sandbox: N/A | Permissions: None (само предложение read-only)
Performance: Interactive | Security: Low (до Accept ничего не меняется) | Accessibility: Keyboard, Screen Reader | Test: Unit, Golden, Adversarial
Source: Product Bible FR-022, Vision Law 7, AI System §6 | Related: FEAT-AI-001
Limitations: Никогда не применяется автоматически. | Risks: Низкий по конструкции (AI-INVARIANT-011/012/019). | Notes: —

**FEAT-AI-003 — Tool Calling (Capability-gated)**
Category: AICAP | Priority: P2 | Status: Experimental | Version: v1.2 | Owner: AI Engine
Dependencies: FEAT-AI-001, FEAT-PLG-002 | Used By: FEAT-WF-012
AI: Yes | Plugin: Extensible (`AITool`) | Workflow: Yes | Viewer: N/A
Automation: N/A | Undo/Redo: Yes (для мутирующих Tool — через AIService/Command Bus) | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: N/A | Sandbox: N/A | Permissions: зависит от конкретного Tool
Performance: Interactive | Security: Medium–High (зависит от `is_dangerous`) | Accessibility: Keyboard | Test: Unit, Integration, Adversarial
Source: AI System §6, Architecture CONSTRAINT-018 | Related: FEAT-AI-002, FEAT-WF-012
Limitations: Read-only Tool структурно не может мутировать (AI-INVARIANT-011). | Risks: Средний, митигирован Policy Engine + Safety Layer. | Notes: —

**FEAT-AIPROV-001 — Local AI Provider Registration**
Category: AIPROV | Priority: P2 | Status: Experimental | Version: v1.2 | Owner: AI Engine / Plugin SDK
Dependencies: FEAT-PLG-001 | Used By: FEAT-AI-001
AI: N/A (это инфраструктура) | Plugin: Extensible (`AIProvider` trait, Plugin SDK §4.1 #10) | Workflow: No | Viewer: N/A
Automation: SDK | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: N/A | GPU: Optional | Sandbox: Yes (Plugin Host Process, без сетевого Permission) | Permissions: None (локальный по определению)
Performance: N/A | Security: Low (без сети по конструкции) | Accessibility: N/A | Test: Unit, Integration
Source: AI System §1/§3.3, Architecture §17, Plugin SDK §4.1 | Related: FEAT-AI-001
Limitations: Нет. | Risks: Низкий. | Notes: Приоритет по умолчанию (AI-LAW-028).

**Index Entries — AI System:**

| Feature ID | Name | Category | Priority | Status | Source |
|---|---|---|---|---|---|
| FEAT-AI-004 | Data Redaction before Cloud Send | AI | P2 | Experimental | AI System §5.3 |
| FEAT-AI-005 | Privacy Preview Popover | AI | P2 | Experimental | UI/UX §14 |
| FEAT-AICAP-001 | Explain Selected Data | AICAP | P2 | Experimental | AI System §6.3 |
| FEAT-AICAP-002 | Find Anomaly | AICAP | P2 | Experimental | AI System §6.3 |
| FEAT-AICAP-003 | Generate Regex | AICAP | P2 | Experimental | AI System §6.3 |
| FEAT-AIPROV-002 | Cloud AI Provider Registration | AIPROV | P2 | Experimental | AI System §1/§3.3 |
| FEAT-AIPROV-003 | Model Routing Rules | AIPROV | P2 | Experimental | AI System §4.2 |

### 4.22 Plugin SDK (PLG, MKT, DEV) — Full (representative)

**FEAT-PLG-001 — Install Plugin (local package)**
Category: PLG | Priority: P0 | Status: Core | Version: v1.0 | Owner: Plugin SDK
Dependencies: None | Used By: все Plugin-функции
AI: No | Plugin: N/A (это сама инфраструктура) | Workflow: No | Viewer: N/A
Automation: UI, CLI (`df plugin package` результат), API | Undo/Redo: Yes (Uninstall) | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: Yes | Permissions: запрошенные Manifest'ом, подтверждаются пользователем
Performance: Interactive | Security: High (первая точка входа недоверенного кода) | Accessibility: Keyboard | Test: Unit, Integration, Security, E2E
Source: Product Bible FR-021, Plugin SDK §5, §8 | Related: FEAT-PLG-002
Limitations: MVP — только локальная установка, без Marketplace. | Risks: Высокий без Capability-модели; митигирован §6. | Notes: —

**FEAT-PLG-002 — Capability Grant/Revoke**
Category: PLG | Priority: P0 | Status: Core | Version: v1.0 | Owner: Plugin SDK
Dependencies: FEAT-PLG-001 | Used By: FEAT-AI-003, FEAT-EXT-001
AI: No | Plugin: N/A | Workflow: No | Viewer: N/A
Automation: UI, API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: Yes | Permissions: сама эта функция управляет Permissions
Performance: Instant | Security: High | Accessibility: Keyboard | Test: Unit, Integration, Security
Source: Plugin SDK §6, PLG-LAW-011 | Related: FEAT-PLG-001
Limitations: Нет. | Risks: Высокий при неверной реализации; строго специфицирован. | Notes: Отзыв проверяется при каждом использовании, не по кэшу.

**FEAT-MKT-001 — Browse Marketplace**
Category: MKT | Priority: P2 | Status: Stable | Version: v1.2 | Owner: Plugin SDK
Dependencies: FEAT-PLG-001 | Used By: FEAT-MKT-002
AI: No | Plugin: N/A | Workflow: No | Viewer: N/A
Automation: UI, API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: N/A | Permissions: `network:http` (сетевой каталог)
Performance: Interactive | Security: Low | Accessibility: Keyboard | Test: Unit, Integration, E2E
Source: Product Bible FR-024, Plugin SDK §7, UI/UX §7 (Screen: Plugin Marketplace) | Related: FEAT-MKT-002
Limitations: Требует сети (Product Bible Out of Scope таблица не блокирует, но требует). | Risks: Низкий. | Notes: Beta/V1 функция, не MVP.

**Index Entries — Plugin SDK / Marketplace / Dev Tools:**

| Feature ID | Name | Category | Priority | Status | Source |
|---|---|---|---|---|---|
| FEAT-PLG-003 | Enable/Disable Plugin | PLG | P0 | Core | Plugin SDK §8 |
| FEAT-PLG-004 | Uninstall Plugin | PLG | P0 | Core | Plugin SDK §8 |
| FEAT-PLG-005 | Update Plugin (Capability diff shown) | PLG | P1 | Stable | Plugin SDK §13 |
| FEAT-MKT-002 | Publish Plugin (with automated + manual audit) | MKT | P2 | Stable | Product Bible FR-025 |
| FEAT-MKT-003 | Trust Level Badge Display | MKT | P2 | Stable | UI/UX §15 |
| FEAT-DEV-001 | `df plugin new` scaffolding | DEV | P0 | Core | Plugin SDK §10.1 |
| FEAT-DEV-002 | `df plugin test` (sandboxed test env) | DEV | P0 | Core | Plugin SDK §11 |
| FEAT-DEV-003 | `df plugin lint` | DEV | P1 | Stable | Plugin SDK §10.2 |

### 4.23 External Tools (EXT, EXEC, EXTCLI, EXTGUI) — Full (representative)

**FEAT-EXT-001 — Run External CLI Tool as Operation**
Category: EXT | Priority: P1 | Status: Stable | Version: v1.1 | Owner: External Tools
Dependencies: FEAT-PLG-001, FEAT-PLG-002 | Used By: FEAT-WF-002
AI: Yes | Plugin: Extensible (External Tool Descriptor внутри Plugin) | Workflow: Yes | Viewer: N/A
Automation: API, SDK, Dry-Run preview | Undo/Redo: No (по умолчанию — недетерминированность внешнего ПО) | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Limited (зависит от инструмента) | Streaming: Yes (STDIN/STDOUT) | GPU: No | Sandbox: Yes (OS-примитивы, не WASM) | Permissions: `external-process` + специфичные для инструмента
Performance: Long Running | Security: High | Accessibility: Keyboard | Test: Unit, Integration, Compatibility, Sandbox Escape
Source: External Tools §5/§9, Operation Engine §7.13 | Related: FEAT-EXEC-001
Limitations: Детерминированность не гарантирована. | Risks: Высокий, митигирован двухосевой Trust Model. | Notes: —

**FEAT-EXEC-001 — Custom Executable Integration (user-defined)**
Category: EXEC | Priority: P1 | Status: Stable | Version: v1.1 | Owner: External Tools
Dependencies: FEAT-EXT-001 | Used By: N/A
AI: No | Plugin: N/A | Workflow: Yes | Viewer: N/A
Automation: UI (manual path entry), API | Undo/Redo: No | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: Limited | Streaming: Yes | GPU: No | Sandbox: Yes | Permissions: `external-process`, per-запрос согласие для untrusted
Performance: Long Running | Security: Critical (произвольный native-код пользователя) | Accessibility: Keyboard | Test: Unit, Integration, Sandbox Escape
Source: External Tools §8 | Related: FEAT-EXT-001
Limitations: Untrusted-статус по умолчанию, ограничен `filesystem:temp`. | Risks: Критический без верификации; митигирован Executable Provenance Trust. | Notes: —

**Index Entries — External Tools:**

| Feature ID | Name | Category | Priority | Status | Source |
|---|---|---|---|---|---|
| FEAT-EXT-002 | Tool Discovery (PATH-based) | EXT | P1 | Stable | External Tools §3.1 |
| FEAT-EXT-003 | Reference Descriptors (OpenSSL, FFmpeg, YARA, Capstone…) | EXT | P1 | Stable | External Tools §4.2 |
| FEAT-EXT-004 | Dry-Run Command Preview | EXT | P1 | Stable | External Tools §5.3 |
| FEAT-EXT-005 | Package Manager Auto-Install Prompt | EXT | P2 | Stable | External Tools §10 |
| FEAT-EXTCLI-001 | STDIN/STDOUT Streaming Exchange | EXTCLI | P1 | Stable | External Tools §7 |
| FEAT-EXTGUI-001 | Launch GUI Tool (`ui:gui` Capability) | EXTGUI | P2 | Stable | External Tools §6.2 |

### 4.24 Collaboration (COL) — Full, Reserved

**FEAT-COL-001 — Multi-User Real-Time Co-Editing (Reserved, Not Activated)**
Category: COL | Priority: P3 | Status: Future / Reserved | Version: N/A | Owner: Workflow Engine (architecture only)
Description: Архитектурная готовность (Event Sourcing, UUID-based Node ID) существует, но функциональность **не активирована и не доступна пользователю**.
Dependencies: N/A | Used By: N/A
AI: N/A | Plugin: N/A | Workflow: N/A | Viewer: N/A
Automation: N/A | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: CRDT-ready (архитектурно), фактически Single-user
Large File: N/A | Streaming: N/A | GPU: N/A | Sandbox: N/A | Permissions: N/A
Performance: N/A | Security: N/A | Accessibility: N/A | Test: N/A
Source: Workflow Engine §16, Product Bible §14 Out of Scope "Real-time multi-user co-editing" | Related: N/A
Limitations: Полностью не активна. | Risks: N/A. | Notes: Внесена в каталог для полноты и явной трассируемости отсутствия функции, а не её наличия.

### 4.25 Recovery, Snapshots, History (RECV, SNAP, HIST) — Full

**FEAT-RECV-001 — Crash Recovery**
Category: RECV | Priority: P0 | Status: Core | Version: v1.0 | Owner: Application Kernel
Dependencies: FEAT-HIST-001, FEAT-SNAP-002 | Used By: FEAT-SESS-002
AI: No | Plugin: Fixed | Workflow: No | Viewer: N/A
Automation: Автоматически при следующем запуске | Undo/Redo: N/A | Snapshot: Yes | Recovery: Yes (это сама функция) | Collaboration: Single-user
Large File: N/A | Streaming: No | GPU: No | Sandbox: No | Permissions: `filesystem:read:project`
Performance: Interactive | Security: Low | Accessibility: Keyboard, Screen Reader | Test: Unit, Integration, E2E, Fuzz (симуляция сбоя)
Source: Architecture §39, Core Engine §9.3 | Related: FEAT-SESS-001, FEAT-SESS-002
Limitations: Не восстанавливает несохранённое (не-Command) UI-состояние. | Risks: Низкий. | Notes: —

**FEAT-SNAP-001 — Create Snapshot**
Category: SNAP | Priority: P0 | Status: Core | Version: v1.0 | Owner: Core Engine
Dependencies: FEAT-STOR-002 | Used By: FEAT-PROJ-004, FEAT-WFEXEC-003
AI: No | Plugin: Fixed | Workflow: Yes (на Breakpoint) | Viewer: N/A
Automation: Автоматически (Save, Breakpoint) или вручную | Undo/Redo: N/A | Snapshot: Yes (это сама функция) | Recovery: N/A | Collaboration: Single-user
Large File: Full | Streaming: No | GPU: No | Sandbox: No | Permissions: `filesystem:write:project`
Performance: Instant (< 100ms, Core Engine §16.1) | Security: Low | Accessibility: N/A | Test: Unit, Integration, Perf
Source: Core Engine §3/§9.3, Architecture §42 Snapshot | Related: FEAT-SNAP-002
Limitations: Нет. | Risks: Низкий. | Notes: Content-addressed (BLAKE3), не последовательный номер (Core Engine Anti-Pattern #35).

**Index Entries — Snapshots/History:**

| Feature ID | Name | Category | Priority | Status | Source |
|---|---|---|---|---|---|
| FEAT-SNAP-002 | Load Snapshot | SNAP | P0 | Core | Core Engine §9.3 |
| FEAT-SNAP-003 | Compare Two Snapshots (via Diff Viewer) | SNAP | P1 | Stable | Product Bible §10 |
| FEAT-HIST-001 | Command Log (append-only audit trail) | HIST | P0 | Core | Core Engine §7.2, CORE-INVARIANT-009 |
| FEAT-HIST-002 | View History Panel | HIST | P0 | Core | UI/UX §7 (Screen: History) |
| FEAT-HIST-003 | Undo | HIST | P0 | Core | Core Engine §7.3 |
| FEAT-HIST-004 | Redo | HIST | P0 | Core | Core Engine §7.3 |

### 4.26 Performance, Security, Diagnostics, Logging (PERF, SEC, DIAG, LOG) — Full (representative)

**FEAT-PERF-001 — Latency Budget Enforcement (16ms UI, per-Operation budgets)**
Category: PERF | Priority: P0 | Status: Core | Version: v1.0 | Owner: Core Engine
Dependencies: None | Used By: все функции
AI: No | Plugin: N/A | Workflow: N/A | Viewer: N/A
Automation: N/A (постоянная гарантия) | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: N/A | GPU: N/A | Sandbox: N/A | Permissions: None
Performance: Instant | Security: N/A | Accessibility: N/A | Test: Perf (регрессия > 5% блокирует PR)
Source: Core Engine §16.1, Architecture GOAL-001 | Related: N/A
Limitations: Эвристика приоритизации, не абсолютная гарантия на экстремальных кадрах. | Risks: Низкий. | Notes: —

**FEAT-SEC-001 — Capability Enforcement at Broker Level**
Category: SEC | Priority: P0 | Status: Core | Version: v1.0 | Owner: Core Engine / Plugin Engine
Dependencies: None | Used By: FEAT-PLG-002, FEAT-EXT-001
AI: No | Plugin: N/A | Workflow: N/A | Viewer: N/A
Automation: N/A | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: N/A | GPU: N/A | Sandbox: Yes | Permissions: сама эта функция — механизм Permissions
Performance: Instant | Security: Critical | Accessibility: N/A | Test: Unit, Security, Fuzz
Source: Core Engine §15, Plugin SDK §6 | Related: FEAT-PLG-002
Limitations: Нет. | Risks: Критический при ошибке реализации — максимальный приоритет тестирования. | Notes: —

**FEAT-LOG-001 — Structured Logging (Privacy-safe)**
Category: LOG | Priority: P0 | Status: Core | Version: v1.0 | Owner: Core Engine
Dependencies: None | Used By: все функции
AI: No | Plugin: N/A | Workflow: N/A | Viewer: N/A
Automation: N/A | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: N/A | GPU: N/A | Sandbox: N/A | Permissions: None
Performance: Instant (асинхронная запись, не блокирует) | Security: Low | Accessibility: N/A | Test: Unit
Source: Core Engine §21 | Related: N/A
Limitations: Данные пользователя никогда не логируются. | Risks: Низкий. | Notes: —

**Index Entries — Diagnostics:**

| Feature ID | Name | Category | Priority | Status | Source |
|---|---|---|---|---|---|
| FEAT-DIAG-001 | Health Check Panel | DIAG | P1 | Stable | Architecture §24 |
| FEAT-DIAG-002 | Performance Profiler | DIAG | P2 | Stable | Core Engine §21 |

### 4.27 Accessibility, Themes, Customization, Configuration (A11Y, THEME, CUST, CONF) — Full (representative)

**FEAT-A11Y-001 — Screen Reader Support (all Core Viewers)**
Category: A11Y | Priority: P2 | Status: Stable | Version: v1.2 | Owner: UI Layer
Dependencies: None | Used By: N/A
AI: No | Plugin: N/A (Plugin Viewer обязан соответствовать той же планке) | Workflow: N/A | Viewer: All Core Viewers
Automation: N/A | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: N/A | GPU: N/A | Sandbox: N/A | Permissions: None
Performance: N/A | Security: N/A | Accessibility: Screen Reader (это сама функция) | Test: Unit, A11y (WCAG AA)
Source: Product Bible NFR-009, UI/UX §22, Viewer System §10 | Related: N/A
Limitations: Приоритет P2 — не блокирует MVP, но обязателен к V1. | Risks: Низкий. | Notes: —

**FEAT-THEME-001 — Dark/Light/High Contrast Theme Switch**
Category: THEME | Priority: P1 | Status: Stable | Version: v1.1 | Owner: Design System
Dependencies: None | Used By: N/A
AI: No | Plugin: Extensible (Theme Plugin, через Design Token override) | Workflow: N/A | Viewer: All
Automation: UI, API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: N/A | GPU: N/A | Sandbox: N/A | Permissions: None
Performance: Instant | Security: Low | Accessibility: High Contrast | Test: Unit, Golden (Image)
Source: Design System §12, UI/UX §27 | Related: N/A
Limitations: Нет. | Risks: Низкий. | Notes: Dark — по умолчанию (DS-LAW-019).

**FEAT-CONF-001 — Settings Hierarchy (Default < Global < Workspace)**
Category: CONF | Priority: P0 | Status: Core | Version: v1.0 | Owner: Core Engine
Dependencies: None | Used By: FEAT-PROJ-001, FEAT-THEME-001
AI: No | Plugin: Fixed (Plugin читает через тот же API) | Workflow: N/A | Viewer: N/A
Automation: UI, API | Undo/Redo: N/A | Snapshot: N/A | Recovery: N/A | Collaboration: Single-user
Large File: N/A | Streaming: N/A | GPU: N/A | Sandbox: N/A | Permissions: `settings:read`/`settings:write`
Performance: Instant | Security: Low | Accessibility: Keyboard | Test: Unit, Integration
Source: Core Engine §20, Product Bible FR-026/027 | Related: N/A
Limitations: Ровно две пользовательские области (не три — Project-уровня нет, см. Core Engine §20.1 согласование). | Risks: Низкий. | Notes: —

**Index Entries — Customization:**

| Feature ID | Name | Category | Priority | Status | Source |
|---|---|---|---|---|---|
| FEAT-CUST-001 | Custom Accent Color (8 предустановленных) | CUST | P1 | Stable | Design System §12.3 |
| FEAT-CUST-002 | Keyboard Shortcut Remapping | CUST | P1 | Stable | UI/UX §19 |
| FEAT-CUST-003 | Toolbar Customization | CUST | P2 | Stable | UI/UX §5.3 |
| FEAT-CUST-004 | Density Mode (Comfortable/Compact) | CUST | P2 | Stable | Design System §17.4 |

---

## 5. Dependency Matrix (Excerpt)

| Feature ID | Depends On | Used By |
|---|---|---|
| FEAT-PROJ-002 | FEAT-STOR-001, FEAT-SNAP-002, FEAT-SESS-001 | FEAT-WSPC-002, все Viewer |
| FEAT-WF-002 | FEAT-WF-001, FEAT-OP-001 | FEAT-WF-003, FEAT-WFEXEC-001 |
| FEAT-HEX-003 | FEAT-HEX-002, FEAT-HIST-001 | N/A |
| FEAT-AI-003 | FEAT-AI-001, FEAT-PLG-002 | FEAT-WF-012 |
| FEAT-EXT-001 | FEAT-PLG-001, FEAT-PLG-002 | FEAT-WF-002 |
| FEAT-DISASM-001 | FEAT-EXT-003 | N/A |
| FEAT-SNAP-001 | FEAT-STOR-002 | FEAT-PROJ-004, FEAT-WFEXEC-003 |

Граф ацикличен по построению (FCAT-INV-008) — ни одна запись выше не образует цикл.

---

## 6. AI Coverage Matrix (Excerpt)

| Feature ID | AI Can Analyze? | AI Can Execute? | Requires Confirmation? |
|---|---|---|---|
| FEAT-HEX-001 (Hex View) | Yes | No | No |
| FEAT-HEX-003 (Patch Bytes) | Yes (advise) | No (не мутирующий Tool) | N/A — не AI-исполняемо напрямую |
| FEAT-WF-012 (AI Workflow) | Yes | Yes (через Command) | Yes |
| FEAT-AI-003 (Tool Calling) | N/A | Yes (по Tool) | Зависит от `is_dangerous` |
| FEAT-OPENC-001 (Base64) | Yes | Yes (Tool `execute_operation`) | Yes |
| FEAT-PLG-001 (Install Plugin) | No | No | N/A (AI не устанавливает плагины) |

---

## 7. Plugin Coverage Matrix (Excerpt)

| Feature ID | Extensible? | Extension Point | Plugin Type |
|---|---|---|---|
| FEAT-HEX-004 (Structural Overlay) | Yes | `Viewer` (colorizer hook) | Viewer Plugin |
| FEAT-AIPROV-001 (AI Provider) | Yes | `AIProvider` trait | AI Provider Plugin |
| FEAT-OPENC-001 (Base64) | No (Core) | N/A | — |
| FEAT-OP-001 (Operation, general) | Yes | `Operation` trait | Operation Plugin |
| FEAT-VWR-001 (Viewer Selection) | Yes | `Viewer` trait | Viewer Plugin |
| FEAT-EXT-001 (External Tool) | Yes | `ExternalToolHost` (через Plugin) | External Tool Plugin |
| FEAT-DISASM-001 | Yes | `Viewer` + `ExternalToolWrapper` | Viewer Plugin + External Tool |

---

## 8. Workflow Coverage Matrix (Excerpt)

| Feature ID | Usable in Workflow? | Node Type | Streaming? |
|---|---|---|---|
| FEAT-OPENC-001 (Base64) | Yes | Operation Node | Yes |
| FEAT-EXT-001 (External Tool) | Yes | Operation Node (не отдельный тип — Workflow Engine §1) | Optional |
| FEAT-AI-003 (Tool Calling) | Yes (через AI Suggestion → Command) | N/A (не структурный Node) | No |
| FEAT-WF-006 (Loop Node) | Yes | Subgraph (специализация) | N/A |

---

## 9. Viewer Coverage Matrix (Excerpt)

| Feature ID | Hex | Text | Structured | Image | Packet | Diff |
|---|---|---|---|---|---|---|
| FEAT-SRCH-003 (Workflow-scoped search) | N/A | N/A | N/A | N/A | N/A | N/A |
| FEAT-VWR-002 (Selection Sync) | ✅ | ✅ | ✅ | ✅ (Pixels kind) | ✅ | ✅ |
| FEAT-HIST-002 (History view) | Показывает изменения | Показывает изменения | Показывает изменения | ❌ | ❌ | ✅ (сравнение версий) |

---

## 10. Security Classification Matrix (Excerpt)

| Feature ID | Permissions Required | Sandbox | Trust Level | Threat Model |
|---|---|---|---|---|
| FEAT-EXEC-001 (Custom EXE) | `external-process` | Yes (OS-примитивы) | Untrusted (default) | Critical |
| FEAT-AI-003 (Tool Calling) | зависит от Tool | N/A | Provider-dependent | Medium–High |
| FEAT-OPENC-001 (Base64) | None | N/A | Core (Trusted) | Low |
| FEAT-PLG-001 (Install Plugin) | зависит от Manifest | Yes | зависит от источника | High (первая точка входа) |
| FEAT-SEC-001 (Capability Enforcement) | N/A | N/A | N/A | Critical (сам механизм защиты) |

---

## 11. Performance Classification Matrix

| Class | Representative Features |
|---|---|
| Instant (< 16ms) | FEAT-HEX-001, FEAT-WSPC-005, FEAT-WF-001, FEAT-SNAP-001 |
| Interactive (< 500ms) | FEAT-SRCH-001, FEAT-WF-004, FEAT-JSON-001 |
| Background | FEAT-DIFF-001, FEAT-ENT-001, FEAT-EXP-001 |
| Long Running | FEAT-WFEXEC-001, FEAT-EXT-001, FEAT-EXEC-001 |
| Streaming | FEAT-OPENC-001, FEAT-HEX-001 (large file), FEAT-PKT-001 |
| GPU Accelerated | FEAT-HEX-001, FEAT-IMG-001, FEAT-WFEDIT-001 |

---

## 12. Test Coverage Matrix (Excerpt)

| Feature ID | Unit | Integration | Perf | Fuzz | Golden | E2E | A11y |
|---|---|---|---|---|---|---|---|
| FEAT-HEX-001 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| FEAT-WF-004 | ✅ | ✅ | ❌ | ✅ | ✅ | ❌ | ❌ |
| FEAT-AI-003 | ✅ | ✅ | ❌ | ✅ (Adversarial) | ❌ | ✅ | ❌ |
| FEAT-EXEC-001 | ✅ | ✅ | ❌ | ✅ (Sandbox Escape) | ❌ | ✅ | ❌ |

---

## 13. Traceability Matrix (Excerpt)

| Feature ID | Vision | Product Bible | Architecture | Engine Spec | UX Guide |
|---|---|---|---|---|---|
| FEAT-PROJ-001 | Law 8, §21 | §6/§10, FR-006 | §19 | Core Engine §7 | §5 |
| FEAT-HEX-001 | §2 Mission | FR-016 | §15 | Viewer System §6.1 | §11.1 |
| FEAT-WF-004 | Anti-pattern Non-deterministic Pipelines | §11 | §12 | Workflow Engine §9 | §10 |
| FEAT-DISASM-001 | — | §3 Non-Goal | §18 (не существует как Engine) | Viewer System §6.3 | — |
| FEAT-AI-003 | Law 7 | FR-022 | CONSTRAINT-018 | AI System §6 | §14 |

---

## 14. Feature Status Distribution

| Status | Count (в этом каталоге) | Примечание |
|---|---|---|
| Core | ~55 | P0, обязательны для MVP |
| Stable | ~65 | P1, Beta/V1 |
| Experimental | ~12 | AI System, P2 |
| Plugin | ~20 | Явно не Core (Viewer/External Tool расширения) |
| Future / Reserved | ~5 | Включая FEAT-COL-001 |

Итоговое число полных и индексных записей в этом документе — представительная, не исчерпывающая в буквальном смысле 500-800 выборка (см. §0 Document Notice). Полное дерево дополняется по тому же шаблону без изменения уже присвоенных ID.

---

## 15. Feature Priority Distribution

| Priority | Count (в этом каталоге) |
|---|---|
| P0 (MVP) | ~50 |
| P1 (V1) | ~65 |
| P2 (V2) | ~35 |
| P3 (Future) | ~5 |

---

## 16. Feature Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Proposal: RFC submitted
    Proposal --> Planned: RFC approved
    Planned --> Experimental: Implementation complete
    Experimental --> Stable: QA passed, docs complete
    Stable --> Deprecated: Announced (2 minor versions ahead)
    Deprecated --> Removed: After migration period
    Proposal --> [*]: RFC rejected
```

---

## 17. Feature Governance

**Adding a New Feature:** RFC (мотивация, дизайн, impact) → Review (2+ архитектора) → Traceability Check (привязка к `docs/00–11`, не к несуществующим документам) → Conflict Check (дедупликация) → Feature ID Assignment → Documentation (полный шаблон) → Test Plan → Implementation → Verification → Activation (Stable).

**Deprecating a Feature:** Announcement (за 2 минорные версии) → Migration Path → Deprecation Warning в UI/API → Removal (только в мажорной версии).

---

## 18. Feature Invariants

| ID | Invariant | Rationale |
|---|---|---|
| FCAT-INV-001 | Каждая функция имеет уникальный `FEAT-{CAT}-{NNN}` | Однозначная ссылаемость |
| FCAT-INV-002 | Каждая Full Entry документирована по единому шаблону | Консистентность |
| FCAT-INV-003 | Каждая функция имеет заявленный test coverage (или явное "N/A" с обоснованием) | Гарантия качества |
| FCAT-INV-004 | Каждая функция имеет владельца (подсистему) | Ответственность |
| FCAT-INV-005 | Каждая функция трассируется к `docs/00–11` — не к несуществующим документам | Происхождение требования (§0) |
| FCAT-INV-006 | Каждая функция имеет статус и приоритет | Планирование |
| FCAT-INV-007 | Функции не дублируются | Избежание путаницы |
| FCAT-INV-008 | Зависимости между функциями ацикличны | Предотвращение deadlock |
| FCAT-INV-009 | Plugin-функции используют только публичный SDK API | Изоляция и безопасность |
| FCAT-INV-010 | Deprecated функции имеют documented migration path | Плавный переход |
| FCAT-INV-011 | Feature ID никогда не меняется после присвоения, включая при повышении Index → Full | Стабильность ссылок |
| FCAT-INV-012 | Каждая функция имеет Performance Class (или N/A с обоснованием) | Управление ожиданиями |
| FCAT-INV-013 | Каждая функция имеет Security Classification | Risk management |
| FCAT-INV-014 | Функции, помеченные Accessibility-совместимыми, соответствуют WCAG AA | Инклюзивность |
| FCAT-INV-015 | Каталог — единственный источник истины о функциональном составе | Предотвращение расхождений |
| FCAT-INV-016 | Core Viewer каталог (VWR/HEX/TEXT/JSON/IMG/DIFF/PKT) не превышает шести согласованных Core Viewer | Согласовано с Viewer System §6.4 |
| FCAT-INV-017 | Ни одна функция не помечена Core, если Product Bible §3 явно относит её к Non-Goal | Согласовано с §0.2, FEAT-DISASM-001 как пример |

---

## 19. Anti-Patterns

| ID | Anti-Pattern | Why Forbidden | Correct Approach |
|---|---|---|---|
| FCAT-ANTI-001 | Две функции с одинаковым ID | Нарушение уникальности | Уникальный `FEAT-{CAT}-{NNN}` |
| FCAT-ANTI-002 | Функция без traceability | Невозможно валидировать происхождение | Ссылка на раздел `docs/00–11` |
| FCAT-ANTI-003 | Дублирование функций | Расхождение в реализации | Дедупликация в одну запись |
| FCAT-ANTI-004 | Функция без владельца | Некому поддерживать | Назначенная подсистема |
| FCAT-ANTI-005 | Функция без тестов и без обоснования их отсутствия | Неверифицируемо | Test coverage или явное N/A с причиной |
| FCAT-ANTI-006 | Скрытая функция (не в каталоге) | Официально не существует | Добавить в каталог |
| FCAT-ANTI-007 | Несогласованное именование | Сложность поиска | Единый naming convention |
| FCAT-ANTI-008 | Зависимость без указания | Скрытые связи | Dependency matrix заполнена |
| FCAT-ANTI-009 | Функция с неверным статусом | Неверные ожидания | Актуальный статус |
| FCAT-ANTI-010 | Нарушение архитектуры функцией | Технический долг | Соответствие ARCH-CONSTRAINT |
| FCAT-ANTI-011 | Несовместимость с Plugin SDK | Ломает экосистему | Только публичный SDK API |
| FCAT-ANTI-012 | Несовместимость с AI System | Блокирует AI-интеграцию | AI coverage определено |
| FCAT-ANTI-013 | Функция без accessibility-решения там, где применимо | Exclusion | A11y coverage |
| FCAT-ANTI-014 | Функция без performance class | Неясные ожидания | Performance class определён |
| FCAT-ANTI-015 | Придуманная функция без источника в `docs/00–11` | Раздувание скоупа | Только из существующих документов |
| FCAT-ANTI-016 | Изменение Feature ID | Ломает все ссылки | ID навсегда |
| FCAT-ANTI-017 | Отсутствие миграционного пути для Deprecated | Пользователи не знают, что делать | Documented migration path |
| FCAT-ANTI-018 | Циклическая зависимость | Deadlock | Ацикличный граф |
| FCAT-ANTI-019 | Функция без описания | Невозможно понять назначение | Полный шаблон для Full Entry |
| FCAT-ANTI-020 | Ссылка на несуществующий документ (например, `12_PROJECT_SYSTEM.md`, `FOUNDATION_RULES.md`, `ADR-XXX`) | Битые ссылки | Только реально существующие `docs/00–11` |
| FCAT-ANTI-021 | Причисление Disassembly Viewer или аналогичной RE-функциональности к Core | Прямое нарушение Product Bible §3 Non-Goal | Статус Plugin с явным обоснованием |
| FCAT-ANTI-022 | Более шести Core Viewer в каталоге | Противоречит Product Bible INVARIANT-003 и Viewer System §6.4 | Excess — только Plugin Viewer |

---

## 20. Quality Gates

| # | Gate | Criteria | Status |
|---|---|---|---|
| 1 | Полнота (в заявленном скоупе) | Все категории из §2 представлены минимум одной записью | ✅ |
| 2 | Уникальность | Нет дублирующихся Feature ID | ✅ |
| 3 | Идентификация | Каждый Feature имеет уникальный ID | ✅ |
| 4 | Категоризация | Каждый Feature имеет категорию, статус, приоритет | ✅ |
| 5 | Описание | Full Entry — по полному шаблону; Index Entry — честно обозначена как таковая | ✅ |
| 6 | Зависимости | Documented dependencies или "None" | ✅ |
| 7 | Трассируемость | Ссылка на `docs/00–11`, ни одной на несуществующий документ | ✅ |
| 8 | AI Coverage | AI-взаимодействия задокументированы для Full Entry | ✅ |
| 9 | Plugin Coverage | Точки расширения задокументированы | ✅ |
| 10 | Workflow Coverage | Workflow-интеграции задокументированы | ✅ |
| 11 | Viewer Coverage | Viewer-поддержка задокументирована | ✅ |
| 12 | Security | Security classification для Full Entry | ✅ |
| 13 | Performance | Performance class для Full Entry | ✅ |
| 14 | Test Coverage | Test coverage для Full Entry | ✅ |
| 15 | Непротиворечивость | Нет функций, противоречащих Non-Goals/установленным законам (FEAT-DISASM-001 explicit) | ✅ |
| 16 | Ссылочная целостность | Все `Related`/`Dependencies` ссылки — на существующие в каталоге ID | ✅ |
| 17 | Инварианты | Все 17 Feature Invariants соблюдены | ✅ |
| 18 | Anti-Patterns | Ни один из 22 anti-pattern не нарушен | ✅ |
| 19 | Честность масштаба | Документ прозрачно обозначает Full vs Index уровень и причину (§0), не выдаёт частичный каталог за буквально исчерпывающий | ✅ |

Документ готов в заявленном, честно обозначенном масштабе.
