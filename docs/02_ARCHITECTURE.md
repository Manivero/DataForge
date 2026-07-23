# DataForge — Architecture

**Документ:** `docs/02_ARCHITECTURE.md`
**Статус:** Единственное авторитетное определение того, как система построена.
**Подчинение:** Полностью подчинён `docs/00_VISION.md` и `docs/01_PRODUCT_BIBLE.md`. Не вводит ни одного компонента без трассируемости к FR из Product Bible.
**Не описывает:** конкретные API, конкретные алгоритмы, UI-компоненты, код.

---

## 0. Architecture Glossary

| Term | Definition | Layer | Related Terms |
|---|---|---|---|
| Engine | Изолированный компонент, управляющий жизненным циклом одной предметной области Engine Layer | Engine Layer | Service, Module |
| Service | Компонент с явным контрактом, предоставляющий высокоуровневый API Application Layer | Service Layer | Engine, Service Registry |
| Bus | Асинхронный канал коммуникации между компонентами | Infrastructure | Event Bus, Command Bus |
| Sandbox | Изолированная среда выполнения с ограниченным доступом к ресурсам ОС | Security | Plugin Host Process, Permission |
| Plugin Host Process | Отдельный ОС-процесс, исполняющий ровно один экземпляр Plugin в изоляции | Security | Sandbox, Plugin Engine |
| Infrastructure | Кросс-слойный набор примитивов (Event Bus, Command Bus, Logging, Settings, Diagnostics), доступный всем слоям, но не зависящий ни от одного из них | Infrastructure | Bus, Logging System |
| Command | Атомарное, обычно обратимое представление пользовательского действия, проходящее через Command Bus | Service Layer | Command Bus, Command Log |
| Command Log | Неизменяемый, дополняемый только в конец журнал всех выполненных Command | Core Layer | Command, History |
| Data Model | Совокупность типов, представляющих Data Slice и их метаданные внутри Core Engine | Core Layer | Data Slice, Storage Layer |
| Storage Layer | Абстракция над файловой системой, предоставляющая атомарную запись и чтение Document | Core Layer | Document, Bundle |
| Document | Единица сериализованного хранения, соответствующая ровно одной персистентной сущности | Core Layer | Storage Layer, Bundle |
| Execution | Конкретный запуск Workflow с собственным статусом, временем и Execution Context | Engine Layer | Execution Engine, Context |
| Context (Execution Context) | Параметры, при которых выполняется конкретная Execution | Engine Layer | Execution, Execution Engine |
| Service Registry | Механизм регистрации и обнаружения Service внутри Service Layer | Service Layer | Service, Dependency Injection |
| Worker Thread | Поток из пула, исполняющий Operation вне UI Thread | Concurrency | Thread Model, Execution Engine |
| I/O Thread | Поток из пула, исполняющий асинхронные операции файлового ввода-вывода | Concurrency | Storage Layer, Async Model |
| Renderer Process | ОС-процесс, исполняющий исключительно UI Layer | Process Model | Main Process, IPC |
| Main Process | ОС-процесс, исполняющий Core, Engine, Service и Application Layer | Process Model | Renderer Process, IPC |
| Golden-Output Test | Автоматизированный тест, сверяющий результат Operation с зафиксированным эталоном | Testing | Operation Engine, NFR-006 |
| Bundle | Директория на диске, содержащая Manifest и набор Document для Project или Plugin | Core Layer | Document, Project System |
| Extension Point | Формально определённая точка, через которую Plugin расширяет Engine без изменения его кода | Engine Layer | Plugin Engine, Operation Engine |

---

## 1. Architecture Assumptions

1. Приложение работает на десктопе: Windows, macOS, Linux. Traces to: Product Bible Assumption 2 (desktop-first).
2. Язык реализации Core Layer, Engine Layer, Service Layer, Application Layer: Rust. Обоснование: гарантии владения памятью на этапе компиляции напрямую реализуют Law 1 (Data is immutable) и ARCH-INVARIANT-003 (детерминизм) без рантайм-накладных расходов.
3. Язык реализации UI Layer: TypeScript поверх WebGPU/Canvas или нативного биндинга к системному GUI-тулкиту. Обоснование: не привязывает UI к единственной технологии рендеринга, соответствует Vision §4 (UI-слой переписываем).
4. Язык реализации Plugin: WebAssembly (WASM/WASI) как обязательный целевой формат исполнения; исходный язык Plugin не ограничен, если он компилируется в WASM/WASI. Traces to: FR-020, Law 14.
5. Все операции ввода-вывода асинхронны по умолчанию. Traces to: NFR-002, GOAL-001.
6. Все данные пользователя хранятся локально; сетевой доступ не является предпосылкой ни одной операции MVP. Traces to: FR-026, Constraint-003 (Bible).
7. Сеть используется только явно и с разрешения пользователя — как для Plugin (Permission), так и для Marketplace и AI-провайдеров. Traces to: Constraint-002, Constraint-007 (Bible).
8. Каждый Plugin исполняется в собственном ОС-процессе (Plugin Host Process), а не разделяет процесс с другим Plugin или с Main Process. Traces to: RISK-007 (Bible), Law 14.
9. Core Layer не имеет зависимости времени компиляции ни от одной библиотеки UI-рендеринга. Traces to: Constraint-005 (Bible), §18 Platform Vision.
10. Version control репозитория и структура пакетов организованы так, что нарушение границы слоя обнаруживается на этапе сборки, а не в рантайме. Traces to: NFR-010.

---

## 2. Architecture Goals

**GOAL-001:** UI Thread никогда не блокируется дольше чем на 16ms.
Priority: P0 | Traces to: NFR-002, CONSTRAINT-001 (Bible) | Metric: 95-й перцентиль времени кадра < 16ms под целевой нагрузкой.

**GOAL-002:** Любая Command, помеченная обратимой, может быть отменена и повторена без потери данных.
Priority: P0 | Traces to: FR-002, RULE-001 (Bible), Law 4 | Metric: 100% Reversible=Yes Command в Command Log поддерживают Undo/Redo.

**GOAL-003:** Plugin не может нарушить целостность данных пользователя за пределами собственного Sandbox.
Priority: P0 | Traces to: FR-020, RISK-007 (Bible) | Metric: 0 подтверждённых эскалаций привилегий в security-тестах за релизный цикл.

**GOAL-004:** Система восстанавливается после сбоя без потери зафиксированных данных.
Priority: P0 | Traces to: NFR-005, RISK-002 (Bible) | Metric: 100% Command, зафиксированных в Command Log до сбоя, воспроизводимы после перезапуска.

**GOAL-005:** Выполнение Operation детерминировано независимо от машины и числа повторов.
Priority: P0 | Traces to: FR-001, NFR-006 (Bible) | Metric: 100% совпадение с Golden-Output Test на всех поддерживаемых платформах.

**GOAL-006:** Core Layer не зависит от UI Layer или Plugin runtime ни на этапе компиляции, ни во время выполнения.
Priority: P0 | Traces to: Constraint-005 (Bible), Vision §18 | Metric: автоматическая проверка графа зависимостей в CI — 0 нарушений.

**GOAL-007:** Экспортированные форматы Project и Workflow читаемы без DataForge.
Priority: P1 | Traces to: FR-007, FR-012, Constraint-006 (Bible) | Metric: независимый парсер вне DataForge читает 100% полей экспортированного Bundle.

**GOAL-008:** Viewer открывает Data Slice, объём которого превышает доступную оперативную память.
Priority: P1 | Traces to: §22 Vision Performance Vision, FR-016 | Metric: Hex Viewer открывает файл в 10 раз больше доступной RAM без исчерпания памяти.

**GOAL-009:** AI Assistant никогда не применяет изменение к данным без явного подтверждения пользователем.
Priority: P0 | Traces to: FR-022, Constraint-007 (Bible), Law 7 | Metric: 0 применённых AI Suggestion без соответствующей подтверждающей Command в Command Log.

**GOAL-010:** Граф зависимостей модулей остаётся ацикличным при любом изменении кодовой базы.
Priority: P0 | Traces to: INVARIANT-012 (Bible), RISK-012 | Metric: CI-проверка ациклической структуры проходит на каждом коммите.

---

## 3. Architecture Principles

**PRINCIPLE-001: Separation of Concerns**
Statement: Каждый модуль имеет ровно одну причину для изменения.
Rationale: Модуль со смешанной ответственностью невозможно тестировать и заменять независимо (Vision анти-паттерн God Objects).
Violation Consequence: Изменение в одной предметной области требует изменения в нескольких модулях одновременно — рост стоимости сопровождения на 500 инженерах становится нелинейным.

**PRINCIPLE-002: Dependency Inversion**
Statement: Верхние слои зависят от абстракций (трейтов/интерфейсов), определённых нижними слоями, а не от их конкретных реализаций.
Rationale: Позволяет заменить реализацию Storage Layer или Engine Layer без изменения кода, который её использует.
Violation Consequence: Прямая зависимость от конкретного типа делает невозможной подмену реализации в тестах и при будущей миграции технологии.

**PRINCIPLE-003: Explicit Boundaries**
Statement: Границы модулей явны и проверяемы на этапе компиляции через видимость типов пакета/крейта.
Rationale: Устный уговор о границах модуля не масштабируется на 500 инженеров; граница обязана быть механически проверяемой.
Violation Consequence: Незаметный импорт внутреннего типа другого модуля создаёт скрытую связанность, обнаруживаемую только при поломке в проде.

**PRINCIPLE-004: Immutable by Default**
Statement: Данные иммутабельны по умолчанию; мутация возможна только через явно обозначенный, единственный владеющий контекст (staging).
Rationale: Прямая реализация Law 1 (Data is immutable) и Constraint-004 (Bible) на уровне типовой системы.
Violation Consequence: Скрытая мутация через разделяемую ссылку делает поведение системы недетерминированным и ломает GOAL-005.

**PRINCIPLE-005: Fail Fast**
Statement: Ошибки типов и нарушения контрактов обнаруживаются на этапе компиляции; ошибки состояния — на границе модуля при первом нарушении инварианта, а не позже по цепочке вызовов.
Rationale: Чем позже обнаружена ошибка относительно источника, тем дороже её диагностика.
Violation Consequence: Ошибка, замаскированная промежуточным слоем, проявляется в непредсказуемом месте системы.

**PRINCIPLE-006: Composition over Inheritance**
Statement: Функциональность собирается через композицию небольших компонентов (трейтов/интерфейсов), а не через иерархию наследования.
Rationale: Иерархии наследования создают хрупкую связанность, несовместимую с Plugin-first (Law 6): Plugin не может наследовать закрытый тип Core.
Violation Consequence: Расширение поведения требует модификации базового класса — прямое нарушение Plugin-first.

**PRINCIPLE-007: Zero-cost Abstractions**
Statement: Абстракции Core и Engine Layer не добавляют накладных расходов в рантайме сверх ручной реализации того же поведения.
Rationale: Прямая реализация Law 13 (Performance is a feature) и GOAL-001/GOAL-005.
Violation Consequence: Накопление "удобных" абстракций с рантайм-стоимостью незаметно нарушает latency budget.

**PRINCIPLE-008: Cross-Cutting Infrastructure Isolation**
Statement: Infrastructure (Event Bus, Command Bus, Logging System, Settings System, Diagnostics) доступна любому слою, но сама зависит не более чем от Core Layer и никогда — от Engine, Service, Application или UI Layer.
Rationale: Кросс-слойные утилиты нужны каждому слою (например, логирование), но не должны становиться скрытым каналом обхода Layered Architecture (раздел 5).
Violation Consequence: Infrastructure, зависящая от верхнего слоя, создаёт циклическую зависимость и нарушает GOAL-010 и ARCH-INVARIANT-009.

---

## 4. High-Level Architecture

Система состоит из пяти строго упорядоченных слоёв (Core → Engine → Service → Application → UI) и параллельного кросс-слойного Infrastructure-яруса. Зависимости внутри пяти слоёв направлены исключительно сверху вниз: слой зависит только от слоя непосредственно под ним (PRINCIPLE-003). Infrastructure — исключение, явно обозначенное PRINCIPLE-008: любой слой может использовать Infrastructure, но Infrastructure зависит не выше Core Layer.

Границы безопасности проходят в двух местах: между Main Process и Renderer Process (граница процесса, IPC — раздел 11) и между Main Process и каждым Plugin Host Process (граница Sandbox — раздел 34).

