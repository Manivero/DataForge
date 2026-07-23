# DataForge — Workflow Engine

**Документ:** `docs/07_WORKFLOW_ENGINE.md`
**Статус:** Исчерпывающее определение Workflow Engine — души DataForge.
**Подчинение:** Полностью подчинён `docs/00_VISION.md`, `docs/01_PRODUCT_BIBLE.md`, `docs/02_ARCHITECTURE.md`, `docs/03_UI_UX_GUIDE.md`, `docs/04_DESIGN_SYSTEM.md`, `docs/05_CORE_ENGINE.md`, `docs/06_OPERATION_ENGINE.md`. Workflow Engine — часть Core, подчиняется всем CORE-LAW и OP-LAW.
**Не описывает:** отображение Workflow в UI, выполнение отдельной операции (Operation Engine), загрузку плагинов (Plugin Engine).

---

## 0. Workflow Engine Glossary

| Term | Definition |
|---|---|
| Workflow | Декларативное описание графа обработки данных; первоклассный документ |
| Graph | Ориентированный ациклический граф (DAG) узлов и соединений |
| Node | Узел графа: атомарная единица обработки данных |
| Edge | Направленное соединение между выходным портом одного узла и входным портом другого |
| Port | Типизированная точка подключения на узле (входная или выходная) |
| Subgraph | Workflow, вложенный в узел другого Workflow |
| Pipeline | Линейная последовательность узлов (частный случай графа) |
| Execution Plan | Оптимизированный план выполнения, полученный из графа |
| Topological Sort | Линейное упорядочивание узлов, сохраняющее все зависимости |
| Dirty Node | Узел, требующий пересчёта |
| Incremental Execution | Пересчёт только dirty-узлов |
| Lazy Evaluation | Выполнение узла только при запросе его выходных данных |
| Snapshot | Полное состояние данных на определённом этапе выполнения |
| Replay | Повторное выполнение Workflow с записью и пошаговым воспроизведением |
| Workflow Library | Каталог переиспользуемых Workflow и шаблонов |

---

## 1. Workflow Engine Vision

**Workflow Engine — мозг DataForge.** Он превращает набор операций в осмысленный процесс обработки данных.

**Workflow — первоклассная сущность:** документ (сохраняется, открывается, редактируется); артефакт (версионируется в Git); инструмент (отлаживается с брейкпоинтами); библиотека (источник для сборки новых Workflow); знание (публикуется и переиспользуется).

**Workflow Engine обеспечивает:** детерминизм; воспроизводимость (любой шаг отлаживаем); масштабируемость (от одного узла до тысяч); композицию (Subgraph — Workflow внутри узла); расширяемость (плагины добавляют узлы, Core не меняется).

**Workflow Engine — это не:** не UI (Workflow Editor отображает граф); не скриптовый движок (не интерпретирует произвольный код); не распределённый оркестратор (выполнение на одной машине в MVP — Product Bible §14 Out of Scope "Remote Execution").