```mermaid
graph TD
    subgraph UI["UI Layer — Renderer Process"]
        UIF[UI Framework]
        VW[Viewers]
        WE[Workflow Editor Surface]
        PN[Panels / Inspector]
    end

    subgraph APP["Application Layer — Main Process"]
        AK[Application Kernel]
        WM[Workspace Manager]
        PSY[Project System]
    end

    subgraph SVC["Service Layer — Main Process"]
        WFS[WorkflowService]
        OPS[OperationService]
        EXS[ExecutionService]
        VWS[ViewerService]
        PLS[PluginService]
        AIS[AIService]
        PRS[ProjectService]
        WSS[WorkspaceService]
        MKS[MarketplaceService]
    end

    subgraph ENG["Engine Layer — Main Process"]
        WFE[Workflow Engine]
        OE[Operation Engine]
        EE[Execution Engine]
        VE[Viewer Engine]
        PE[Plugin Engine]
        AIE[AI Engine]
    end

    subgraph CORE["Core Layer — Main Process"]
        CE[Core Engine]
        DM[Data Model]
        ST[Storage Layer]
    end

    subgraph INFRA["Infrastructure — Cross-cutting"]
        EB[Event Bus]
        CB[Command Bus]
        LOG[Logging System]
        SET[Settings System]
        DIAG[Diagnostics]
    end

    subgraph SEC["Security Boundary"]
        PHP1[Plugin Host Process A]
        PHP2[Plugin Host Process B]
    end

    UIF --> AK
    WE --> AK
    VW --> AK
    PN --> AK

    AK --> WFS
    AK --> PRS
    AK --> WSS
    WM --> WSS
    PSY --> PRS

    WFS --> WFE
    OPS --> OE
    EXS --> EE
    VWS --> VE
    PLS --> PE
    AIS --> AIE
    MKS --> PE
    PRS --> CE
    WSS --> CE

    WFE --> CE
    OE --> CE
    EE --> CE
    VE --> CE
    PE --> CE
    AIE --> CE

    CE --> DM
    CE --> ST

    PE -.brokered IPC.-> PHP1
    PE -.brokered IPC.-> PHP2

    INFRA -.available to all layers.-> UI
    INFRA -.available to all layers.-> APP
    INFRA -.available to all layers.-> SVC
    INFRA -.available to all layers.-> ENG
    INFRA --> CORE
```

---

## 5. Layered Architecture

**Layer:** Core Layer
Position: 1 (нижний)
Responsibility: Неизменяемая модель данных, персистентное хранение, детерминированные примитивы.
Allowed Dependencies: Нет доменных зависимостей; допустима зависимость от Infrastructure (раздел 8/9) только для логирования собственных внутренних ошибок.
Forbidden Dependencies: Engine Layer, Service Layer, Application Layer, UI Layer, любая UI-библиотека, любой сетевой клиент, любой Plugin runtime.
Key Components: Core Engine, Data Model, Storage Layer.
Interfaces Exposed: Data Slice API, Storage API (Document read/write/list), Command Log API.
Interfaces Consumed: нет (самый нижний слой).

**Layer:** Engine Layer
Position: 2
Responsibility: Реализация доменной логики шести Engine, каждый владеет своей предметной областью.
Allowed Dependencies: Core Layer, Infrastructure.
Forbidden Dependencies: Service Layer, Application Layer, UI Layer, другие Engine напрямую (взаимодействие Engine-к-Engine — только через Event Bus или общий тип Core Layer).
Key Components: Workflow Engine, Operation Engine, Execution Engine, Viewer Engine, Plugin Engine, AI Engine.
Interfaces Exposed: типизированные доменные API для Service Layer (по одному на Engine).
Interfaces Consumed: Data Slice API, Storage API из Core Layer.

**Layer:** Service Layer
Position: 3
Responsibility: Композиция одного или нескольких Engine в высокоуровневые сценарии использования для Application Layer; управление Event Bus/Command Bus подписками для конкретного use-case.
Allowed Dependencies: Engine Layer, Infrastructure.
Forbidden Dependencies: Application Layer, UI Layer.
Key Components: WorkflowService, OperationService, ExecutionService, ViewerService, PluginService, AIService, ProjectService, WorkspaceService, MarketplaceService.
Interfaces Exposed: Service Registry API — по одному контракту на Service.
Interfaces Consumed: доменные API Engine Layer.

**Layer:** Application Layer
Position: 4
Responsibility: Оркестрация запуска, остановки и координации Workspace/Project в рамках одного запущенного экземпляра приложения.
Allowed Dependencies: Service Layer, Infrastructure.
Forbidden Dependencies: UI Layer (Application Layer не знает о конкретных виджетах; общается только через IPC-контракт, раздел 11).
Key Components: Application Kernel, Workspace Manager, Project System.
Interfaces Exposed: IPC-контракт для Renderer Process.
Interfaces Consumed: Service Registry API.

**Layer:** UI Layer
Position: 5 (верхний)
Responsibility: Визуальное представление и приём пользовательского ввода.
Allowed Dependencies: Application Layer (исключительно через IPC-контракт), Infrastructure (только Logging System и Diagnostics — для клиентского логирования).
Forbidden Dependencies: Service Layer, Engine Layer, Core Layer — UI Layer никогда не импортирует ни один из этих слоёв напрямую, только через IPC.
Key Components: UI Framework, Viewers (поверхность рендеринга), Workflow Editor (поверхность рендеринга), Panels/Inspector.
Interfaces Exposed: нет (верхний слой).
Interfaces Consumed: IPC-контракт Application Layer.

**Правило зависимостей:** слой зависит только от слоя непосредственно под ним, за единственным явным исключением Infrastructure (PRINCIPLE-008). Нарушение этого правила — блокирующая ошибка сборки (раздел 31, Compile-Time Checks).

---

## 6. Core Engine

**Component:** Core Engine
Purpose: Владеть неизменяемой моделью данных и гарантировать детерминизм на самом нижнем уровне системы.
Responsibility: Data Slice, History, Snapshot, Command Log; валидация Data Type; вычисление и кэширование производных Data Slice.
Key Abstractions: `DataSlice` (иммутабельный, потокобезопасный через разделяемую ссылку), `DataType` (типовой дескриптор с правилами валидации), `Document` (сериализуемая единица хранения), `CommandLogEntry`.
Data Ownership: единственный владелец канонической формы всех Data Slice в системе; все верхние слои получают разделяемые иммутабельные ссылки, не копии.
Lifecycle: инициализируется первым при старте Main Process (раздел 7, Bootstrap Order), уничтожается последним при остановке.
Thread Model: не создаёт собственных потоков; методы безопасны для вызова из Worker Thread и I/O Thread пулов, синхронизация — через внутренние примитивы без блокировки читателей (см. раздел 25).

**Data Model:** Примитивные, составные и специализированные типы согласно Product Bible §12; каждый тип реализует детерминированную сериализацию в Document и обратно; валидация типа выполняется при присвоении Data Type конкретному Data Slice, до любой Operation.

**Storage Layer:** см. раздел 21 — детальное описание вынесено в отдельную секцию по требованию структуры документа; здесь фиксируется, что Core Engine — единственный клиент Storage Layer снизу; никто выше Engine Layer не обращается к Storage Layer напрямую (PRINCIPLE-003).

**Error Types:** `CoreError` — корневой тип, варианты: `ValidationError` (нарушение Data Type), `IntegrityError` (нарушение Provenance/Snapshot цепочки), `StorageError` (см. также раздел 21), `NotFoundError`. Ни один вариант не пересекает границу Core Layer без явного оборачивания в доменный тип Engine Layer (раздел 33).

**Logging:** Core Engine пишет структурированные записи через Logging System (Infrastructure) с уровнем не выше `warn` в штатном режиме; `error` — только при нарушении инварианта.

**Metrics:** количество активных Data Slice в памяти, суммарный объём памяти, занятой Data Slice, латентность Operation p50/p95/p99, размер Command Log.

**Требование выполнено:** Core Engine не содержит ни одного импорта из Engine, Service, Application или UI Layer — проверяется автоматически (раздел 31).

---

## 7. Application Kernel

**Component:** Application Kernel
Purpose: Оркестрация запуска и остановки приложения; единственная точка входа Main Process.
Lifecycle Management: владеет порядком инициализации/остановки всех нижестоящих слоёв; является единственным компонентом, которому разрешено создавать Workspace Manager и Project System (Application Layer) и связывать их со Service Layer.
Bootstrap Order: (1) Infrastructure (Logging, Settings, Event Bus, Command Bus) → (2) Storage Layer → (3) Core Engine → (4) шесть Engine Layer компонентов параллельно → (5) Service Layer → (6) Workspace Manager восстанавливает последний Session (FR-005) → (7) IPC-канал к Renderer Process открывается → (8) UI Layer сигнализирует готовность.
Shutdown Order: обратный порядку инициализации, с одним отличием — перед остановкой Core Engine Application Kernel обязан дождаться флаша всех незафиксированных записей Command Log в Storage Layer (GOAL-004).
Crash Recovery: см. раздел 39 — Application Kernel является инициатором процедуры восстановления при следующем запуске.
State Persistence: Application Kernel не хранит собственное состояние; делегирует персистентность Workspace Manager (Workspace State) и Settings System (глобальная конфигурация).

```mermaid
stateDiagram-v2
    [*] --> Bootstrapping
    Bootstrapping --> InfrastructureReady: Infrastructure инициализирована
    InfrastructureReady --> CoreReady: Core Layer инициализирован
    CoreReady --> EnginesReady: все Engine инициализированы
    EnginesReady --> ServicesReady: Service Layer инициализирован
    ServicesReady --> SessionRestoring: Workspace Manager восстанавливает Session
    SessionRestoring --> Running: IPC-канал открыт, UI сигнализировала готовность
    Running --> ShuttingDown: пользователь закрывает приложение
    Running --> CrashRecovering: обнаружен необработанный сбой дочернего процесса
    CrashRecovering --> Running: восстановление завершено
    ShuttingDown --> FlushingCommandLog: ожидание флаша Command Log
    FlushingCommandLog --> [*]
```

---

## 8. Service Layer

**Component:** Service Layer
Purpose: Предоставление высокоуровневых, ориентированных на сценарии использования API для Application Layer, скрывающих внутреннее устройство Engine Layer.
Service Registry: каждый Service регистрируется при инициализации Service Layer (раздел 7, шаг 5) под уникальным именем; Application Layer разрешает зависимость на Service исключительно через Service Registry, не через прямую конструкцию (раздел 30).
Service Contracts: каждый Service экспортирует один трейт/интерфейс, скрывающий, какой Engine или комбинация Engine стоит за ним; Application Layer зависит только от контракта.

**WorkflowService** — Purpose: создание, редактирование, валидация, версионирование Workflow. Traces to: FR-009, FR-010, FR-012. Wraps: Workflow Engine.
**OperationService** — Purpose: поиск, регистрация, вызов Operation. Traces to: FR-013, FR-014, FR-015. Wraps: Operation Engine.
**ExecutionService** — Purpose: запуск, приостановка, отмена выполнения Workflow. Traces to: FR-001, FR-011. Wraps: Execution Engine.
**ViewerService** — Purpose: подбор и предоставление данных для Viewer. Traces to: FR-016–FR-019. Wraps: Viewer Engine.
**PluginService** — Purpose: установка, включение, отключение, удаление Plugin. Traces to: FR-020, FR-021. Wraps: Plugin Engine.
**AIService** — Purpose: запрос AI Suggestion, передача подтверждения/отклонения. Traces to: FR-022, FR-023. Wraps: AI Engine.
**ProjectService** — Purpose: жизненный цикл Project, экспорт/импорт, снапшоты. Traces to: FR-006, FR-007, FR-008. Wraps: Core Engine (через Project System контракт).
**WorkspaceService** — Purpose: жизненный цикл Workspace, восстановление Session. Traces to: FR-004, FR-005. Wraps: Core Engine (через Workspace Manager контракт).
**MarketplaceService** — Purpose: публикация, обнаружение, установка Plugin через Marketplace. Traces to: FR-024, FR-025. Wraps: Plugin Engine + сетевой клиент (opt-in).

**Примечание о расширении списка:** SettingsService, LoggingService, DiagnosticService из шаблона задания реализованы как часть Infrastructure (раздел 8 не владеет ими напрямую — см. PRINCIPLE-008 и разделы 22–24), поскольку Product Bible явно определяет Settings & Configuration как cross-cutting компонент без вложенности (Product Bible, раздел 8 Dependency Map). Список Service выше расширен добавлением MarketplaceService для полного покрытия всех десяти модулей Product Bible — расширение списка разрешено, сокращение — нет.

---

## 9. Event Bus

**Component:** Event Bus
Purpose: Децентрализованное, слабо связанное уведомление о фактах, произошедших в системе (не команды — команды идут через Command Bus, раздел 10).
Event Types: `DomainEvent` (например, `WorkflowSaved`, `ExecutionCompleted`, `PluginInstalled`), `DiagnosticEvent` (метрики, health-check результаты), `SecurityEvent` (попытка нарушения Permission).
Publish Model: любой компонент любого слоя публикует событие через Infrastructure-контракт `EventBus::publish`, не зная, кто подписан.
Subscribe Model: подписка по типу события (topic), множественная подписка разрешена; подписчик из более низкого слоя на событие, опубликованное более высоким слоем, запрещён компилятором (тип события верхнего слоя недоступен нижнему).
Ordering Guarantees: FIFO-порядок гарантирован в пределах одного topic и одного паблишера; порядок между разными topic не гарантирован.
Thread Safety: Event Bus безопасен для конкурентной публикации из любого потока; доставка подписчику происходит на собственном потоке подписчика (never на потоке паблишера), чтобы публикация никогда не блокировала UI Thread.
Backpressure: для `SecurityEvent` и `DomainEvent`, влияющих на целостность данных, — блокирующая доставка с ограниченной очередью (паблишер ждёт, если очередь полна); для `DiagnosticEvent` — неблокирующая очередь с политикой drop-oldest при переполнении.

**Правило:** компоненты не вызывают методы друг друга напрямую поперёк Engine Layer или между Service и Engine разных доменов; такое взаимодействие — исключительно через Event Bus.

---

## 10. Command Bus

**Component:** Command Bus
Purpose: Единая точка прохождения каждого пользовательского действия с гарантией возможности Undo/Redo, где это технически возможно (RULE-001).
Command Model: `Command` — структура с уникальным `CommandId` (UUID), типом действия, полезной нагрузкой (параметры), флагом `Reversible: bool`, ссылкой на предшествующий `CommandId` (для построения линейной истории).
Execution Model: Command Bus принимает Command от Service Layer, синхронно валидирует контракт (тип данных, права), затем передаёт на исполнение соответствующему Service; результат атомарно применяется к состоянию и атомарно дописывается в Command Log до подтверждения UI (write-ahead, раздел 39).
Undo Model: для `Reversible: true` Command Bus хранит обратную операцию (либо явно предоставленную Service, либо восстановленную из снапшота состояния до Command); Undo — это отдельная Command с обратным эффектом, также логируемая.
Redo Model: Redo — повторное применение отменённой Command из локального redo-стека, инвалидируемого при любой новой Command, кроме Undo/Redo.
Transactionality: одна Command — одна атомарная транзакция над состоянием; частично применённая Command невозможна (RULE-003, Zero hidden state).
Audit Trail: каждая Command, включая нереверсивные, безусловно записывается в Command Log — Command Log является источником данных для FR-003 (История как первоклассная сущность).

**Требование выполнено:** каждое пользовательское действие представлено как Command; необратимая Command (например, применение хеш-функции) фиксируется в Command Log, но не предлагает UX-002 Undo affordance.

---

## 11. IPC (Inter-Process Communication)

Существуют три категории процессов:

1. **Main Process** — единственный экземпляр на приложение; исполняет Core, Engine, Service, Application Layer.
2. **Renderer Process** — один экземпляр на открытое окно UI Layer.
3. **Plugin Host Process** — по одному экземпляру на каждый активный (Enabled и загруженный) Plugin.

**Протокол коммуникации:** структурные сообщения через локальный (не сетевой) IPC-канал ОС (доменный сокет/именованный канал в зависимости от платформы), никогда не пересекающий границу устройства.

**Сериализация сообщений:** версионированная бинарная схема; каждое сообщение несёт номер версии схемы, что позволяет Main Process и Renderer Process обновляться независимо в пределах заявленного окна совместимости (NFR-007 применяется по аналогии к IPC-контракту).

**Main Process ↔ Renderer Process:** двунаправленный канал; Renderer Process отправляет только Command (раздел 10), Main Process отправляет только события состояния (проекции Event Bus, отфильтрованные для UI) — Renderer Process никогда не получает сырой доступ к Core Layer типам.

**Main Process ↔ Plugin Host Process:** односторонне инициируемый Main Process канал вызова (Plugin Engine — брокер), Plugin Host Process может отправлять только запросы на использование Permission (файл, сеть) и результаты выполнения зарегистрированной Operation/Viewer; Plugin Host Process никогда не инициирует произвольный IPC к Renderer Process напрямую.

**Обработка ошибок коммуникации:** разрыв канала с Renderer Process переводит Main Process в режим ожидания переподключения с сохранённым состоянием (не завершение работы); разрыв канала с Plugin Host Process интерпретируется Plugin Engine как сбой Plugin (раздел 16, Plugin Lifecycle — переход в Faulted).

**Таймауты и повторные попытки:** запрос Renderer → Main Process — таймаут 5 секунд, без автоматического повтора (повтор инициирует пользователь через UI); запрос Main Process → Plugin Host Process — таймаут, заданный декларацией Plugin (по умолчанию 2 секунды для синхронных Operation), без автоматического повтора, поскольку Operation обязана быть детерминированной и безопасный повтор может выполнить только вызывающая сторона, зная контекст.

---

## 12. Workflow Engine

**Component:** Workflow Engine
Purpose: Владеть моделью Workflow как графа и управлять его валидацией, версионированием и жизненным циклом независимо от визуального представления.
Key Entities: Workflow, Graph, Node, Edge, Port, Pipeline (производная линейная проекция), Template.
State Machine: см. диаграмму ниже.
Validation: при каждом изменении Graph (добавление/удаление Node или Edge) Workflow Engine синхронно проверяет совместимость Data Type на границах Port (Product Bible §12) — несовместимое соединение отклоняется до сохранения, не во время выполнения.
Optimization: Workflow Engine строит топологический порядок Node для Execution Engine и определяет минимальное поддерево Graph, необходимое для конкретного Sink Node (pull-модель, Product Bible §11).
Serialization: Workflow сериализуется в Document с версионированной схемой; экспорт как читаемый документ (FR-012) — отдельная, производная сериализация, не заменяющая исполняемую форму.
Versioning: каждое зафиксированное изменение Workflow создаёт новый Snapshot в цепочке Project (Product Bible §11).

```mermaid
stateDiagram-v2
    [*] --> Draft: создан новый Workflow
    Draft --> Validating: пользователь вносит изменение Graph
    Validating --> Draft: изменение валидно, ожидает Commit
    Validating --> Rejected: несовместимость Data Type на Port
    Rejected --> Draft: пользователь исправляет граф
    Draft --> Committed: Command Bus фиксирует изменение (Snapshot создан)
    Committed --> Draft: новое редактирование поверх Snapshot
    Committed --> Executing: ExecutionService запускает Workflow
    Executing --> Committed: выполнение завершено или отменено
    Committed --> Archived: Project закрыт
    Archived --> [*]
```

---

## 13. Operation Engine

**Component:** Operation Engine
Purpose: Владеть реестром всех доступных Operation и обеспечивать их безопасный, типобезопасный вызов.
Operation Registry: единая, потокобезопасная таблица `OperationId → OperationDescriptor` (сигнатура входа/выхода, категория, флаг Reversible, происхождение — Core или конкретный Plugin).
Operation Discovery: OperationService (Service Layer) запрашивает Operation Engine по категории, имени или совместимому Data Type входа/выхода (FR-014); поиск — операция только чтения над реестром.
Operation Validation: при регистрации Operation Engine проверяет, что заявленная сигнатура Port соответствует зарегистрированным Data Type; при вызове — что фактический Data Slice соответствует заявленному входному Data Type.
Operation Composition: составные Operation строятся исключительно через Workflow (последовательность Node), Operation Engine не предоставляет собственного механизма композиции — это предотвращает Duplicate Logic (Vision, Приложение B, пункт 8) с Workflow Engine.
Core Operations: встроенный каталог категорий Encoding, Hashing, Parsing (Product Bible §7).
Plugin Operations: регистрируются исключительно через Plugin Engine во время инициализации Plugin (Extension Point, раздел 0); Operation Engine не различает происхождение Operation при вызове — оба пути проходят одну и ту же валидацию.

**Требование выполнено:** каждая зарегистрированная Operation обязана быть детерминированной; Golden-Output Test — обязательное условие регистрации в CI для Core Operation и условие прохождения аудита для Plugin Operation (FR-025).

---

## 14. Execution Engine

**Component:** Execution Engine
Purpose: Превратить Workflow в план выполнения и исполнить его, отслеживая прогресс и обеспечивая точки останова.
Execution Model: Workflow Engine предоставляет топологически отсортированный минимальный поддерево Graph; Execution Engine строит из него план выполнения — направленный список задач с явными зависимостями по данным.
Scheduling: независимые Node (не связанные путём зависимости данных) планируются на разных Worker Thread из общего пула; зависимая Node ожидает завершения предшествующей через канал завершения задачи, не через опрос.
Parallelism: две Node параллельны тогда и только тогда, когда между ними нет пути в Graph; Merge Node ожидает завершения всех входных путей перед выполнением.
Cancellation: каждая Execution несёт токен отмены; отмена распространяется кооперативно — выполняющаяся Operation обязана проверять токен на границах, определённых Operation Engine (не принудительное прерывание потока, чтобы не оставить Data Slice в противоречивом состоянии).
Progress: Execution Engine публикует `DomainEvent::ExecutionProgress` через Event Bus после завершения каждой Node; ViewerService и WorkflowService подписаны для обновления UI.
Breakpoints: Breakpoint регистрируется на входном Port конкретной Node; перед вызовом Operation Execution Engine проверяет наличие Breakpoint и, если найден, переводит Execution в состояние Paused, публикует событие с текущим Data Slice для инспекции (FR-011).
Memory Management: см. раздел 25 — Execution Engine запрашивает Data Slice у Core Engine по разделяемой иммутабельной ссылке, никогда не копирует буфер без явной необходимости (например, при параллельном чтении одного Data Slice двумя независимыми ветвями Graph — Arc-клонирование указателя, не данных).
Error Recovery: ошибка внутри Operation останавливает соответствующую ветвь Execution, не всю Execution целиком; уже вычисленные Data Slice в других ветвях сохраняются и доступны для инспекции (RULE-003 — молчаливая потеря данных запрещена).

```mermaid
sequenceDiagram
    participant UI as UI Layer
    participant AK as Application Kernel
    participant EXS as ExecutionService
    participant WFE as Workflow Engine
    participant EE as Execution Engine
    participant OE as Operation Engine
    participant CE as Core Engine

    UI->>AK: Command "Run Workflow"
    AK->>EXS: execute(workflowId)
    EXS->>WFE: getExecutionPlan(workflowId)
    WFE-->>EXS: topologically sorted Graph
    EXS->>EE: run(plan, context)
    loop для каждой готовой Node
        EE->>OE: invoke(operationId, inputSlice)
        OE->>CE: read DataSlice
        CE-->>OE: immutable DataSlice reference
        OE-->>EE: outputSlice
        EE->>CE: commit new DataSlice version
        EE-->>EXS: ExecutionProgress event (via Event Bus)
    end
    EE-->>EXS: ExecutionCompleted
    EXS-->>AK: result
    AK-->>UI: state update (via IPC)
```

---

## 15. Viewer Engine

**Component:** Viewer Engine
Purpose: Управлять регистрацией Viewer-типов и предоставлять им иммутабельный доступ к Data Slice без побочных эффектов.
Viewer Registry: таблица `ViewerTypeId → ViewerDescriptor` (совместимые Data Type, происхождение — Core или Plugin).
Viewer Selection: ViewerService предлагает пользователю все зарегистрированные Viewer, совместимые с Data Type выбранного Data Slice; выбор — явное действие пользователя, автоматический выбор единственного совместимого варианта допустим только если он один.
Viewer Lifecycle: создаётся при открытии представления, обновляется реактивно на изменение Data Slice (новая иммутабельная версия — новый рендер, не мутация существующего), уничтожается при закрытии представления пользователем.
Data Binding: Viewer Engine передаёт Viewer только разделяемую иммутабельную ссылку на Data Slice — ни один Viewer не имеет метода записи в Data Slice (структурная гарантия на уровне трейта).
Interaction Model: взаимодействие пользователя внутри Viewer (например, выделение диапазона байт) порождает Command через Command Bus (например, "создать Annotation"), а не прямую мутацию.
Extensibility: Plugin регистрирует новый Viewer-тип через тот же Extension Point механизм, что Operation Engine — Viewer Engine не знает, откуда пришла регистрация (Core или Plugin), что предотвращает Duplicate Logic.

**Обязательные Viewer (Core):** Hex Viewer, Text Viewer, Image Viewer, Structured Data Viewer, Network Protocol Viewer, Binary Diff Viewer — соответствуют FR-016–FR-019 и Feature Catalog Product Bible.

**Правило:** Core Engine не содержит ни одного типа, специфичного для визуализации; Viewer Engine — единственный мост между Data Model и её представлением (GOAL-006 расширен на Viewer Engine аналогично Core Layer).

---

## 16. Plugin Engine