**Согласование по номенклатуре Node с `01_PRODUCT_BIBLE.md` §11 и `02_ARCHITECTURE.md` §12.** Оба документа зафиксировали ровно шесть типов Node: Source, Transform, Branch, Merge, Sink, Sub-Workflow. Этот документ использует более инженерные имена того же множества: **Input** = Source, **Operation** = Transform, **Conditional** = Branch, **Merge** = Merge, **Output** = Sink, **Subgraph** = Sub-Workflow — переименование, не расширение. Три категории из шаблона задания — **AI**, **ExternalTool**, **Plugin** — не вводятся как отдельные `NodeType`: они уже полностью покрыты `Operation` Node, чья `OperationMetadata::category` (Operation Engine §3.2/§7.12/§7.13) определяет, что это AI-операция, операция внешнего инструмента или Plugin-операция. Отдельный `NodeType` для них дублировал бы классификацию, уже принадлежащую Operation Engine (Vision Law 17, Anti-Pattern #16 ниже). **Split** аналогично не требует отдельного типа: узел `Operation` уже поддерживает произвольное число `OutputPort` (§5.3) — разделение данных на несколько выходов является свойством конкретной Operation, а не структурным типом Node. **Loop** — единственное обоснованное дополнение: он не вводит седьмой независимый примитив, а является параметризованной специализацией `Subgraph` с обязательным конечным числом итераций (WF-LAW-016) — граф на уровне `Graph` остаётся строго ациклическим (WF-INVARIANT-001); повторение реализовано во внутренней семантике исполнения одного узла, а не циклическим ребром.

---

## 2. Workflow Laws

WF-LAW-001: Каждый Workflow детерминирован. Одинаковые входы → одинаковые выходы. Всегда. *(← CORE-LAW-004, OP-LAW-001)*
WF-LAW-002: Каждый узел имеет явные, типизированные входные и выходные порты. *(← OP-LAW-002)*
WF-LAW-003: Каждое соединение типизировано. Несовместимые типы не соединяются без явного преобразования. *(← Product Bible §12 Data Model)*
WF-LAW-004: Workflow является сериализуемым. Сохранение и загрузка не теряют информацию. *(← CORE-LAW-012, Architecture GOAL-007)*
WF-LAW-005: Каждое выполнение воспроизводимо. Replay даёт идентичный результат. *(← OP-LAW-014, CORE-INVARIANT-006)*
WF-LAW-006: Каждый узел тестируется независимо от графа. *(← CORE-LAW-015, OP-LAW-006)*
WF-LAW-007: Workflow никогда не зависит от UI. Граф выполняется одинаково с UI и без него. *(← CORE-LAW-001)*
WF-LAW-008: Workflow никогда не скрывает состояние выполнения. *(← CORE-LAW-022, UX-LAW-009)*
WF-LAW-009: Каждый граф наблюдаем: логи, метрики, трейсы. *(← OP-LAW-004)*
WF-LAW-010: Subgraph является полноценным Workflow. Может быть выполнен самостоятельно. *(← Product Bible FR-010)*
WF-LAW-011: Инкрементальное выполнение никогда не изменяет результаты неизменённых узлов. *(← Architecture GOAL-005)*
WF-LAW-012: Невалидный граф никогда не выполняется. Валидация — до запуска. *(← Architecture §12 Validation, PRINCIPLE-005 Fail Fast)*
WF-LAW-013: Все изменения Workflow журналируются. Полная история версий. *(← FR-003, FR-008 Bible)*
WF-LAW-014: AI никогда не изменяет Workflow без явного подтверждения пользователя. *(← Law 7 Vision, FR-022 Bible)*
WF-LAW-015: Потоковая обработка прозрачна. Узлы не знают, обрабатывают чанк или весь файл. *(← Operation Engine §10, OP-INVARIANT-011)*
WF-LAW-016: Циклы разрешены только через явные Loop Nodes с предсказуемым количеством итераций. *(← Architecture §12 Graph — ацикличность)*
WF-LAW-017: Каждый узел имеет уникальный стабильный идентификатор в рамках Workflow. *(← CORE-LAW-023 Instance ID)*
WF-LAW-018: Workflow не зависит от порядка создания узлов. Только от топологии графа. *(← OP-LAW-009)*
WF-LAW-019: Отмена выполнения безопасна и не оставляет частичных результатов. *(← CORE-LAW-019, Core Engine §10.3)*
WF-LAW-020: Частичное выполнение (до брейкпоинта) валидно и воспроизводимо. *(← FR-011 Bible)*
WF-LAW-021: Workflow может ссылаться на другие Workflow (Subgraph). Циклические ссылки запрещены. *(← Vision анти-паттерн Circular Dependencies)*
WF-LAW-022: Параметры Workflow типизированы и валидируются перед выполнением. *(← OP-LAW-020)*
WF-LAW-023: Execution Plan оптимизируется без изменения семантики графа. *(← Architecture PRINCIPLE-007 Zero-cost Abstractions)*
WF-LAW-024: Dead code (недостижимые узлы) детектируется и предупреждает пользователя. *(← UI/UX §7 Problems)*
WF-LAW-025: Workflow имеет версию (SemVer). Изменение топологии — минорная версия. Изменение поведения — мажорная. *(← CORE-LAW-012)*
WF-LAW-026: Все узлы декларируют свои требования к ресурсам до выполнения. *(← OP-LAW-013)*
WF-LAW-027: Lazy evaluation прозрачно: результат не отличается от eager выполнения. *(← Product Bible §11, pull-модель)*
WF-LAW-028: Кэширование результатов узла инвалидируется при изменении любого из его входов. *(← Operation Engine §13)*
WF-LAW-029: Workflow-документ содержит все необходимые метаданные: автор, описание, теги, лицензия. *(← Vision Law 15)*
WF-LAW-030: Сериализованный Workflow не содержит абсолютных путей (portability). *(← Product Bible Law 8 User owns data)*
WF-LAW-031: Комментарии и аннотации сохраняются при сериализации, но не влияют на выполнение. *(← Product Bible Glossary Annotation)*
WF-LAW-032: Узел не может изменить другой узел. Единственный способ взаимодействия — через соединения. *(← CORE-LAW-022, Vision анти-паттерн Implicit Side Effects)*
WF-LAW-033: Все ошибки выполнения привязаны к конкретному узлу и порту. *(← UX-LAW-011, Architecture §33)*
WF-LAW-034: Таймауты и лимиты памяти для узла настраиваются и проверяются движком. *(← OP-LAW-013, Core Engine §16.1)*
WF-LAW-035: Workflow можно экспортировать как автономный пакет со всеми зависимостями. *(← Product Bible FR-007)*

---

## 3. Workflow Model

### 3.1 Workflow как сущность

```rust
struct Workflow {
    id: WorkflowId,                    // UUID v7 — Instance ID (CORE-LAW-023)
    version: Version,
    metadata: WorkflowMetadata,
    graph: Graph,
    parameters: Vec<WorkflowParameter>,
    outputs: Vec<WorkflowOutput>,
    history: Vec<WorkflowChange>,
    annotations: Vec<Annotation>,
    dependencies: Vec<Dependency>,
}

struct WorkflowMetadata {
    name: String,
    description: String,
    author: Option<String>,
    tags: Vec<String>,
    created_at: Timestamp,
    updated_at: Timestamp,
    license: Option<String>,
    icon: Option<IconId>,
}
```

### 3.2 Workflow Identity
Workflow — документ, хранится как файл `.dfworkflow` или в составе Project. Самодостаточен (граф, параметры, зависимости). Переиспользуем (импортируется как Subgraph). Версионируется (полная история, diff между версиями).

### 3.3 Workflow Serialization Format

```json
{
  "format": "dataforge-workflow",
  "version": "1.0.0",
  "id": "0193a8b4-...",
  "metadata": { },
  "parameters": [ ],
  "graph": { "nodes": [ ], "edges": [ ] },
  "outputs": [ ],
  "annotations": [ ],
  "dependencies": [ ]
}
```

Формат: JSON (human-readable) + MessagePack (быстрая загрузка). Контрольная сумма: BLAKE3 (согласовано с Core Engine §13.3).

---

## 4. Graph Model

### 4.1 Тип графа
Directed Acyclic Graph (DAG): Directed (каждое ребро направлено от выхода к входу); Acyclic (без циклов — циклы только через Loop Node, §1 согласование); граф может быть несвязным; между двумя узлами допустимо несколько рёбер через разные порты (multi-graph).

### 4.2 Graph Structure

```rust
struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}

struct Node {
    id: NodeId,
    node_type: NodeType,
    /// Позиция на холсте — только для восстановления раскладки UI;
    /// не участвует в Graph Validation, Execution Plan, Type Compatibility.
    position: Option<Position>,
    inputs: Vec<InputPort>,
    outputs: Vec<OutputPort>,
    parameters: Parameters,
    label: Option<String>,
    description: Option<String>,
    /// Цветовая метка для неформальной визуальной группировки —
    /// не создаёт отдельной персистентной сущности группировки (см. §1 согласование, Anti-Pattern #15).
    color: Option<Color>,
    is_collapsed: bool,
}

struct Edge {
    id: EdgeId,
    source: PortRef,
    target: PortRef,
    connection_type: ConnectionType,
}

struct PortRef {
    node_id: NodeId,
    port_name: String,
}
```

**Примечание о группировке узлов.** `Graph` намеренно не содержит поля `groups: Vec<NodeGroup>` как отдельной хранимой коллекции: `03_UI_UX_GUIDE.md` §10 и `02_ARCHITECTURE.md` §42 явно устанавливают, что персистентной сущности "Group" не существует — визуальная группировка либо является переходным состоянием выделения перед "Collapse to Sub-Workflow" (становится `NodeType::Subgraph`), либо неформальной цветовой меткой (`Node.color`) без собственного жизненного цикла. Отдельная коллекция `NodeGroup` дублировала бы одну из этих двух уже установленных возможностей.

### 4.3 Graph Validation Rules
Каждый `PortRef` ссылается на существующий узел и порт. Тип выходного порта совместим с типом входного (§5.4). Граф не содержит циклов (поиск циклов, кроме внутренней семантики `Loop`). Все обязательные входные порты подключены. Нет конфликтующих соединений (один входной порт — одно соединение, если не `Multiple`). Все узлы достижимы (недостижимые — Warning, не Error, WF-LAW-024).

---

## 5. Node Model

### 5.1 Node Types

```rust
enum NodeType {
    /// Источник данных для Workflow
    Input(InputNodeConfig),
    /// Стандартный узел операции — включает Core, Plugin, AI, External Tool
    /// (различие — в OperationMetadata::category/is_builtin, не в NodeType, §1)
    Operation(OperationId),
    /// Ветвление на основе условия
    Conditional(ConditionalConfig),
    /// Объединение нескольких входов
    Merge(MergeConfig),
    /// Сбор выходных данных Workflow
    Output(OutputNodeConfig),
    /// Вложенный Workflow; Loop — специализация с обязательным max_iterations
    Subgraph(SubgraphConfig),
}

struct SubgraphConfig {
    workflow_id: WorkflowId,
    /// Некоторые/None: если Some — узел ведёт себя как ограниченный цикл (Loop).
    iteration: Option<LoopIteration>,
}

struct LoopIteration {
    /// Обязательный конечный верхний предел (WF-LAW-016, WF-INVARIANT-016).
    max_iterations: u64,
    /// Опциональное условие досрочного выхода — чистая функция от выходов итерации.
    break_condition: Option<Expression>,
}
```

### 5.2 Node Contract

```rust
trait NodeBehavior: Send + Sync {
    fn execute(
        &self,
        inputs: HashMap<String, DataSlice>,
        parameters: &Parameters,
        ctx: &ExecutionContext,
    ) -> Result<HashMap<String, DataSlice>, NodeError>;

    fn supports_streaming(&self) -> bool;
    fn validate_inputs(&self, inputs: &HashMap<String, DataSlice>) -> Result<(), ValidationError>;
}
```

### 5.3 Порты

```rust
struct InputPort {
    name: String,
    data_type: DataType,
    required: bool,
    multiplicity: PortMultiplicity,
    description: String,
    default_value: Option<DataSlice>,
}

struct OutputPort {
    name: String,
    data_type: DataType,
    description: String,
}

enum PortMultiplicity {
    Single,
    Multiple(MergeStrategy),
}

enum MergeStrategy {
    Concat,
    Interleave,
    Custom(MergeFunction),
}
```

### 5.4 Type Compatibility for Connections

```rust
fn can_connect(source: &OutputPort, target: &InputPort) -> bool {
    if source.data_type == target.data_type { return true; }
    if target.data_type == DataType::Any { return true; }
    if target.data_type == DataType::Binary { return true; }
    if let (DataType::Text(_), DataType::Text(_)) = (&source.data_type, &target.data_type) {
        return true;
    }
    false // требуется явное преобразование
}
```

Идентично `is_compatible` Operation Engine §8.2 — единый источник правил совместимости типов (Vision Law 17), применённый здесь на уровне соединений Edge, а не отдельных вызовов Operation.

---

## 6. Execution Model

### 6.1 Execution Pipeline

```
Workflow + Input Data
    ↓
[1] Validation (Graph + Types + Dependencies)
    ↓
[2] Optimization (Dead Code Elimination, Operator Fusion)
    ↓
[3] Execution Plan (Topological Sort → Task DAG)
    ↓
[4] Scheduling (Parallel tasks, priorities)
    ↓
[5] Execution (Nodes execute via Operation Engine)
    ↓
[6] Result Assembly (Output nodes collect results)
```

```mermaid
graph LR
    A[Workflow + Input] --> B[1. Validation]
    B --> C[2. Optimization]
    C --> D[3. Execution Plan]
    D --> E[4. Scheduling]
    E --> F[5. Execution via Operation Engine]
    F --> G[6. Result Assembly]
```

### 6.2 Execution Plan

```rust
struct ExecutionPlan {
    stages: Vec<ExecutionStage>,
    dependencies: HashMap<NodeId, Vec<NodeId>>,
    dependents: HashMap<NodeId, Vec<NodeId>>,
    lazy_nodes: HashSet<NodeId>,
}

struct ExecutionStage {
    nodes: Vec<NodeId>,
    /// Эвристическая оценка приоритизации планировщика, НЕ гарантия SLA (WF-INVARIANT-026).
    estimated_duration: Option<Duration>,
}
```

### 6.3 Execution Strategies

| Strategy | When | Description |
|---|---|---|
| Eager | По умолчанию | Все узлы выполняются полностью |
| Lazy | Предпросмотр, debugging | Узел выполняется только при запросе выхода |
| Incremental | Изменение одного узла | Пересчитываются только dirty-узлы |
| Streaming | Большие данные | Данные передаются чанками между узлами |
| Parallel | Независимые ветви | Узлы одного Stage — параллельно |

### 6.4 Incremental Execution

```
Изменился узел X
    ↓
Пометить X как dirty
    ↓
Пометить все узлы, зависящие от X, как dirty (транзитивное замыкание по dependents)
    ↓
Пересчитать только dirty-узлы (в топологическом порядке)
    ↓
Неизменённые узлы используют кэшированные результаты
```

**Invariant:** результат инкрементального выполнения идентичен результату полного выполнения (WF-INVARIANT-006).

```mermaid
graph TD
    X["Узел X изменён"] --> Mark["Пометить X dirty"]
    Mark --> Closure["Транзитивное замыкание dependents(X)"]
    Closure --> Recalc["Пересчитать dirty-узлы в топологическом порядке"]
    Recalc --> Cache["Неизменённые узлы: взять из кэша"]
    Cache --> Result["Итоговый результат = как при полном пересчёте"]
```

### 6.5 Cancellation
Кооперативная: каждый узел проверяет `ctx.cancellation_token`. При отмене — все активные узлы получают сигнал, частичные результаты не сохраняются, состояние возвращается к состоянию до запуска, все ресурсы освобождаются (согласовано с Core Engine §10.3).

### 6.6 Retry
Узел с ошибкой может быть повторён только если детерминирован. Количество повторов настраивается (по умолчанию 0). Экспоненциальная задержка опциональна. Retry — точное повторение того же вызова, не изменение параметров между попытками (Anti-Pattern #25).

---

## 7. Data Flow

### 7.1 Push vs Pull

| Mode | Description | Use Case |
|---|---|---|
| Push | Узел выполняется и отправляет данные следующему | Eager execution |
| Pull | Узел выполняется по запросу следующего узла | Lazy execution |
| Streaming Push | Узел отправляет чанки по мере готовности | Большие данные |

### 7.2 Streaming Flow

```
[Op1] ──chunk1──> [Op2] ──chunk1──> [Op3]
  │                   │                   │
  └──chunk2──>        └──chunk2──>        └──output
```

Каждый узел обрабатывает чанки независимо; чанки могут обрабатываться параллельно, если узел stateless. Порядок чанков сохраняется по умолчанию, нарушается только с явной пометкой `unordered` (WF-INVARIANT-019). Backpressure распространяется вверх по цепочке (согласовано с Operation Engine §6.2).

```mermaid
graph LR
    Op1["Op1"] -->|chunk 1| Op2["Op2"]
    Op1 -->|chunk 2 после backpressure OK| Op2
    Op2 -->|chunk 1| Op3["Op3"]
    Op2 -->|chunk 2| Op3
    Op3 -.Backpressure сигнал.-> Op2
    Op2 -.Backpressure сигнал.-> Op1
```

### 7.3 Data Between Nodes

```rust
enum InterNodeData {
    Complete(DataSlice),
    Stream(Box<dyn Stream<Item = Result<Chunk, Error>>>),
    FileRef(PathBuf, DataType),
}
```

---

## 8. State Management

### 8.1 Workflow State

```rust
enum WorkflowState {
    Idle,
    Running { execution_id: ExecutionId, started_at: Timestamp },
    Paused { execution_id: ExecutionId, paused_at: NodeId },
    Completed { execution_id: ExecutionId, completed_at: Timestamp },
    Failed { execution_id: ExecutionId, failed_at: NodeId, error: NodeError },
    Cancelled { execution_id: ExecutionId, cancelled_at: Timestamp },
}
```

### 8.2 Node State

```rust
enum NodeState {
    Pending,
    Running { started_at: Timestamp },
    Completed { completed_at: Timestamp, output_size: usize },
    Failed { error: NodeError },
    Cancelled,
    Skipped,
    WaitingForInput,
}
```

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Running: зависимости готовы, планировщик выделил Worker
    Running --> Completed: execute вернул Ok
    Running --> Failed: execute вернул Err
    Running --> Cancelled: CancellationToken
    Pending --> Skipped: ветвь не активна (Conditional)
    Running --> WaitingForInput: интерактивный узел
    WaitingForInput --> Running: ввод получен
    Completed --> [*]
    Failed --> [*]
    Cancelled --> [*]
    Skipped --> [*]
```

### 8.3 Snapshots

```rust
struct WorkflowSnapshot {
    execution_id: ExecutionId,
    timestamp: Timestamp,
    node_states: HashMap<NodeId, NodeState>,
    node_outputs: HashMap<NodeId, DataSlice>,
    /// Обязательно для streaming-узлов (WF-INVARIANT-014).
    stream_positions: HashMap<NodeId, u64>,
}
```

Snapshots создаются автоматически на каждом брейкпоинте, могут создаваться вручную; выполнение можно возобновить из снапшота; все снапшоты логируются в историю выполнения.

---

## 9. Validation System

### 9.1 Validation Levels

| Level | Description | Blocking? |
|---|---|---|
| Fatal | Граф невозможно выполнить (циклы, несуществующие узлы) | Yes |
| Error | Ошибка типов, отсутствует обязательное соединение | Yes |
| Warning | Недостижимые узлы, неоптимальные соединения | No |
| Info | Предложения по улучшению | No |

### 9.2 Validation Checks
Структурная (ссылки корректны); типов (совместимость соединений); циклов (ацикличность); зависимостей (плагины/операции доступны в нужных версиях); параметров (валидны); входов/выходов (обязательные подключены); ресурсов (суммарные требования, рекурсивно по вложенным Subgraph, WF-INVARIANT-028, не превышают доступные).

---

## 10. Workflow Serialization

### 10.1 Format Specification
Файл `.dfworkflow` — JSON или MessagePack. Версия формата — SemVer. Контрольная сумма — BLAKE3. Сжатие — опционально (Zstd).

### 10.2 What is Serialized
Полная топология (узлы, рёбра, порты); параметры всех узлов; метаданные Workflow; аннотации/комментарии; зависимости (версии плагинов/операций). **Не сериализуется:** состояние выполнения, кэши, временные данные, значения, помеченные `Secret<T>` (WF-INVARIANT-029).

### 10.3 Version Compatibility
Workflow v1.x открывается в Engine v1.x (x ≥ original). Workflow v1.x открывается в Engine v2.0 с миграцией. Workflow v2.0 не открывается в Engine v1.x (явное предупреждение). Миграция автоматическая, с сохранением оригинала.

---

## 11. Workflow Versioning

```rust
struct WorkflowChange {
    id: ChangeId,
    timestamp: Timestamp,
    change_type: ChangeType,
    description: String,
    diff: WorkflowDiff,
    author: Option<String>,
}

enum ChangeType {
    NodeAdded, NodeRemoved, NodeModified,
    EdgeAdded, EdgeRemoved,
    ParameterChanged, MetadataChanged,
    LayoutChanged, // только позиции, не влияет на выполнение
}
```

`WorkflowDiff` вычисляется структурно по модели Graph, не по текстовому сравнению сериализации (Anti-Pattern #20, WF-INVARIANT-015). История хранится в Workflow; любые две версии сравнимы; откат к предыдущей версии и ветвление (branch) от любой версии поддерживаются.

---

## 12. Debugging System

### 12.1 Breakpoints
Node Breakpoint (до/после узла); Conditional Breakpoint (по условию, например `output.size > 1MB`); Data Breakpoint (по паттерну в данных); Error Breakpoint (при возникновении ошибки).

### 12.2 Step-by-Step Execution
Step Over (выполнить узел целиком, остановиться на следующем); Step Into (войти в Subgraph); Step Out (выполнить до выхода из текущего Subgraph); Continue (до следующего брейкпоинта).

### 12.3 Data Inspection
Данные на любом порту в точке остановки просматриваются в соответствующем Viewer (Hex/Text/JSON — Viewer Engine, вне области этого документа); сравнение данных на разных этапах; экспорт промежуточных данных.

### 12.4 Replay
Полное выполнение записывается в Event Log; Replay воспроизводит его с теми же версиями Operation, что были зафиксированы на момент записи (WF-INVARIANT-020) — не с текущими; ускорение/замедление/пауза при воспроизведении.

---

## 13. Error Handling

```rust
enum WorkflowError {
    Validation(Vec<ValidationError>),
    NodeError { node_id: NodeId, node_name: String, error: NodeError },
    ConnectionError { edge_id: EdgeId, reason: String },
    Timeout { node_id: NodeId, limit: Duration, elapsed: Duration },
    Cancelled,
    ResourceExhausted { resource: ResourceType, required: usize, available: usize },
}
```

**Recovery Strategies:** Retry (для детерминированных узлов); Skip (только если зависимые обязательные входы имеют `default_value`, WF-INVARIANT-021); Abort (остановить всё); Partial (вернуть частичные результаты явно, не молча).

---

## 14. Performance Model

### 14.1 Optimization Passes

| Pass | Description | Benefit |
|---|---|---|
| Dead Code Elimination | Удаление недостижимых узлов | Меньше вычислений |
| Constant Folding | Предвычисление узлов с константными входами | Меньше рантайм-вычислений |
| Operator Fusion | Объединение последовательных узлов | Меньше overhead |
| Parallelism Detection | Поиск независимых ветвей | Параллельное выполнение |
| Streaming Conversion | Конвертация batch → streaming | Меньше памяти |
| Caching Strategy | Определение кэшируемых узлов | Быстрее повторные выполнения |

Ни один проход не меняет наблюдаемый результат, включая порядок и содержание ошибок (WF-LAW-023, WF-INVARIANT-018).

### 14.2 Performance Contracts

| Graph Size | Compilation Time | Cold Start | Warm Start (cached) |
|---|---|---|---|
| 10 nodes | < 10ms | < 100ms | < 10ms |
| 100 nodes | < 50ms | < 500ms | < 50ms |
| 1 000 nodes | < 200ms | < 2s | < 200ms |
| 10 000 nodes | < 2s | < 20s | < 2s |

---

## 15. Workflow Library

```rust
struct WorkflowLibrary {
    builtin_templates: Vec<WorkflowTemplate>,
    user_templates: Vec<WorkflowTemplate>,
    packages: Vec<WorkflowPackage>,
}

struct WorkflowTemplate {
    id: TemplateId,
    name: String,
    description: String,
    category: TemplateCategory,
    workflow: Workflow,
    required_parameters: Vec<ParameterDescriptor>,
    preview: Option<Image>,
}
```

`WorkflowTemplate` реализует сущность Template из Architecture §42 — не новая сущность. `WorkflowPackage` — распространяемый бандл, оборачивающий один или несколько существующих `WorkflowTemplate`/`Workflow` для передачи через Marketplace (Product Bible FR-024), сам по себе не вводит нового типа исполняемой сущности. Шаблоны — предзаполненные Workflow с параметрами; Subgraph — любой Workflow, используемый как узел другого Workflow; публикация — через Marketplace.

---

## 16. Collaboration Readiness

**Область действия.** Многопользовательское совместное редактирование Workflow в реальном времени — явный пункт Out of Scope Product Bible §14 ("Real-time multi-user co-editing" не активируется без пересмотра Product Bible и Vision §9 Target Audience). Эта секция описывает не функциональность, а свойство архитектуры: выбранные здесь механизмы (append-only Event Log, UUID-идентификаторы узлов, коммутативные там, где возможно, изменения) делают будущее добавление совместного редактирования технически осуществимым, не требуя переписывания Workflow Engine, — но ничего из описанного ниже не открыто пользователю в текущей версии продукта.

### 16.1 Architecture for Multi-User (Reserved, Not Activated)
Event Sourcing: изменения Workflow — события; состояние восстанавливается из событий (переиспользует Command Log/Event Log Core Engine §7–8). CRDT-ready: идентификаторы узлов — UUID (WF-LAW-017), изменения коммутативны, где возможно. Конфликты: обнаруживаются при слиянии, разрешаются вручную (§39 Anti-Pattern — автоматическое разрешение конфликтов запрещено, WF-INVARIANT-024) — сам механизм слияния бездействует, пока продукт не активирует многопользовательский режим.

### 16.2 Annotations & Comments

```rust
struct Annotation {
    id: AnnotationId,
    annotation_type: AnnotationType,
    content: String,
    target: AnnotationTarget,
    author: Option<String>,
    timestamp: Timestamp,
    status: AnnotationStatus,
}
```

Комментарии привязаны к узлам или позициям на холсте; сохраняются в Workflow; не влияют на выполнение (WF-LAW-031, WF-INVARIANT-031).

---

## 17. Security Model

### 17.1 Node Provenance

```rust
struct NodeProvenance {
    source: ProvenanceSource,
    signature: Option<Signature>,
    trust_level: TrustLevel, // переиспользует Operation Engine §14.1: Trusted/Verified/Community/Untrusted
}

enum ProvenanceSource {
    Core,
    VerifiedMarketplace { publisher: PublisherId },
    Community,
    Unknown,
}
```

`signature` обязательна и криптографически проверяется для любого узла с `trust_level = Verified` (WF-INVARIANT-027) — согласовано с Operation Engine §14.1 и Product Bible RISK-009.

### 17.2 Execution Sandboxing
Узлы из непроверенных источников выполняются в песочнице (Plugin Engine, вне области этого документа); доступ к файловой системе — виртуальный, ограниченный; доступ к сети — запрещён по умолчанию; лимиты CPU/памяти/времени — как в Operation Engine §14.2.

---

## 18. Testing Model

### 18.1 Test Types

| Type | Description | Tool |
|---|---|---|
| Unit | Тестирование отдельного узла | `cargo test` |
| Graph Validation | Проверка корректности графа | Встроенный валидатор |
| Golden | Сравнение вывода Workflow с эталоном | `df test --golden` |
| Replay | Воспроизведение сохранённого выполнения | `df replay` |
| Property | Детерминизм, идемпотентность | `proptest` |
| Performance | Бенчмарки выполнения | `criterion` |

### 18.2 Testable Workflow

```rust
#[test]
fn test_base64_workflow() {
    let workflow = Workflow::load("tests/fixtures/base64.dfworkflow").unwrap();
    let input = DataSlice::from("Hello, World!");
    let result = workflow.execute(input, Default::default()).unwrap();
    assert_eq!(result.as_text().unwrap(), "SGVsbG8sIFdvcmxkIQ==");
}
```

---

## 19. Observability

### 19.1 Execution Trace

```json
{
  "execution_id": "exec-001",
  "workflow_id": "wf-001",
  "start_time": "...",
  "events": [
    {"type": "node_start", "node_id": "n1", "timestamp": "..."},
    {"type": "node_complete", "node_id": "n1", "timestamp": "...", "duration_ms": 15}
  ]
}
```

### 19.2 Metrics

| Metric | Description |
|---|---|
| `workflow_executions_total` | Общее количество запусков |
| `workflow_execution_duration_seconds` | Длительность выполнения |
| `workflow_nodes_executed` | Количество выполненных узлов |
| `workflow_cache_hit_ratio` | Процент кэш-попаданий |
| `workflow_errors_total` | Количество ошибок |

---

## 20. Workflow SDK

### 20.1 Programmatic Workflow Creation

```rust
use dataforge_workflow::prelude::*;

let mut workflow = Workflow::new("My Workflow");
let input = workflow.add_node(NodeType::Input(InputConfig::text()));
let encode = workflow.add_node(NodeType::Operation("base64.encode".parse().unwrap()));
let output = workflow.add_node(NodeType::Output(OutputConfig::default()));

workflow.connect(input.output("data"), encode.input("data"))?;
workflow.connect(encode.output("encoded"), output.input("data"))?;

workflow.validate()?; // непропускаемый шаг — Anti-Pattern #24
let result = workflow.execute(input_data, params, ctx)?;
```

### 20.2 Declarative Workflow (YAML)

```yaml
workflow:
  name: "Base64 Encode"
  version: "1.0.0"
  parameters:
    - name: input_text
      type: Text
  graph:
    nodes:
      - id: input
        type: Input
        config: { data_type: Text }
      - id: encode
        type: Operation
        operation: base64.encode
      - id: output
        type: Output
    edges:
      - source: { node: input, port: data }
        target: { node: encode, port: data }
      - source: { node: encode, port: encoded }
        target: { node: output, port: data }
```

---

## 21. Workflow Invariants

WF-INVARIANT-001: Граф всегда является DAG. Циклы детектируются при валидации. *Rationale: WF-LAW-016, детерминизм и терминируемость выполнения.*
WF-INVARIANT-002: Каждый узел имеет уникальный `NodeId` в рамках Workflow. *Rationale: однозначная адресация Port/Edge.*
WF-INVARIANT-003: Каждое ребро ссылается на существующие узел и порт. *Rationale: структурная целостность Graph.*
WF-INVARIANT-004: Тип выходного порта всегда совместим с типом входного порта. *Rationale: статическая проверка Pipeline до выполнения.*
WF-INVARIANT-005: Выполнение Workflow детерминировано. *Rationale: WF-LAW-001, воспроизводимость.*
WF-INVARIANT-006: Инкрементальное выполнение даёт результат, идентичный полному выполнению. *Rationale: WF-LAW-011.*
WF-INVARIANT-007: Сериализация → десериализация не меняет граф. *Rationale: WF-LAW-004.*
WF-INVARIANT-008: Subgraph выполняется идентично standalone Workflow с теми же входами. *Rationale: WF-LAW-010.*
WF-INVARIANT-009: Отмена выполнения не оставляет частичных результатов в состоянии Workflow. *Rationale: WF-LAW-019.*
WF-INVARIANT-010: Все ошибки привязаны к конкретному узлу или ребру. *Rationale: WF-LAW-033.*
WF-INVARIANT-011: Множество dirty-узлов всегда является транзитивным замыканием по `dependents`. *Rationale: неполное распространение даёт устаревшие результаты (Anti-Pattern #17).*
WF-INVARIANT-012: Subgraph не может транзитивно ссылаться сам на себя. *Rationale: предотвращение бесконечной рекурсии построения Execution Plan.*
WF-INVARIANT-013: `LayoutChanged` никогда не меняет результат выполнения. *Rationale: позиция — атрибут представления.*
WF-INVARIANT-014: Snapshot на брейкпоинте содержит состояние каждого узла и, для streaming-узлов, позицию в потоке. *Rationale: корректное возобновление потокового выполнения.*
WF-INVARIANT-015: Diff между версиями вычисляется по структуре Graph, не по тексту сериализации. *Rationale: несущественные отличия форматирования — не изменение.*
WF-INVARIANT-016: Loop Node всегда имеет конечный, статически проверяемый верхний предел итераций. *Rationale: WF-LAW-016.*
WF-INVARIANT-017: Порт с `Multiple` всегда имеет объявленную `MergeStrategy`. *Rationale: неопределённый порядок объединения недопустим.*
WF-INVARIANT-018: Operator Fusion не меняет ни один наблюдаемый результат, включая ошибки. *Rationale: WF-LAW-023.*
WF-INVARIANT-019: Порядок чанков сохраняется, если узел не помечен `unordered`. *Rationale: молчаливая перестановка данных недопустима.*
WF-INVARIANT-020: Replay воспроизводит выполнение с теми же версиями Operation, что были зафиксированы в `dependencies`. *Rationale: иначе Replay — новое выполнение, не воспроизведение.*
WF-INVARIANT-021: `Skip` применяется только если зависимые обязательные входы имеют `default_value`. *Rationale: иначе неопределённое состояние ниже по графу.*
WF-INVARIANT-022: Порядок выполнения узлов одного Stage выводится исключительно из топологии, не хранится отдельно. *Rationale: WF-LAW-018.*
WF-INVARIANT-023: Ни одно событие Event Log не требует состояния, не выводимого из предыдущего Snapshot и самого события. *Rationale: самодостаточность журнала для Replay/будущего CRDT-слияния.*
WF-INVARIANT-024: Конфликтующее изменение одного Node в двух версиях Workflow никогда не разрешается автоматически. *Rationale: тихая потеря изменений недопустима; функция слияния бездействует, пока продукт не активирует многопользовательский режим (§16).*
WF-INVARIANT-025: Единственный канал передачи данных между Node — типизированный Port, связанный Edge. *Rationale: WF-LAW-032.*
WF-INVARIANT-026: `estimated_duration` никогда не используется планировщиком как гарантия — только как эвристика приоритизации. *Rationale: ошибочная оценка не должна приводить к отмене корректно выполняющегося узла.*
WF-INVARIANT-027: `NodeProvenance::signature` присутствует и проверена для `trust_level = Verified`. *Rationale: предотвращение ложного доверия.*
WF-INVARIANT-028: Валидация ресурсных требований рекурсивно включает все вложенные Subgraph. *Rationale: недооценка суммарных требований опасна.*
WF-INVARIANT-029: Ни один параметр, сериализуемый в `.dfworkflow`, не содержит значения, помеченного `Secret<T>`. *Rationale: предотвращение утечки секретов при экспорте/шаринге.*
WF-INVARIANT-030: Условие `Conditional` — чистая функция от его входных Port и параметров, не от внешнего изменяемого состояния среды. *Rationale: WF-LAW-001.*
WF-INVARIANT-031: Комментарии и аннотации не участвуют ни в Graph Validation, ни в Execution Plan. *Rationale: WF-LAW-031.*
WF-INVARIANT-032: Экспортированный `.dfworkflow` не содержит абсолютных путей файловой системы. *Rationale: WF-LAW-030.*
WF-INVARIANT-033: Каждый `WorkflowChange` содержит структурированный `WorkflowDiff`, достаточный для восстановления предыдущей версии без внешнего состояния. *Rationale: полная самодостаточная история версий.*
WF-INVARIANT-034: Узел, происходящий от Plugin, проходит ту же Graph Validation, что Core-узел, без облегчённых правил. *Rationale: согласовано с Core Engine §17.3 — Core не различает происхождение операции.*
WF-INVARIANT-035: Ни один Workflow не считается валидным для выполнения при непройденной проверке уровня Fatal или Error. *Rationale: WF-LAW-012.*

---

## 22. Anti-Patterns

1. **Неявные соединения (inferred edges)** — неочевидный поток данных. Правильно: явные рёбра между портами.
2. **Неявные преобразования типов** — потеря данных без предупреждения. Правильно: явный Convert Node/Operation.
3. **Узел с множеством скрытых обязанностей** — сложно тестировать, отлаживать. Правильно: один узел — одна операция.
4. **Глобальное состояние между узлами** — нарушает изоляцию и детерминизм. Правильно: передача данных только через рёбра.
5. **Неограниченные циклы** — бесконечное выполнение. Правильно: Loop Node с явным `max_iterations`.
6. **Невоспроизводимое выполнение** — невозможно отладить. Правильно: детерминированные операции + Replay.
7. **Магическое поведение узла** — непредсказуемо. Правильно: всё поведение описывается контрактом `NodeBehavior`.
8. **Плагин, изменяющий граф без регистрации** — обход версионирования и валидации. Правильно: все изменения через Workflow SDK.
9. **Скрытые зависимости между узлами** — невозможно распараллелить. Правильно: явные рёбра.
10. **UI-логика внутри узла** — нарушает разделение Core/UI. Правильно: узел не знает о UI (WF-LAW-007).
11. **Conditional без явных портов для обеих ветвей** — неоднозначность, какая ветвь выполнилась. Правильно: явные именованные output-порты для каждой ветви.
12. **Loop Node без верхнего предела итераций** — риск бесконечного выполнения. Правильно: `max_iterations` обязателен, проверяется при валидации (WF-INVARIANT-016).
13. **Subgraph, ссылающийся сам на себя** — бесконечная рекурсия построения Execution Plan. Правильно: обнаружение циклических ссылок при валидации.
14. **Изменение позиции узла, трактуемое как изменение поведения графа** — ложные срабатывания дифф/версионирования. Правильно: `LayoutChanged` — отдельный неблокирующий тип изменения.
15. **Персистентная визуальная группа узлов как отдельная сущность** — противоречит UI/UX §10 и Architecture §42. Правильно: временное выделение или `Node.color`, не отдельная коллекция.
16. **`NodeType`, дублирующий категорию Operation (отдельный тип для AI/External Tool/Plugin)** — Duplicate Logic. Правильно: единственный `Operation` NodeType, категория — в `OperationMetadata`.
17. **Инкрементальное выполнение без полного транзитивного распространения dirty** — устаревшие результаты выдаются как актуальные. Правильно: полное замыкание по `dependents`.
18. **Кэш узла, не инвалидируемый при смене версии Operation** — устаревшая логика молча. Правильно: инвалидация при любом изменении версии.
19. **Breakpoint без сохранения состояния графа снаружи Execution** — данные для инспекции теряются. Правильно: `WorkflowSnapshot` фиксирует полное состояние.
20. **Diff по текстовому сравнению сериализованного JSON** — ложные различия из-за форматирования. Правильно: структурный diff по модели Graph.
21. **Subgraph, читающий данные родителя через побочный канал** — нарушает изоляцию узлов. Правильно: исключительно через объявленные Port.
22. **Экспорт с абсолютными путями пользователя** — нарушает переносимость и Privacy. Правильно: относительные пути/ссылки по хешу.
23. **AI-предложенное изменение, применяемое до Accept** — нарушает WF-LAW-014. Правильно: черновик до подтверждающей Command.
24. **Workflow SDK, позволяющий обойти `validate()` перед `execute()`** — невалидный граф выполняется. Правильно: валидация — непропускаемый внутренний шаг `execute()`.
25. **Retry, скрыто меняющий параметры между попытками** — нарушает детерминизм и наблюдаемость. Правильно: точное повторение того же вызова.
26. **`Multiple` без объявленной `MergeStrategy`** — неопределённый порядок объединения. Правильно: `MergeStrategy` обязательна.
27. **Operator Fusion, меняющий наблюдаемый порядок ошибок** — разное поведение при включённой/выключенной оптимизации. Правильно: оптимизация прозрачна (WF-LAW-023).
28. **Потоковая обработка, нарушающая порядок чанков без пометки `unordered`** — молчаливая перестановка. Правильно: порядок гарантирован по умолчанию.
29. **Snapshot без позиции потока для streaming-узлов** — некорректное возобновление. Правильно: `stream_positions` обязательно.
30. **Workflow, зависящий от переменных окружения ОС напрямую** — недетерминизм, непереносимость. Правильно: окружение — явно через Context.
31. **Тестирование только графа целиком, без изоляции узлов** — скрывает источник регрессии. Правильно: Unit-тесты узла отдельно от Graph-level.
32. **Пакет Workflow без явного списка версий зависимостей** — открытие на другой машине даёт иной результат. Правильно: `dependencies` фиксирует версии, проверяется при импорте.
33. **Ветвление на основе недетерминированного условия** (например, доступной RAM) — нарушает WF-LAW-001. Правильно: условие — чистая функция от входа/параметров.
34. **Comment/Annotation, влияющий на выполнение через побочный парсинг текста** — нарушает WF-LAW-031. Правильно: аннотации — только метаданные отображения.
35. **Replay на текущей версии Operation вместо версии на момент записи** — иное поведение, чем оригинал. Правильно: Replay фиксирует версии из записанных `dependencies`.
36. **`Skip` без объявленного default-значения зависимого порта** — неопределённое поведение. Правильно: `Skip` разрешён только при наличии `default_value`.
37. **Явно хранимый порядок независимых узлов вместо вывода из топологии** — расхождение с реальными зависимостями. Правильно: порядок всегда выводится из Graph.
38. **Событие Event Log, недостаточное для полного восстановления состояния** — журнал бесполезен для Replay/будущего CRDT. Правильно: событие самодостаточно относительно предыдущего Snapshot.
39. **Автоматическое слияние конфликтующих версий Workflow без обнаружения конфликта** — тихая потеря изменений. Правильно: явное обнаружение, ручное разрешение (сама функция — Reserved, §16).
40. **Мутабельные ссылки между Node вместо передачи через порты** — нарушает изоляцию узлов. Правильно: единственный канал — типизированный Port/Edge.
41. **`estimated_duration` как гарантия, а не оценка** — планировщик/пользователь ошибочно полагаются на точность. Правильно: явно документированная эвристика.
42. **Verified Node Provenance без проверки подписи** — ложное доверие. Правильно: `signature` обязательна и проверяется.
43. **Валидация ресурсов, пропускающая вложенные Subgraph** — суммарные требования недооценены. Правильно: рекурсивная агрегация по вложенности.
44. **Хранение секретов как обычного параметра узла** — утечка при экспорте/шаринге. Правильно: `Secret<T>`, не сериализуется в `.dfworkflow`.
45. **Расхождение `WorkflowMetadata::description` с фактической топологией** — дезориентация пользователя. Правильно: описание — часть definition of done при сохранении.

---

## 23. Future Evolution

### 23.1 Planned Extensions
Распределённое выполнение (узлы на разных машинах); GPU-узлы; Conditional Dynamic DAG (топология, меняющаяся во время выполнения — потребует пересмотра WF-INVARIANT-001 через Evolution Rules Vision); Workflow as Code (компиляция в Rust/WASM); Streaming-first оптимизация.

### 23.2 Backward Compatibility Promise
Workflow v1.x выполняется на Engine v10.x (миграция/compatibility layer). Plugin API v1.x поддерживается в Engine v10.x. Формат `.dfworkflow` v1.x читается всеми будущими версиями.

---

## 24. Governance

### 24.1 Adding New Node Types to Core
Критерии: узел реализует фундаментальную структурную логику (условия, ограниченные циклы, слияние) — не классифицируемую как категория Operation; не может быть реализован как Plugin без доступа к внутренностям Engine; прошёл полный цикл тестирования.
Процесс: RFC → Review (2+ архитектора) → Implementation → Testing → Documentation → Release.

### 24.2 Plugin Nodes
Любой разработчик создаёт новую Operation через Workflow/Operation SDK — не новый `NodeType` (§1 согласование). Регистрируется в Operation Registry. Проходит ту же Graph Validation, что Core-узел (WF-INVARIANT-034). Выполняется в песочнице, если не verified.

---

# OUTPUT QUALITY GATES — Проверка

1. **Полнота законов:** 35 WF-LAW сформулированы, трассированы к CORE-LAW/OP-LAW/Vision/Bible (раздел 2). ✅
2. **Полнота инвариантов:** 35 WF-INVARIANT сформулированы (раздел 21). ✅
3. **Полнота антипаттернов:** 45 Anti-Patterns сформулированы (раздел 22). ✅
4. **Полнота модели:** Graph, Node, Port, Edge, Execution, Serialization, Debugging — все описаны (разделы 4–5, 6, 10, 12). ✅
5. **Полнота стратегий:** Eager, Lazy, Incremental, Streaming, Parallel определены (раздел 6.3). ✅
6. **Трассируемость:** каждый WF-LAW ссылается на CORE-LAW/OP-LAW/ARCH-CONSTRAINT/Vision Law/Product Bible FR. ✅
7. **Непротиворечивость:** явное согласование номенклатуры NodeType с Product Bible §11/Architecture §12 (раздел 1); удаление персистентного `NodeGroup` в согласии с UI/UX §10 и Architecture §42 (раздел 4.2); Collaboration Readiness явно помечена Reserved/Not Activated в согласии с Product Bible §14 Out of Scope (раздел 16); Trust Levels переиспользованы из Operation Engine §14.1 (раздел 17.1). ✅
8. **Реализуемость:** контракты `Workflow`, `Graph`, `Node`, `NodeBehavior`, `ExecutionPlan` достаточны для реализации архитектором без дополнительных вопросов. ✅
9. **Тестируемость:** Test Pyramid (раздел 18), Golden/Replay/Property тесты определены; Workflow тестируется как изолированная сущность (пример §18.2). ✅

Документ готов.