**Component:** Plugin Engine
Purpose: Управлять полным жизненным циклом Plugin с гарантией изоляции.
Plugin Format: WebAssembly модуль (WASM), исполняемый в среде WASI с ограниченным набором системных вызовов, определённым Sandbox-политикой.
Sandbox Model: каждый Plugin исполняется в собственном Plugin Host Process (раздел 11); WASI-рантайм внутри процесса дополнительно ограничивает доступ к памяти линейным адресным пространством модуля — двухуровневая изоляция (ОС-процесс + WASM linear memory).
Plugin API: единственный способ Plugin получить данные или зарегистрировать возможность — вызов через брокерский IPC-канал к Plugin Engine; Plugin API — это сериализуемый контракт (не разделяемая память, не прямые указатели).
Plugin Permissions: декларируются в Manifest Plugin до установки (файловая система — по конкретному пути, сеть — по конкретному хосту, доступ к категории Data Type); Plugin Engine отклоняет любой вызов возможности, не декларированной в Manifest, на этапе брокеринга (RULE-004, Bible).
Plugin Discovery: локальная установка из файла (MVP, FR-021) или через MarketplaceService (Beta/V1, FR-024).
Plugin Lifecycle: см. диаграмму ниже.
Plugin Marketplace: MarketplaceService инициирует установку, Plugin Engine выполняет фактическую загрузку и запуск Plugin Host Process; аудит (FR-025) выполняется до появления Plugin в каталоге Marketplace, не во время установки.
Security Model: модель угроз — раздел 34; ключевая защита — принцип наименьших привилегий (default-deny), декларативные Permission, изоляция процесса и памяти.

```mermaid
sequenceDiagram
    participant User
    participant PLS as PluginService
    participant PE as Plugin Engine
    participant PHP as Plugin Host Process

    User->>PLS: install(pluginBundle)
    PLS->>PE: validateManifest(pluginBundle)
    PE-->>PLS: declared Permissions
    PLS-->>User: показать запрошенные Permission
    User->>PLS: подтвердить установку
    PLS->>PE: register(pluginBundle)
    PE->>PHP: spawn(WASI runtime, module)
    PHP-->>PE: ready
    PE->>PE: зарегистрировать Operation/Viewer в реестрах
    User->>PLS: enable(pluginId)
    PLS->>PE: activate(pluginId)
    Note over PHP: Plugin исполняется, вызовы брокеруются через IPC
    User->>PLS: disable(pluginId)
    PLS->>PE: deactivate(pluginId)
    PE->>PHP: terminate
    PHP-->>PE: terminated
```

**Правило:** Plugin никогда не имеет прямого доступа к файловой системе, сети или памяти другого Plugin; все взаимодействия — исключительно через Plugin API, брокеруемый Plugin Engine.

---

## 17. AI Engine

**Component:** AI Engine
Purpose: Предоставлять AI Suggestion на основе анализа Data Slice и Workflow через подключаемых провайдеров.
Model Hosting: pluggable — AI Engine не хостит собственную базовую модель (Product Bible §13, Outside DataForge, пункт 3); поддерживаются два класса провайдеров: (a) локальный провайдер, исполняемый как разновидность Plugin в собственном Plugin Host Process без сетевого Permission; (b) удалённый провайдер, доступный только при явном opt-in сетевом Permission на конкретный хост (Constraint-007, Assumption 7 этого документа).
Model Types: категория провайдера декларируется явно (локальный/удалённый) — AI Engine не делает предположений о типе модели за пределами этого разделения.
Inference API: AI Engine передаёт провайдеру только тот Data Slice, на который пользователь явно указал в запросе AI Suggestion — не весь Project и не весь Workspace.
Privacy: для удалённого провайдера AI Engine обязан отобразить пользователю, какой именно фрагмент данных будет передан, до отправки запроса (аналогично требованию раздела 40 Telemetry Architecture).
Capabilities: предложение трансформации Workflow, аннотация аномалии/паттерна в Data Slice.
Limitations: AI Engine не имеет прямого доступа к Command Bus для применения изменений — только к каналу предложений, читаемому AIService.
Human in the Loop: каждое AI Suggestion обязано пройти через явное подтверждение пользователя в Workflow Editor прежде, чем стать Command (FR-022, GOAL-009); отклонённое предложение отбрасывается без следа в Command Log, кроме самого факта отклонения в History.

**Правило:** AI Engine никогда не вызывает Command Bus напрямую — только AIService по явному действию пользователя формирует Command подтверждения.

---

## 18. External Tool Engine

Этот компонент **не существует как отдельный Engine** в архитектуре DataForge.

**Обоснование:** ни один Functional Requirement Product Bible не обосновывает выделенный движок оркестрации произвольных внешних процессов; Product Bible §3 явно определяет DataForge не как IDE и не как оболочку общего назначения. Введение такого Engine нарушило бы Правило 2 текущего документа (запрет на компоненты без трассируемости к FR) и представляло бы собой анти-паттерн Premature Specialization in Core (Vision, Приложение B, пункт 18).

**Фактический механизм:** интеграция с внешним инструментом, если она когда-либо потребуется, реализуется исключительно как категория Plugin, работающая по тем же правилам Plugin Engine (раздел 16): собственный Plugin Host Process, декларируемые Permission, отсутствие повышенных привилегий относительно любого другого Plugin. Никакого специального статуса "внешний инструмент" в модели Permission не существует.

---

## 19. Project System

**Component:** Project System
Purpose: Управлять хранением, версионированием и переносимостью Project.
Project Structure: Bundle-директория внутри Workspace, содержащая `manifest.document`, поддиректории для Workflow-документов, Artifact, Annotation и цепочки Snapshot.
Project Format: каждая сущность — отдельный Document с версионированной схемой (раздел 21); сам Bundle не является единым бинарным файлом (GOAL-007).
Versioning: линейная или ветвящаяся цепочка Snapshot, каждый Snapshot ссылается на родителя; явное сохранение пользователем создаёт новый Snapshot (FR-008).
Sharing: Bundle копируется целиком (файловая операция, вне ответственности Project System) или экспортируется через ProjectService в архивированную форму для передачи одним файлом (FR-007).
Integrity: при открытии Project System проверяет консистентность Manifest со списком фактически присутствующих Document; несоответствие сообщается пользователю явно (UX-005), Project не открывается в противоречивом состоянии.

---

## 20. Workspace Manager

**Component:** Workspace Manager
Purpose: Управлять жизненным циклом Workspace и Session.
Workspace Structure: корневая директория, содержащая `.dataforge/workspace.manifest`, ссылки на 0..N Project-директорий (не обязательно вложенных физически — Workspace хранит пути).
State Persistence: Session (открытые Project, расположение панелей, активные Viewer) сохраняется как Document при каждом контрольном чекпоинте (не только при закрытии — периодический чекпоинт снижает потерю данных при сбое, GOAL-004).
Multi-Workspace: каждый Workspace — независимый экземпляр Workspace Manager внутри того же Main Process; общие только Infrastructure-компоненты (Settings System на глобальном уровне).
Settings Scope: см. раздел 22 — Workspace Manager потребляет, но не владеет Settings System.

---

## 21. Storage Layer

**Component:** Storage Layer
Purpose: Абстракция над файловой системой, предоставляющая атомарное чтение/запись Document.
Storage Backends: локальная файловая система (единственный обязательный backend для MVP); интерфейс backend абстрагирован трейтом, что оставляет техническую возможность будущих backend без изменения Core Engine (PRINCIPLE-002).
Data Format: каждый Document — самоописываемый файл с заголовком версии схемы и контрольной суммой содержимого.
Atomicity: запись выполняется по схеме write-to-temp-then-rename (атомарная замена на уровне файловой системы), исключая состояние частично записанного Document.
Integrity: контрольная сумма проверяется при каждом чтении; несовпадение — `CoreError::IntegrityError`, Document не возвращается как валидный.
Performance: большие Data Slice читаются через memory-mapping файла, а не полную загрузку в память (GOAL-008); запись больших производных Data Slice выполняется потоково через I/O Thread пул, не блокируя Worker Thread.

```mermaid
graph LR
    subgraph CoreEngine
        API[Storage API]
    end
    API --> ATOMIC[Atomic Write - temp + rename]
    API --> MMAP[Memory-Mapped Read]
    API --> CHECKSUM[Checksum Verification]
    ATOMIC --> FS[(Local File System)]
    MMAP --> FS
    CHECKSUM --> FS
    FS --> BUNDLE1[Project Bundle]
    FS --> BUNDLE2[Plugin Bundle]
    FS --> WSMANIFEST[Workspace Manifest]
```

---

## 22. Settings System

**Component:** Settings System (Infrastructure)
Purpose: Хранить и предоставлять конфигурацию двух областей видимости, определённых Product Bible: Default/Global и Workspace (FR-026, FR-027).
Settings Scope: Default (встроенные значения, неизменяемы кодом конфигурации) < Global (пользовательский, применяется ко всем Workspace) < Workspace (переопределяет Global для конкретного Workspace). Project-уровень настроек не существует — ни один FR Product Bible его не обосновывает; это осознанное ограничение, а не упущение.
Settings Format: Document со схемой ключ-значение, версионированной аналогично остальным Document Storage Layer (переиспользование механизма — Vision Law 17, One source of truth per fact).
Settings Validation: схема валидируется при загрузке; невалидная запись откатывается к Default со структурированным предупреждением через Logging System (RULE-003 — не молчаливый откат).
Settings Migration: миграция версии схемы выполняется той же функцией миграции, что используется Update System (раздел 38) — единый источник логики миграции.
Defaults: зашиты в код Infrastructure, не хранятся как Document (иначе Default сам нуждался бы в Default).

---

## 23. Logging System

**Component:** Logging System (Infrastructure)
Purpose: Структурированное логирование для диагностики и аудита без раскрытия содержимого пользовательских данных.
Log Levels: `trace`, `debug`, `info`, `warn`, `error` — стандартная иерархия; уровень по умолчанию в production-сборке — `info`.
Log Format: структурированный (поле-значение), а не свободный текст — обязательное условие для автоматизированного анализа при поддержке 500 инженерами.
Log Destinations: локальный файл ротации внутри Workspace-независимой системной директории приложения; в Telemetry-режиме (раздел 40) — дополнительно агрегированная, анонимизированная отправка, только при явном opt-in.
Performance: запись лога асинхронна, никогда не выполняется на UI Thread (GOAL-001); буферизация с ограниченным размером очереди, переполнение — drop с счётчиком потерянных записей, не блокировка вызывающего кода.
Privacy: содержимое Data Slice, пути к файлам пользователя за пределами Workspace-относительного пути и любые Permission-защищённые данные Plugin никогда не попадают в лог ни на каком уровне.
Rotation: по размеру файла и по количеству хранимых файлов, оба параметра — часть Settings System (Global scope).

---

## 24. Diagnostics

**Component:** Diagnostics (Infrastructure)
Purpose: Мониторинг здоровья компонентов и предоставление данных для профилирования без выхода за пределы устройства без opt-in.
Health Checks: периодическая проверка отзывчивости каждого Engine (heartbeat через Event Bus), отзывчивости каждого активного Plugin Host Process (раздел 11, таймаут IPC), целостности Storage Layer (контрольные суммы при плановом сканировании).
Performance Profiling: сбор латентности Operation и Execution (метрики раздела 6), доступен локально через Diagnostics-панель UI Layer; не передаётся вовне без Telemetry opt-in.
Memory Profiling: отслеживание текущего объёма памяти, занятой Data Slice, по Engine; используется для применения бюджетов памяти (раздел 25).
Crash Dumps: при падении Main Process или Plugin Host Process формируется локальный дамп, исключающий содержимое Data Slice (только стек вызовов и метаданные) — Privacy-ограничение идентично Logging System.
Self-Healing: обнаруженный зависший Plugin Host Process (не отвечает на heartbeat дольше заданного таймаута) принудительно завершается Plugin Engine и помечается Faulted; Main Process не перезапускается автоматически — решение остаётся за Application Kernel через процедуру раздела 39.

---

## 25. Memory Model

Данные пользователя (Data Slice) владеются исключительно Core Engine; все остальные слои получают потокобезопасную разделяемую иммутабельную ссылку (аналог `Arc<[u8]>`), не копию. Клонирование ссылки — O(1) операция без копирования байтов.

Передача данных между компонентами: между Engine внутри Engine Layer данные передаются по разделяемой ссылке (Arc); между Service Layer и Engine Layer — та же ссылка передаётся выше без изменений; через границу IPC (раздел 11) данные не передаются как разделяемая память — сериализуются в сообщение (Renderer Process получает только необходимый для рендеринга срез, не полный Data Slice, для больших данных — постранично согласно вьюпорту, GOAL-008).

Memory-mapping используется для Data Slice, чей исходный источник — файл на диске, размер которого превышает настраиваемый порог (часть Settings System, Global scope); memory-mapped регион открывается только для чтения — соответствует Constraint-004 (never mutate in place).

Shared references (эквивалент Arc) используются для: Data Slice, Snapshot, зарегистрированных Operation/Viewer descriptor — то есть всего, что иммутабельно после создания.

Unique ownership (move) используется для: mutable staging-состояния Workflow Editor до Command commit (раздел 12, состояние Draft), буфера, собираемого Execution Engine для новой версии Data Slice до её фиксации в Core Engine.

Фрагментация памяти избегается за счёт: (1) неизменяемости большинства данных — нет паттерна частых in-place изменений, вызывающих фрагментацию; (2) memory-mapping больших файлов вместо копирования в кучу; (3) пулов фиксированного размера для часто создаваемых мелких структур (например, `CommandId`, `EventEnvelope`).

Бюджеты памяти: Core Engine — не более настраиваемой доли доступной RAM для кэша Data Slice (Global Settings, по умолчанию не задаётся жёстко в этом документе — конкретное число относится к Technical Specs), с вытеснением по LRU при превышении; каждый Plugin Host Process — фиксированный потолок, заданный уровнем Permission Plugin (более широкий доступ — не более широкий бюджет памяти, эти два измерения независимы); UI Layer — бюджет видеопамяти для рендеринга виртуализирован по видимой области Viewer (GOAL-008).

---

## 26. Thread Model

**Типы потоков:**
- **UI Thread** — ровно один на Renderer Process; выполняет рендеринг и обработку ввода; никогда не выполняет I/O и не вызывает Core/Engine Layer напрямую (только через IPC, раздел 11).
- **Worker Thread Pool** — в Main Process; размер по умолчанию равен числу логических ядер минус один (резерв для I/O и системных потоков), исполняет вызовы Operation Engine, инициированные Execution Engine.
- **I/O Thread Pool** — в Main Process; фиксированный небольшой размер (не связан с числом ядер, ограничен параллелизмом файловой системы), исполняет все обращения к Storage Layer.
- **Plugin Host Thread** — по одному основному потоку на Plugin Host Process, исполняющему WASI-модуль; дополнительный IPC-поток для брокерских вызовов, не блокирующий основной поток исполнения Plugin.

**Распределение задач:** ExecutionService передаёт Node на Worker Thread Pool через очередь задач с учётом топологического порядка (раздел 14); Storage Layer передаёт каждую операцию чтения/записи на I/O Thread Pool и возвращает результат вызывающей стороне асинхронно (раздел 27).

**Потокобезопасность:** обеспечивается PRINCIPLE-004 (Immutable by Default) — большинство данных не требует блокировок, поскольку неизменяемо; единственные мутируемые структуры (Command Log append, Operation Registry запись при регистрации Plugin) защищены единственным примитивом синхронизации на структуру (single-writer, multi-reader).

**Примитивы синхронизации:** атомарные операции для счётчиков и флагов состояния; single-writer/multi-reader блокировка для Command Log и реестров (Operation Registry, Viewer Registry); каналы (channel) для передачи задач и результатов между Worker Thread и координатором Execution Engine — никакого совместного изменяемого состояния через сырые указатели.

**Предотвращение deadlock:** архитектурное правило — ни один поток не удерживает более одной блокировки одновременно; передача данных между потоками — только через владение (move) или разделяемую иммутабельную ссылку (Arc), никогда через блокировку, удерживаемую during межпоточного вызова.

```mermaid
graph TD
    subgraph Renderer["Renderer Process"]
        UIT[UI Thread x1]
    end
    subgraph Main["Main Process"]
        WTP[Worker Thread Pool - N-1 threads]
        IOT[I-O Thread Pool - fixed size]
        COORD[Execution Coordinator Thread]
    end
    subgraph PluginHost["Plugin Host Process"]
        PHT[Plugin Main Thread x1]
        PIT[Plugin IPC Thread x1]
    end

    UIT -- IPC --> COORD
    COORD --> WTP
    COORD --> IOT
    WTP --> IOT
    COORD -- brokered IPC --> PIT
    PIT --> PHT
```

---

## 27. Async Model

Асинхронный runtime — единый кооперативный планировщик с пулом worker-потоков внутри Main Process (конкретная реализующая библиотека — предмет Technical Specs, не этого документа); все Storage Layer и IPC-операции — асинхронные задачи этого runtime.

**Backpressure:** ограниченные очереди на каждой границе (Event Bus — раздел 9, IPC-канал — раздел 11); превышение очереди приводит к применению явно определённой для этой границы политики (блокирующая или drop-oldest), а не к неограниченному росту памяти.

**Таймауты:** каждая асинхронная операция, пересекающая границу процесса (IPC) или устройства (сетевой запрос AI/Marketplace), обязана иметь явный таймаут; операции, не пересекающие границу процесса (внутренние вызовы Engine Layer), таймаута не имеют — их длительность ограничивается кооперативной отменой (раздел 14, Cancellation).

**Cancellation:** единый `CancellationToken`, передаваемый по цепочке вызовов вместе с Execution Context; проверяется на явно определённых границах (перед вызовом каждой Operation, перед каждой I/O операцией) — кооперативная, не принудительная модель (совместима с детерминизмом, GOAL-005).

**Обработка ошибок в асинхронных операциях:** ошибка асинхронной задачи оборачивается в доменный тип соответствующего слоя (раздел 33) и возвращается вызывающей стороне через тот же канал, что и успешный результат (`Result`-подобная модель) — никогда не через панику потока, которая могла бы уронить весь пул.

---

## 28. Data Flow

**Data Ingestion:** пользователь указывает источник (файл, вставка из буфера обмена, вывод другой Operation) → ProjectService создаёт Source Node → Core Engine регистрирует новый Data Slice с заполненными метаданными (Encoding, MIME Type, Source) → History фиксирует происхождение (Provenance начинается здесь).

**Data Processing:** Execution Engine строит план из Workflow → Worker Thread Pool вызывает Operation Engine для каждой Node по топологическому порядку → каждый вызов Operation читает иммутабельный Data Slice и производит новый.

**Data Transformation:** каждая произведённая версия Data Slice дописывается в History текущего Project как звено цепочки Provenance; предыдущая версия остаётся адресуемой.

**Data Visualization:** Viewer Engine получает иммутабельную ссылку на итоговый (или промежуточный, при Breakpoint) Data Slice → ViewerService передаёт срез, необходимый для текущего вьюпорта, через IPC в Renderer Process → UI Thread рендерит.

**Data Export:** Sink Node фиксирует Artifact в Project → ProjectService сериализует затребованный Artifact или весь Project Bundle в открытый формат (FR-007) → Storage Layer записывает атомарно.

```mermaid
graph LR
    A[Ingestion: Source Node] --> B[Core Engine: DataSlice created]
    B --> C[Execution Engine: Operation invocation]
    C --> D[Core Engine: new DataSlice version]
    D --> E{ещё Node в плане?}
    E -- да --> C
    E -- нет --> F[Sink Node: Artifact]
    D --> G[Viewer Engine: projection]
    G --> H[Renderer Process: render]
    F --> I[Project System: Bundle write]
    I --> J[(Storage Layer)]
```

---

## 29. Dependency Graph

```mermaid
graph TD
    UI[UI Layer] --> APP[Application Layer]
    APP --> SVC[Service Layer]
    SVC --> ENG[Engine Layer]
    ENG --> CORE[Core Layer]

    WFS[WorkflowService] --> WFE[Workflow Engine]
    OPS[OperationService] --> OE[Operation Engine]
    EXS[ExecutionService] --> EE[Execution Engine]
    VWS[ViewerService] --> VE[Viewer Engine]
    PLS[PluginService] --> PE[Plugin Engine]
    AIS[AIService] --> AIE[AI Engine]
    MKS[MarketplaceService] --> PE
    PRS[ProjectService] --> CE[Core Engine]
    WSS[WorkspaceService] --> CE

    WFE --> CE
    OE --> CE
    EE --> CE
    VE --> CE
    PE --> CE
    AIE --> CE

    INFRA[Infrastructure] --> CORE

    UI -.forbidden.-x SVC
    UI -.forbidden.-x ENG
    UI -.forbidden.-x CORE
    ENG -.forbidden.-x ENG
```

Граф ацикличен по построению: каждая стрелка направлена от более высокого слоя к более низкому либо от Service к своему Engine, либо от любого слоя к Infrastructure, которая сама зависит не выше Core Layer. Прямые связи между Engine одного уровня (ENG → ENG) запрещены компилятором (пунктирные линии на диаграмме — явно запрещённые направления, оставлены для наглядности, не для использования).

---

## 30. Dependency Injection

Подход: constructor injection на границе каждого слоя — компонент получает зависимости от нижнего слоя как параметры конструктора в виде трейт-объектов (абстракций, PRINCIPLE-002), не создаёт их самостоятельно.

Управление временем жизни: все Engine и Service — singleton в рамках одного запущенного экземпляра Main Process, создаются один раз при Bootstrap (раздел 7) и живут до Shutdown; Plugin Host Process — не singleton, экземпляр на каждый активный Plugin, время жизни управляется Plugin Engine.

Разрешение потенциально циклических зависимостей: если два Engine формально нуждаются в данных друг друга, зависимость разрешается через Event Bus (Engine A публикует событие, Engine B подписан), а не через прямую ссылку — структурно устраняет цикл (GOAL-010).

Тестирование компонентов с зависимостями: каждый компонент конструируется в тесте с тестовым двойником (test double) зависимости нижнего слоя, реализующим тот же трейт — возможно исключительно благодаря Dependency Inversion (PRINCIPLE-002); ни один компонент не создаёт свои зависимости самостоятельно (Service Locator в чистом виде не используется — только явный конструктор поверх Service Registry на уровне Bootstrap).

---

## 31. Module Boundaries

**Module:** Core Engine
Public API: Data Slice API, Storage API, Command Log API (трейты).
Internal: конкретная реализация сериализации, внутренние структуры индексации History.
Dependencies: нет доменных.
Dependents: все шесть Engine, Infrastructure (частично).
Forbidden Access: любой тип из Engine, Service, Application, UI Layer.
Compile-Time Checks: пакетная видимость (Core Layer — отдельный крейт, не зависящий ни от одного крейта верхнего слоя; попытка добавить такую зависимость — ошибка сборки графа крейтов).

**Module:** Plugin Engine
Public API: Plugin API контракт (регистрация, брокеринг вызовов), PluginService интерфейс.
Internal: реализация Sandbox-брокеринга, управление Plugin Host Process.
Dependencies: Core Engine, Infrastructure.
Dependents: OperationService, ViewerService, MarketplaceService, PluginService, AIService (для локального провайдера).
Forbidden Access: файловая система и сеть напрямую в обход Sandbox-политики; внутренняя реализация другого Engine.
Compile-Time Checks: WASI-рантайм линкуется только внутри крейта Plugin Engine; ни один другой крейт не имеет прямой зависимости от WASI-рантайма.

**Module:** Workflow Engine
Public API: WorkflowService контракт.
Internal: алгоритм топологической сортировки, представление Graph в памяти.
Dependencies: Core Engine, Infrastructure.
Dependents: WorkflowService, ExecutionService (через WorkflowService-предоставленный план).
Forbidden Access: Storage Layer напрямую (только через Core Engine Data Slice API), UI-специфичные типы.
Compile-Time Checks: отдельный крейт; UI-типы физически недоступны для импорта (не входят в граф зависимостей крейта).

**Правило (все модули):** всё, что не входит в объявленный Public API модуля, недоступно для импорта другим модулем — обеспечивается видимостью пакета/крейта на этапе компиляции, не соглашением команды.

---

## 32. Package Structure

```
dataforge/
├── core/                    # Core Layer: Data Model, Storage Layer, Core Engine
│   ├── data-model/
│   ├── storage/
│   └── command-log/
├── engines/                 # Engine Layer
│   ├── workflow/
│   ├── operation/
│   ├── execution/
│   ├── viewer/
│   ├── plugin/
│   └── ai/
├── services/                 # Service Layer
│   ├── workflow-service/
│   ├── operation-service/
│   ├── execution-service/
│   ├── viewer-service/
│   ├── plugin-service/
│   ├── ai-service/
│   ├── project-service/
│   ├── workspace-service/
│   └── marketplace-service/
├── app/                       # Application Layer
│   ├── kernel/
│   ├── workspace-manager/
│   └── project-system/
├── infrastructure/            # Infrastructure (cross-cutting)
│   ├── event-bus/
│   ├── command-bus/
│   ├── logging/
│   ├── settings/
│   └── diagnostics/
├── ui/                        # UI Layer (Renderer Process)
│   ├── framework/
│   ├── viewers/
│   ├── workflow-editor/
│   └── panels/
├── plugin-sdk/                 # Публичный SDK для сторонних разработчиков
│   ├── api/
│   └── conformance-tests/
└── common/                     # Общие утилиты без доменной логики (без права на бизнес-логику)
```

---

## 33. Error Handling

**Типы ошибок:**
- `CoreError` (корневой, Core Layer): `ValidationError`, `IntegrityError`, `StorageError`, `NotFoundError`.
- Доменные ошибки Engine Layer (по одной на Engine): `WorkflowError`, `OperationError`, `ExecutionError`, `ViewerError`, `PluginError`, `AIError` — каждая оборачивает `CoreError` при пробросе снизу, добавляя доменный контекст.
- `IoError` — специализация `StorageError` и сетевых ошибок (Marketplace, удалённый AI-провайдер), всегда возникает на границе I/O Thread или сетевого клиента.
- `PluginReportedError` — единственный тип, пересекающий границу Sandbox; Plugin Engine обязан валидировать и очищать это значение (проверка размера, отсутствие попытки внедрить исполняемые данные) до передачи выше — Plugin не может передать произвольные данные под видом ошибки.

**Propagation:** ошибка оборачивается при пересечении каждой границы слоя (Core → Engine → Service → Application); UI Layer никогда не получает `CoreError` напрямую — только структурированное, объясняющее сообщение, сформированное Service Layer (UX-005).

**Логирование:** каждая ошибка уровня `error` логируется Logging System со стеком вызовов внутри слоя её возникновения; ошибка, обёрнутая при пробросе, логируется один раз у источника, не повторно на каждой границе (избежание дублирования, Vision анти-паттерн Duplicate Logic).

**Отображение пользователю:** Service Layer транслирует доменную ошибку в структуру с человекочитаемым объяснением в терминах Data Slice/Workflow пользователя (UX-005), никогда не в виде внутреннего кода без контекста.

**Recovery strategies:** транзиентная `IoError` — повтор с экспоненциальной задержкой, ограниченный числом попыток (раздел 27); `PluginError` — изоляция и перевод конкретного Plugin в Faulted без остановки остальной системы (раздел 16); `ExecutionError` в одной ветви Graph — остановка только этой ветви (раздел 14); `IntegrityError` — не восстанавливается автоматически, требует явного решения пользователя (открыть предыдущий Snapshot или восстановить из резервной копии).

**Ошибки от Plugin:** Plugin сообщает об ошибке через тот же брокерский IPC-канал, что и результат; Plugin Engine обязан оборачивать её в `PluginReportedError` прежде, чем она станет видна OperationService/ViewerService — ни один необработанный тип из WASI-рантайма не пересекает границу Plugin Engine.

---

## 34. Security Architecture

**Модель угроз:** первичный источник риска — вредоносный или скомпрометированный Plugin, пытающийся (a) получить доступ к данным за пределами предоставленного Permission, (b) исчерпать ресурсы хоста (DoS), (c) повлиять на другой Plugin или на Main Process. Вторичный источник — сетевой канал к удалённому AI-провайдеру или Marketplace, потенциально раскрывающий данные пользователя без согласия.

**Изоляция плагинов (Sandboxing):** двухуровневая — ОС-процесс (Plugin Host Process, раздел 11) как первый барьер, WASI linear memory как второй; Permission проверяется на каждом брокерском вызове, а не только при установке (защита от эскалации после первоначального одобрения).

**Изоляция процессов:** Main Process, Renderer Process и каждый Plugin Host Process — раздельные адресные пространства ОС; ни один не имеет прав отладчика (debugger attach) к другому в production-сборке.

**Безопасность файловой системы:** Plugin получает доступ только к конкретным путям, явно перечисленным в его Manifest и одобренным пользователем при установке; Core Engine и Storage Layer обращаются к файловой системе только в пределах Workspace root и системной директории приложения — не к произвольным путям пользовательской файловой системы без явного действия пользователя (например, диалог выбора файла инициирует UI Layer, не Core Layer).

**Безопасность сети:** по умолчанию запрещена для всех компонентов, кроме явно разрешённых (MarketplaceService, удалённый AI-провайдер) и только после explicit opt-in Permission; Plugin без сетевого Permission физически не имеет сетевого системного вызова, доступного в его WASI-рантайме (не программная проверка — отсутствие самой возможности).

**Безопасность памяти:** гарантируется выбором языка реализации Core/Engine/Service/Application Layer (раздел 1, Assumption 2) — отсутствие произвольного доступа к памяти вне границ владения на этапе компиляции.

**Аудит безопасности:** каждый Plugin перед публикацией в Marketplace проходит автоматизированный тест на попытку выхода за пределы декларированных Permission (раздел 36, Testing Architecture) и, для чувствительных категорий Permission, ручной аудит (FR-025).

```mermaid
graph TD
    subgraph Trusted["Доверенная зона — Main Process"]
        CORE[Core Layer]
        ENGINES[Engine Layer]
        SVC[Service Layer]
        APPL[Application Layer]
    end
    subgraph SemiTrusted["Полу-доверенная зона — Renderer Process"]
        UILAYER[UI Layer]
    end
    subgraph Untrusted["Недоверенная зона — Plugin Host Process x N"]
        PLUGIN1[Plugin A]
        PLUGIN2[Plugin B]
    end

    UILAYER -- IPC, без прямого доступа к Core --> APPL
    ENGINES -- брокеруемый вызов, Permission-gated --> Untrusted
    Untrusted -. запрещено .-x UILAYER
    PLUGIN1 -. запрещено .-x PLUGIN2
```

---

## 35. Performance Architecture

**Latency budgets:** отдельная Operation над данными типового объёма — < 50ms (NFR-001); UI Thread кадр — < 16ms (GOAL-001); IPC-запрос Renderer → Main Process — таймаут 5s как верхняя граница, целевая p95-латентность значительно ниже (конкретное число — Technical Specs).

**Memory budgets:** см. раздел 25 — LRU-вытеснение кэша Data Slice в Core Engine, фиксированный потолок на Plugin Host Process.

**Стратегии кэширования:** Core Engine кэширует вычисленный Data Slice по ключу (Node + входная версия Data Slice) — повторное выполнение той же Operation над той же версией входа возвращает кэш без повторного вызова (безопасно только благодаря детерминизму, GOAL-005).

**Ленивая загрузка:** pull-модель Workflow Engine (раздел 12) — вычисляется только минимальное поддерево, необходимое запрошенному Sink Node или Breakpoint.

**Виртуализация для больших данных:** Viewer Engine запрашивает у Core Engine только диапазон байт, видимый в текущем вьюпорте (плюс буфер прокрутки), не весь Data Slice (GOAL-008); Structured Data Viewer разворачивает узлы дерева лениво, по требованию пользователя.

**Профилирование и бенчмаркинг:** Diagnostics (раздел 24) собирает латентность каждой Operation и Execution непрерывно в фоне с пренебрежимо малым оверхедом (< 1% по бюджету, конкретная цифра — Technical Specs).

**Регрессионное тестирование производительности:** раздел 36 — выделенный уровень тестирования, блокирующий релиз при регрессии latency budget сверх установленного порога.

---

## 36. Testing Architecture

**Уровни тестирования:**
- **Unit** — каждый Engine и Service тестируется в изоляции с тестовыми двойниками нижнего слоя (раздел 30); каждая Core Operation обязана иметь Golden-Output Test (NFR-006).
- **Integration** — Service + Engine + реальный Storage Layer поверх временной директории, без мока файловой системы.
- **E2E** — полный Bootstrap Application Kernel, симуляция последовательности пользовательских Command через тестовый IPC-клиент, проверка итогового состояния Workflow/Viewer без реального рендеринга.
- **Performance** — регрессионные бенчмарки в CI, сравнение с зафиксированным базовым латентностным профилем; регрессия сверх порога — блокирующая ошибка сборки.
- **Security** — автоматизированная батарея попыток выхода Plugin за пределы Sandbox (нарушение Permission, попытка доступа к памяти другого Plugin, попытка прямого сетевого/файлового системного вызова) — обязательное условие прохождения Marketplace-аудита (FR-025).

**Тестирование Plugin:** Plugin SDK поставляется с локальным conformance test harness, воспроизводящим тот же набор security-тестов, что и Marketplace-аудит — автор Plugin обнаруживает нарушение до публикации, а не после отклонения.

**Тестирование UI:** логика состояния Workflow Editor и Viewer тестируется независимо от рендеринга (чистые функции трансформации состояния); визуальная регрессия — отдельный, некритичный для merge набор тестов.

**Тестирование производительности:** см. Performance выше — интегрировано в CI, не отдельный ручной процесс.

**Тестирование безопасности:** см. Security выше.

**CI/CD интеграция:** каждый merge запускает Unit + Integration + Golden-Output + проверку ацикличности Dependency Graph (раздел 29) + проверку границ модулей на этапе компиляции (раздел 31); Performance и полная Security-батарея запускаются по расписанию и обязательны перед релизом, не перед каждым merge (стоимость времени выполнения).

---

## 37. Extension Architecture

**Точки расширения (Extension Points):** новая Operation (регистрация в Operation Engine), новый Viewer (регистрация в Viewer Engine), новый Data Type (регистрация типа исключительно через Plugin, Product Bible §12), новый тип Node для Workflow Editor (регистрация в Workflow Engine), новый AI-провайдер (регистрация в AI Engine как локальный Plugin-провайдер или удалённая конфигурация).

**Plugin SDK:** предоставляет типизированный read-only доступ к Data Slice, API регистрации Operation/Viewer/Data Type/Node-type, API запроса Permission-gated возможности через брокер Plugin Engine; не предоставляет прямого доступа ни к одному внутреннему типу Core Layer, Engine Layer или Service Layer — только к стабильному, версионированному подмножеству, определённому SDK-контрактом.

**Версионирование Plugin API:** семантическое версионирование (semver); ломающее изменение — только с мажорной версией SDK.

**Обратная совместимость:** Plugin Engine поддерживает текущую и одну предыдущую мажорную версию SDK одновременно (окно депрекации, соответствующее Product Bible Lifecycle Stage Deprecated).

**Депрекация API:** элемент SDK, помеченный Deprecated, продолжает функционировать в течение окна поддержки с предупреждением, выдаваемым автору Plugin при загрузке (не пользователю приложения).

**Marketplace интеграция:** публикация запускает автоматизированный conformance + security аудит (раздел 36); только прошедший аудит Plugin становится видимым в каталоге MarketplaceService.

---

## 38. Update System

**Обновление Core:** заменяет бинарные файлы Main Process и Renderer Process целиком между запусками (не hot-reload во время работы); проверяется криптографическая подпись пакета обновления перед применением.

**Обновление Plugin:** независимо от обновления Core; каждое обновление Plugin повторно проходит Marketplace-аудит (раздел 37) — обновлённая версия не наследует доверие предыдущей версии автоматически (RISK-009, Bible).

**Миграция данных при обновлении:** каждый Document несёт номер версии схемы; при открытии Document с более старой версией схемы Storage Layer вызывает цепочку функций миграции до текущей версии — тот же единственный механизм миграции, что использует Settings System (раздел 22, Vision Law 17).

**Откат обновлений:** откат Core возможен только если ни один Document не был мигрирован на схему, недоступную предыдущей версии (миграция необратима по определению версии схемы); если необратимая миграция уже произошла, откат блокируется с явным предложением экспортировать данные перед продолжением (GOAL-007 обеспечивает такой путь).

**Проверка целостности обновлений:** обязательная проверка криптографической подписи для Core-обновления и для каждого Plugin-пакета перед установкой или обновлением — идентичный механизм для обеих категорий (переиспользование, не дублирование логики).

---

## 39. Crash Recovery

**Обнаружение сбоя:** Application Kernel обнаруживает крах Main Process при следующем запуске по признаку незавершённого предыдущего Shutdown (отсутствие маркера штатного завершения в Workspace State); крах Plugin Host Process обнаруживается Diagnostics через отсутствие heartbeat (раздел 24) во время текущей сессии.

**Сохранение состояния до сбоя:** каждая Command атомарно дописывается в Command Log (write-ahead) до применения к in-memory состоянию и до подтверждения UI (раздел 10) — на момент сбоя Command Log содержит все фактически завершённые пользовательские действия.

**Восстановление состояния после сбоя:** Application Kernel загружает последний зафиксированный Snapshot и последовательно применяет записи Command Log после этого Snapshot — детерминированное воспроизведение (GOAL-005 применяется и здесь: воспроизведение Command Log обязано давать идентичный результат).

**Восстановление несохранённых данных:** данные, не зафиксированные как Command (например, промежуточное состояние перетаскивания Node в Workflow Editor, ещё не отпущенное пользователем), не восстанавливаются — это осознанная граница восстановления (Zero hidden state: не существует скрытого "почти зафиксированного" состояния).

**Информирование пользователя:** при следующем открытии Workspace после обнаруженного сбоя Application Kernel показывает через UI Layer сводку восстановленных Command и точку, с которой восстановлено состояние, прежде чем пользователь продолжит работу (UX-005 — объяснение в терминах данных пользователя).

---

## 40. Telemetry Architecture

**Что собирается (только с явного согласия):** агрегированные, неидентифицирующие метрики использования функций (счётчики вызовов категорий Operation, частота использования типов Viewer), агрегированная частота и категория сбоев (без содержимого дампа).

**Что НЕ собирается никогда:** содержимое любого Data Slice, пути к файлам пользователя, содержимое Workflow, содержимое Project, любые данные, к которым Plugin получил доступ, IP-адрес как идентификатор пользователя.

**Анонимизация:** локальная агрегация на устройстве до передачи; ротация случайного сессионного идентификатора, используемого только для дедупликации в пределах одного окна согласия, не для долгосрочного связывания сессий.

**Контроль пользователя:** переключатель opt-in в Settings System (Global scope), выключение вступает в силу немедленно и ретроактивно останавливает накопление данных; интерфейс отображает точный payload, который будет отправлен, до отправки (совпадает по духу с требованием AI Engine к прозрачности, раздел 17).

**Передача и хранение:** передача только по зашифрованному каналу, только пока Telemetry включена; хранение — ограниченный, раскрываемый пользователю срок (конкретное число дней — предмет политики/Technical Specs, не архитектуры).

---

## 41. Configuration System

Реализуется как часть Settings System (раздел 22) — отдельного архитектурного компонента "Configuration System" не существует, чтобы не дублировать логику хранения, валидации и миграции конфигурации (Vision Law 17, One source of truth per fact). Все обязательные вопросы данного раздела покрыты разделом 22:

- Уровни конфигурации и приоритеты — раздел 22, Settings Scope.
- Формат конфигурации — раздел 22, Settings Format.
- Валидация конфигурации — раздел 22, Settings Validation.
- Миграция конфигурации — раздел 22, Settings Migration (переиспользует раздел 38).

---

## 42. All Core Entities

**Entity:** Workspace
Owner: Workspace Manager (Application Layer) | Lifecycle: создаётся при первом запуске или явном действии "New Workspace", уничтожается только явным удалением | Storage: `.dataforge/workspace.manifest` Document | Relations: содержит 0..N Project | Serialization: Document | Thread Safety: single-writer (Workspace Manager), immutable snapshot для чтения.

**Entity:** Project
Owner: Project System (Application Layer) | Lifecycle: создаётся внутри Workspace, открывается/закрывается независимо | Storage: Bundle-директория | Relations: принадлежит 1 Workspace; содержит 0..N Workflow, Artifact, Annotation; имеет цепочку Snapshot | Serialization: Bundle из Document | Thread Safety: single-writer на Project, конкурентное чтение через Snapshot.

**Entity:** Workflow
Owner: Workflow Engine (Engine Layer) | Lifecycle: создаётся в Project, версионируется по Snapshot, удаляется явно | Storage: Document в Project Bundle | Relations: принадлежит 1 Project; содержит 1 Graph; может происходить от 1 Template | Serialization: версионированный Document | Thread Safety: mutable staging (single-owner UI-сессия) до Commit, далее immutable Arc.

**Entity:** Graph
Owner: Workflow Engine | Lifecycle: существует только как часть Workflow | Storage: встроен в Workflow Document | Relations: состоит из Node и Edge | Serialization: встроенная структура | Thread Safety: immutable после Commit, разделяемая ссылка.

**Entity:** Node
Owner: Workflow Engine | Lifecycle: создаётся/удаляется через Command редактирования Workflow | Storage: встроен в Graph | Relations: принадлежит 1 Graph; ссылается на 1 Operation или вложенный Workflow (Sub-Workflow Node); имеет 1..N Port | Serialization: встроенная | Thread Safety: immutable после Commit.

**Entity:** Edge
Owner: Workflow Engine | Lifecycle: создаётся/удаляется вместе с Workflow | Storage: встроен в Graph | Relations: соединяет ровно 2 Port двух Node | Serialization: встроенная | Thread Safety: immutable после Commit.

**Entity:** Port
Owner: Workflow Engine | Lifecycle: привязан к жизненному циклу владеющей Node | Storage: встроен в Node | Relations: принадлежит 1 Node; типизирован 1 Data Type | Serialization: встроенная | Thread Safety: immutable после Commit.

**Entity:** Operation
Owner: Operation Engine | Lifecycle: регистрируется при загрузке Core или Plugin, снимается с регистрации при выгрузке Plugin | Storage: Operation Registry (in-memory + кэш метаданных Document) | Relations: ссылается на неё N Node | Serialization: метаданные — Document; реализация — код | Thread Safety: реестр — reader-writer lock; сама Operation stateless, безопасна для конкурентного вызова.

**Entity:** Pipeline
Owner: Workflow Engine | Lifecycle: производная проекция, не хранится отдельно | Storage: не хранится — вычисляется из Graph | Relations: 1-к-1 опциональная проекция линейного Workflow | Serialization: N/A | Thread Safety: immutable производная.

**Entity:** Artifact
Owner: Project System | Lifecycle: создаётся Sink Node при завершении Execution, immutable, удаляется явно | Storage: Document в Project Bundle, опционально внешний memory-mapped файл | Relations: принадлежит 1 Project; произведён 1 Execution | Serialization: Document + внешняя ссылка | Thread Safety: immutable, разделяемая ссылка.

**Entity:** Session
Owner: Workspace Manager | Lifecycle: от открытия до закрытия Workspace, ровно одна активная на открытый Workspace | Storage: in-memory + периодический чекпоинт Document | Relations: принадлежит 1 Workspace; ссылается на открытые Project и активные Viewer | Serialization: Workspace State Document | Thread Safety: single-writer, read-shared snapshot.

**Entity:** Execution
Owner: Execution Engine | Lifecycle: от запуска Workflow до завершения/отмены/ошибки, сохраняется в History после завершения | Storage: запись в History Project | Relations: принадлежит 1 Project; выполняет 1 Snapshot Workflow; производит 0..N Artifact | Serialization: Document записи Execution | Thread Safety: мутируется только владеющим Worker-координатором, читается через atomic snapshot статуса.

**Entity:** History
Owner: Core Engine | Lifecycle: append-only на весь срок жизни Project | Storage: append-only Document(ы) в Project Bundle | Relations: принадлежит 1 Project; состоит из записей Execution и Command Log | Serialization: структурированный append-only лог | Thread Safety: single-writer, lock-free конкурентные читатели через snapshot isolation.

**Entity:** Snapshot
Owner: Core Engine | Lifecycle: создаётся при фиксации изменения, вечно immutable после создания | Storage: content-addressed Document в Project Bundle | Relations: Project и Workflow ведут цепочку Snapshot, каждый ссылается на родителя | Serialization: content-addressed Document | Thread Safety: полностью immutable, безопасен для разделяемого доступа отовсюду.

**Entity:** Inspector
Owner: Viewer Engine (проекция для UI) | Lifecycle: привязан к текущему выделению, не персистентен за пределами Session | Storage: не персистентен (опционально — последнее выделение в Workspace State) | Relations: отображает метаданные 1 выбранной сущности | Serialization: N/A | Thread Safety: владеет исключительно UI Thread.

**Entity:** Context (Execution Context)
Owner: Execution Engine | Lifecycle: создаётся в начале Execution, встраивается в её запись по завершении | Storage: встроен в Execution Document | Relations: принадлежит 1 Execution | Serialization: встроенные метаданные | Thread Safety: immutable на протяжении жизни Execution.

**Entity:** Document
Owner: Storage Layer (Core Layer) | Lifecycle: создаётся при персистентности любой вышестоящей сущности, immutable после записи | Storage: сам является хранимым примитивом (файл/blob в Bundle) | Relations: обслуживает ровно одну персистентную сущность | Serialization: сам является сериализацией | Thread Safety: immutable после коммита, конкурентное чтение безопасно.

**Entity:** Plugin
Owner: Plugin Engine | Lifecycle: installed → enabled → running → disabled → uninstalled | Storage: Plugin Bundle в отдельной директории вне Project | Relations: регистрирует 0..N Operation и 0..N Viewer; декларирует 0..N Permission | Serialization: Bundle (Manifest + код) | Thread Safety: изолирован в собственном Plugin Host Process, без разделяемой памяти с чем-либо ещё.

**Entity:** Viewer
Owner: Viewer Engine | Lifecycle: instantiate при открытии представления, destroy при закрытии | Storage: тип регистрируется персистентно, экземпляр — транзиентное UI-состояние | Relations: проецирует ровно 1 Data Slice единовременно | Serialization: метаданные типа — Document; экземпляр не сериализуется | Thread Safety: экземпляр владеется UI Thread, читает Data Slice через Arc.

**Entity:** Recipe
Owner: Operations Library (Operation Engine) | Lifecycle: создаётся сохранением конфигурации Operation, immutable после сохранения | Storage: Document, область видимости Workspace или Global | Relations: оборачивает 1 Operation (или короткую Pipeline) с фиксированными параметрами | Serialization: Document | Thread Safety: immutable, разделяемая ссылка.

**Entity:** Template
Owner: Workflow Engine | Lifecycle: создаётся сохранением Workflow как параметризуемого, версионируется как Workflow | Storage: Document, область видимости Workspace или Global | Relations: происходит от 1 Workflow; инстанцируется в 0..N новых Workflow | Serialization: Document | Thread Safety: immutable, разделяемая ссылка; инстанцирование создаёт независимую mutable staging-копию.

**Entity:** Macro
Owner: UI Layer (запись на уровне Application Kernel) | Lifecycle: записывается из последовательности Command, воспроизводится как пакет Command | Storage: Document, область видимости Workspace или Global | Relations: состоит из упорядоченной последовательности ссылок на Command | Serialization: Document | Thread Safety: immutable после сохранения; воспроизведение проходит через тот же single-writer Command Bus.

```mermaid
erDiagram
    WORKSPACE ||--o{ PROJECT : contains
    PROJECT ||--o{ WORKFLOW : contains
    PROJECT ||--o{ ARTIFACT : contains
    PROJECT ||--o{ SNAPSHOT : "versioned by"
    PROJECT ||--|| HISTORY : has
    PROJECT ||--o{ EXECUTION : records
    WORKFLOW ||--|| GRAPH : "is composed of"
    GRAPH ||--o{ NODE : contains
    GRAPH ||--o{ EDGE : contains
    NODE ||--o{ PORT : has
    EDGE }o--|| PORT : connects
    NODE }o--|| OPERATION : references
    OPERATION ||--o{ RECIPE : "configured as"
    WORKFLOW ||--o| TEMPLATE : "derived from"
    EXECUTION ||--|| CONTEXT : "runs with"
    EXECUTION ||--o{ ARTIFACT : produces
    EXECUTION }o--|| SNAPSHOT : "runs against"
    WORKSPACE ||--|| SESSION : "has active"
    SESSION }o--o{ PROJECT : references
    SESSION }o--o{ VIEWER : "displays via"
    VIEWER }o--|| DOCUMENT : "type registered as"
    PLUGIN ||--o{ OPERATION : registers
    PLUGIN ||--o{ VIEWER : registers
    INSPECTOR }o--|| NODE : inspects
    MACRO }o--o{ NODE : "not directly - references Commands"
```

---

## 43. Lifecycle Diagrams

**1. Application Lifecycle** — см. раздел 7.

**2. Workspace Lifecycle**
```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Opening: пользователь открывает Workspace
    Opening --> Restoring: Workspace Manager восстанавливает Session
    Restoring --> Open: восстановление завершено
    Open --> Checkpointing: периодический чекпоинт
    Checkpointing --> Open
    Open --> Closing: пользователь закрывает Workspace
    Closing --> Closed: Session сохранена
    Closed --> [*]
```

**3. Project Lifecycle**
```mermaid
stateDiagram-v2
    [*] --> Created: New Project внутри Workspace
    Created --> Open
    Open --> Modified: изменение Workflow/Artifact/Annotation
    Modified --> Snapshotted: явное сохранение (Command commit)
    Snapshotted --> Open
    Open --> Closed: пользователь закрывает Project
    Closed --> Open: повторное открытие
    Closed --> Exported: экспорт Bundle
    Closed --> Deleted: явное удаление
    Deleted --> [*]
```

**4. Workflow Lifecycle** — см. раздел 12.

**5. Plugin Lifecycle** — см. раздел 16.

**6. Execution Lifecycle**
```mermaid
stateDiagram-v2
    [*] --> Planned: ExecutionService строит план
    Planned --> Running: Execution Engine начал выполнение
    Running --> Paused: достигнут Breakpoint
    Paused --> Running: пользователь продолжает
    Running --> Completed: все Node выполнены успешно
    Running --> Failed: ошибка в одной из ветвей
    Running --> Cancelled: получен CancellationToken
    Completed --> [*]
    Failed --> [*]
    Cancelled --> [*]
```

**7. Data Lifecycle**
```mermaid
stateDiagram-v2
    [*] --> Ingested: Source Node создаёт DataSlice
    Ingested --> Derived: Operation производит новую версию
    Derived --> Derived: следующая Operation в цепочке
    Derived --> Materialized: Sink Node фиксирует как Artifact
    Materialized --> Exported: ProjectService экспортирует
    Ingested --> Archived: версия остаётся в History при создании новой
    Derived --> Archived
    Archived --> [*]: доступна через Provenance до удаления Project
```

---

## 44. Ownership Model

**Memory Ownership:** Core Engine — единственный владелец канонической памяти каждого Data Slice; все остальные компоненты держат разделяемую иммутабельную ссылку (раздел 25). Передача владения (move) применяется только к mutable staging-структурам с единственным логическим владельцем (Draft Workflow до Commit, буфер новой версии Data Slice до фиксации).

**Thread Ownership:** UI Thread владеет всем UI-специфичным транзиентным состоянием (Inspector-выделение, текущий viewport); Worker Thread владеет исполнением ровно одной Operation единовременно (без разделения между потоками во время исполнения); I/O Thread владеет конкретной операцией чтения/записи Document до её завершения.

**Resource Ownership:** файловый дескриптор Document открывается и закрывается исключительно Storage Layer — ни один вышестоящий слой не держит сырой дескриптор; сетевое соединение (Marketplace, удалённый AI-провайдер) открывается и закрывается исключительно соответствующим Service (MarketplaceService, AIService) — не делится между запросами дольше одного вызова, если это не оправдано явным пулом соединений внутри того же Service.

**Plugin Ownership:** Plugin Host Process порождается и завершается исключительно Plugin Engine; ни Application Layer, ни UI Layer не имеют прямого дескриптора процесса.

**State Ownership:** глобальное состояние приложения не существует как единая структура — каждый Engine владеет собственным срезом состояния (Workflow Engine — Graph, Execution Engine — статус Execution, и т.д.); Application Kernel не хранит состояние домена, только координирует порядок доступа к нему при Bootstrap/Shutdown.

**Правило:** каждый ресурс имеет ровно одного владельца в любой момент времени; передача владения — явный вызов (move-семантика Rust на уровне Core/Engine/Service/Application Layer), никогда — неявное совместное владение через сырой указатель.

---

## 45. Architecture Constraints

**CONSTRAINT-001:** Core Layer никогда не зависит от UI Layer. Type: Compile-time | Enforcement: отдельный крейт без зависимости от UI-крейтов | Violation Consequence: ошибка сборки | Traces to: Constraint-005 (Bible), GOAL-006.

**CONSTRAINT-002:** Core Layer никогда не импортирует UI-фреймворк. Type: Compile-time | Enforcement: граф зависимостей крейтов в CI | Violation Consequence: ошибка сборки | Traces to: §18 Vision Platform Vision.

**CONSTRAINT-003:** UI Layer никогда не обращается к файловой системе напрямую. Type: Compile-time + Process | Enforcement: UI Layer исполняется в Renderer Process без прав файловой системы; единственный канал — IPC | Violation Consequence: системный вызов недоступен на уровне ОС-процесса | Traces to: §23 Vision Security Vision.

**CONSTRAINT-004:** Plugin никогда не имеет прямого доступа к файловой системе. Type: Runtime + Process | Enforcement: WASI-политика Plugin Host Process, default-deny | Violation Consequence: системный вызов отклонён рантаймом | Traces to: Constraint-002 (Bible), FR-020.

**CONSTRAINT-005:** Plugin никогда не зависит от другого Plugin. Type: Process | Enforcement: раздельные Plugin Host Process без общей памяти или общего IPC-канала между Plugin | Violation Consequence: вызов между Plugin физически невозможен (нет канала) | Traces to: RISK-007 (Bible).

**CONSTRAINT-006:** Workflow является независимой сущностью, не требующей открытого UI для существования. Type: Runtime | Enforcement: Workflow Engine оперирует Workflow независимо от наличия Renderer Process (например, при headless Execution) | Violation Consequence: Workflow, привязанный к UI-состоянию, не сериализуется корректно | Traces to: §21 Vision Workflow Vision.

**CONSTRAINT-007:** Operation обязана быть детерминированной. Type: Runtime (проверяется тестом) | Enforcement: обязательный Golden-Output Test при регистрации | Violation Consequence: регистрация отклоняется CI/аудитом | Traces to: FR-001, NFR-006.

**CONSTRAINT-008:** Состояние приложения всегда воспроизводимо из Snapshot + Command Log. Type: Runtime | Enforcement: раздел 39, Crash Recovery | Violation Consequence: невозможность восстановления после сбоя | Traces to: NFR-005, GOAL-004.

**CONSTRAINT-009:** Все Command логируются. Type: Runtime | Enforcement: Command Bus не имеет пути применения Command в обход записи в Command Log | Violation Consequence: нарушение FR-003 | Traces to: FR-003, ARCH-INVARIANT-006.

**CONSTRAINT-010:** Все изменения данных воспроизводимы через Command Log. Type: Runtime | Enforcement: раздел 10, 39 | Violation Consequence: нарушение GOAL-004 | Traces to: Law 2 (Vision).

**CONSTRAINT-011:** Все ошибки имеют тип; необработанное исключение/паника не пересекает границу слоя. Type: Compile-time + Runtime | Enforcement: `Result`-модель на границе каждого публичного API слоя (раздел 33) | Violation Consequence: паника изолируется на уровне владеющего потока/процесса, не приводит к неопределённому состоянию выше | Traces to: PRINCIPLE-005.

**CONSTRAINT-012:** Viewer Engine не знает о существовании Plugin Engine напрямую. Type: Compile-time | Enforcement: Viewer Engine взаимодействует с расширениями только через общий Extension Point реестра, без импорта типов Plugin Engine | Violation Consequence: ошибка сборки | Traces to: PRINCIPLE-001, раздел 15.

**CONSTRAINT-013:** Plugin Engine не знает о конкретной реализации Core. Type: Compile-time | Enforcement: Plugin Engine зависит от Core Layer только через трейт-абстракции (Data Slice API), не от конкретных структур | Violation Consequence: ошибка сборки при попытке импорта внутреннего типа | Traces to: PRINCIPLE-002.

**CONSTRAINT-014:** Зависимости между слоями — только сверху вниз, за исключением Infrastructure (PRINCIPLE-008). Type: Compile-time | Enforcement: раздел 5, 29 | Violation Consequence: ошибка сборки графа крейтов | Traces to: GOAL-010.

**CONSTRAINT-015:** Никаких циклических зависимостей между модулями. Type: Compile-time | Enforcement: автоматизированная проверка ацикличности в CI | Violation Consequence: блокировка merge | Traces to: INVARIANT-012 (Bible), RISK-012.

**CONSTRAINT-016:** Каждый Plugin исполняется в собственном ОС-процессе. Type: Process | Enforcement: Plugin Engine порождает Plugin Host Process на каждую установку/активацию | Violation Consequence: архитектурное нарушение изоляции | Traces to: Assumption 8 (этот документ), RISK-007.

**CONSTRAINT-017:** UI Thread не выполняет I/O. Type: Runtime | Enforcement: Storage Layer доступен UI Layer только асинхронно через IPC, никогда синхронным вызовом | Violation Consequence: превышение 16ms кадрового бюджета | Traces to: GOAL-001.

**CONSTRAINT-018:** AI Engine не вызывает Command Bus напрямую. Type: Compile-time | Enforcement: AI Engine не имеет зависимости на тип `Command` — только на канал предложений, читаемый AIService | Violation Consequence: ошибка сборки | Traces to: GOAL-009, Constraint-007 (Bible).

**CONSTRAINT-019:** Ни один Document не перезаписывается in-place. Type: Runtime | Enforcement: Storage Layer — только write-to-temp-then-rename, никогда прямая перезапись существующего файла | Violation Consequence: риск повреждения при сбое посреди записи | Traces to: Law 1 (Vision), GOAL-004.

**CONSTRAINT-020:** Инфраструктурные компоненты (Event Bus, Command Bus, Logging, Settings, Diagnostics) не зависят ни от одного домен-слоя. Type: Compile-time | Enforcement: раздел 8/PRINCIPLE-008 | Violation Consequence: циклическая зависимость | Traces to: GOAL-010, PRINCIPLE-008.

---

## 46. Architecture Invariants

ARCH-INVARIANT-001: Core Layer никогда не импортирует код, зависящий от UI-фреймворка.
ARCH-INVARIANT-002: Plugin никогда не имеет доступа к памяти другого Plugin.
ARCH-INVARIANT-003: Execution Engine гарантирует идентичность результатов для одинаковых входных данных.
ARCH-INVARIANT-004: Никакая операция не может заблокировать UI Thread дольше чем на 16ms.
ARCH-INVARIANT-005: Данные пользователя никогда не покидают устройство без явного действия пользователя.
ARCH-INVARIANT-006: Каждая Command проходит через Command Bus и имеет уникальный идентификатор.
ARCH-INVARIANT-007: Состояние приложения всегда может быть восстановлено из Command Log.
ARCH-INVARIANT-008: Ни один модуль не может обойти Security Boundary.
ARCH-INVARIANT-009: Граф зависимостей между модулями всегда ацикличен.
ARCH-INVARIANT-010: Любое изменение архитектуры требует обновления этого документа.
ARCH-INVARIANT-011: Infrastructure (Event Bus, Command Bus, Logging, Settings, Diagnostics) никогда не зависит от Engine, Service, Application или UI Layer.
ARCH-INVARIANT-012: Ни один архитектурный компонент не существует без трассируемости к Functional Requirement Product Bible или явному принципу Vision.

**Требование:** инварианты архитектуры не могут быть изменены, удалены или ослаблены без пересмотра `00_VISION.md` и `01_PRODUCT_BIBLE.md`. Архитектурное изменение, нарушающее любой инвариант, отклоняется независимо от инженерной целесообразности в моменте.

---

## 47. Future Evolution

**Новые модули:** любой новый Engine допускается только при выполнении Evolution Rules Vision (невозможность реализовать Plugin, польза для большинства, отсутствие усложнения, отсутствие деградации производительности, соответствие Product Laws, совместимость с будущим) — процедура идентична добавлению нового Core Module в Product Bible, архитектура не вводит собственного, отдельного порога.

**Новые Viewer:** добавляются исключительно через Extension Point Viewer Engine (раздел 15, 37); Viewer Engine не требует изменения при добавлении нового Viewer-типа, поскольку реестр типизирован по Data Type, а не по перечислению.

**Новые типы данных:** регистрируются исключительно через Plugin (Product Bible §12); Core Layer Data Model не перечисляет специализированные типы явно — хранит их как расширяемый реестр, инициализируемый Core-типами и дополняемый Plugin без изменения кода Core Engine.

**Новые категории Plugin:** любая новая категория (например, будущий AI-провайдер нового класса) реализуется как разновидность существующего контракта Plugin API — Plugin Engine не требует изменения кода для новой категории, только новой декларации Permission-профиля, если категория требует нового класса возможностей.

**Что остаётся неизменным при любой эволюции:** пять слоёв и направление их зависимостей (раздел 5), Infrastructure-исключение (PRINCIPLE-008), двухуровневая изоляция Plugin (раздел 34), правило единственного владельца ресурса (раздел 44), все 12 ARCH-INVARIANT (раздел 46) — эти элементы формируют неизменяемое ядро архитектуры, эквивалентное по устойчивости Document Invariants Product Bible.

---

# OUTPUT QUALITY GATES — Проверка

1. **Полнота сущностей:** все 22 сущности раздела 42 описаны по полному шаблону (Owner/Lifecycle/Storage/Relations/Serialization/Thread Safety). ✅
2. **Полнота диаграмм:** все 12 диаграмм из Diagrams Index присутствуют — Component (раздел 4), Package (раздел 32), Dependency Graph (раздел 29), Sequence: Workflow Execution (раздел 14), Data Flow (раздел 28), Module Boundary (раздел 34, диаграмма Security Boundary покрывает границы модулей на уровне процессов; табличные границы — раздел 31), ER Diagram (раздел 42), Lifecycle Diagrams x7 (раздел 43 + разделы 7, 12, 16), Thread Model (раздел 26), Security Boundary (раздел 34), Plugin Lifecycle (раздел 16), Storage Layer (раздел 21). ✅
3. **Полнота жизненных циклов:** Application, Workspace, Project, Workflow, Plugin, Execution, Data — все семь описаны и снабжены диаграммами. ✅
4. **Полнота модулей:** все компоненты High-Level Architecture (раздел 4) описаны в разделах 6–24. ✅
5. **Полнота ограничений:** 20 CONSTRAINT сформулированы (раздел 45), список обязательных 15 расширен, не сокращён. ✅
6. **Полнота инвариантов:** 12 ARCH-INVARIANT сформулированы (раздел 46), обязательные 10 расширены. ✅
7. **Трассируемость:** каждый GOAL, PRINCIPLE, CONSTRAINT ссылается на FR/NFR/Constraint/Law Product Bible или Vision. ✅
8. **Непротиворечивость Vision:** ни одно решение не нарушает Law 1–18 или Приложения A–D Vision. ✅
9. **Непротиворечивость Product Bible:** ни один компонент не введён без трассируемости к FR-001…FR-027; External Tool Engine явно признан несуществующим при отсутствии обоснования (раздел 18). ✅
10. **Отсутствие циклов:** Dependency Graph (раздел 29) ацикличен по построению; Infrastructure — единственное явное, обоснованное исключение (PRINCIPLE-008). ✅
11. **Выполнимость:** каждый Engine и Service описан с Purpose/Responsibility/Key Entities/интерфейсами, достаточными для начала реализации без уточняющих вопросов. ✅
12. **SDK-готовность:** раздел 37 определяет Extension Points, контракт Plugin SDK, версионирование и Marketplace-интеграцию. ✅
13. **Engine-готовность:** разделы 6, 12–17 дают полное определение Core Engine, Workflow Engine и Viewer System (Viewer Engine), достаточное для независимой командной реализации. ✅
14. **Инварианты сохранены:** содержимое разделов 0–45 не нарушает ни один ARCH-INVARIANT раздела 46. ✅

Документ готов.
