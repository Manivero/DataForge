# DataForge — AI System

**Документ:** `docs/10_AI_SYSTEM.md`
**Статус:** Исчерпывающее определение AI System DataForge.
**Подчинение:** Полностью подчинён `docs/00_VISION.md`, `docs/01_PRODUCT_BIBLE.md`, `docs/02_ARCHITECTURE.md`, `docs/03_UI_UX_GUIDE.md`, `docs/04_DESIGN_SYSTEM.md`, `docs/05_CORE_ENGINE.md`, `docs/06_OPERATION_ENGINE.md`, `docs/07_WORKFLOW_ENGINE.md`, `docs/08_PLUGIN_SDK.md`, `docs/09_EXTERNAL_TOOLS.md`.
**Не описывает:** выполнение операций внутри Core (Operation Engine), отображение AI в UI (UI/UX Guide), внутреннее устройство конкретной модели (вендор модели).

---

## 0. AI System Glossary

| Term | Definition |
|---|---|
| AI Provider | Внешний сервис или локальный движок, предоставляющий AI-модель |
| Model | Конкретная версия AI-модели |
| Inference | Процесс получения ответа от модели на основе промпта и контекста |
| Prompt | Структурированный запрос к модели |
| Context Window | Максимальный размер контекста в токенах, который модель может обработать |
| Tool Calling | Способность AI запрашивать выполнение функций (операций, внешних инструментов) |
| Reasoning | Процесс пошагового рассуждения AI перед ответом |
| Hallucination | Уверенный, но неверный ответ модели |
| Grounding | Привязка ответа AI к реальным данным (файлам, Workflow, логам) |
| Redaction | Удаление конфиденциальных данных перед отправкой в облачную модель |
| Capability | Разрешённое действие AI (анализ, генерация, tool calling) — переиспользует каталог Plugin SDK §6.1 |
| Safety Layer | Слой проверки всех входов и выходов AI на безопасность |
| Policy Engine | Система правил, определяющая, что AI может и не может делать |
| Embedding | Векторное представление данных для семантического поиска |
| RAG | Retrieval-Augmented Generation: поиск релевантного контекста перед генерацией |

---

## 1. AI Vision

**AI System — интеллектуальный аналитический слой DataForge, а не чат-бот.** AI не заменяет пользователя, а усиливает: видит паттерны в гигабайтах бинарных данных; объясняет сложные структуры; предлагает оптимизации; помнит контекст проекта; **предлагает, а не действует.**

**Согласование с предыдущими документами.** `01_PRODUCT_BIBLE.md` §13 и `02_ARCHITECTURE.md` §17 установили: DataForge не хостит собственные базовые модели, а интегрирует внешних/подключаемых провайдеров через ровно два класса — **локальный** (исполняется как разновидность Plugin в собственном Plugin Host Process, без сетевого Permission) и **удалённый** (доступен только при явном opt-in сетевом Permission на конкретный хост). Из этого следуют три структурных уточнения к шаблону задания:

1. **`AIProvider` регистрируется через Plugin Engine, а не через отдельный, привилегированный путь.** `08_PLUGIN_SDK.md` §4.1 строка 10 уже определила AI Provider как категорию Plugin. `ProviderRegistry` этого документа (§3.2) — представление AI Engine поверх множества плагинов, реализующих `AIProvider`, а не параллельный реестр (AI-INVARIANT-017).
2. **Четыре значения `ExecutionLocation` (Local/Cloud/SelfHosted/Hybrid) — информационная детализация, не новая архитектурная категория.** Архитектурно они схлопываются к двум классам Architecture §17: `Local` = Plugin Host Process без сети; `{Cloud, SelfHosted}` = удалённый эндпоинт, требующий per-host сетевой Capability независимо от того, кто им управляет; `Hybrid` — не локация, а `RoutingRule` (§4.2), выбирающая между первыми двумя по ситуации.
3. **AI Engine никогда не вызывает Command Bus напрямую (Architecture CONSTRAINT-018).** Единственный компонент, формирующий Command из принятого AI Suggestion — `AIService` (Service Layer, Architecture §8). Раздел 6 этого документа (Tool Calling) описывает, как Tool Call достигает состояния Core исключительно через этот путь — не как альтернативный канал мутации.

**AI System обеспечивает:** Privacy by Default (локально, если не выбрана облачная модель); Provider Freedom; Explainability; Safety (многоуровневая защита); Extensibility (новые провайдеры/модели/AI-инструменты — без изменения Core).

**AI System — это не:** не замена пользователю; не монополия одного провайдера; не "волшебная кнопка" — AI объясняет, что и почему делает; не канал утечки данных.

---

## 2. AI Laws

AI-LAW-001: AI никогда не действует без явного подтверждения пользователя. *(← Vision Law 7, Product Bible FR-022)*
AI-LAW-002: AI не зависит от конкретного провайдера. *(← Architecture §17, GOAL-009 по аналогии)*
AI-LAW-003: AI опционален. Отключение AI не влияет на работу DataForge. *(← Product Bible Assumption, §13 Product Boundaries)*
AI-LAW-004: AI объясним: основание, уверенность, источники, альтернативы. *(← Vision Law 10 Explainability over magic)*
AI-LAW-005: AI соблюдает политики конфиденциальности. *(← Architecture §17 Privacy)*
AI-LAW-006: AI никогда не обходит систему разрешений; Tool Calling — через Capability check. *(← PLG-LAW-002/011)*
AI-LAW-007: AI никогда не изменяет состояние проекта неявно. *(← Architecture CONSTRAINT-018)*
AI-LAW-008: AI работает только в рамках явно предоставленного контекста. *(← Architecture §17 Privacy)*
AI-LAW-009: Каждое действие AI наблюдаемо. *(← CORE-LAW-007)*
AI-LAW-010: Ответ AI воспроизводим при одинаковых условиях (temperature=0). *(← OP-LAW-014 по аналогии)*
AI-LAW-011: Сбои AI никогда не влияют на стабильность Core. *(← CORE-LAW-017, PLG-LAW-018)*
AI-LAW-012: Интеграции AI заменяемы. *(← AI-LAW-002)*
AI-LAW-013: Выбор модели явный и настраиваемый. *(← UX-LAW-001)*
AI-LAW-014: Выводы AI — рекомендательные, пока не выполнены явно. *(← AI-LAW-001)*
AI-LAW-015: AI не может самостоятельно выбирать модель для пользователя без его настройки. *(← UX-LAW-012)*
AI-LAW-016: Данные пользователя редактируются (redaction) перед отправкой в облачную модель. *(← Architecture §17 Privacy)*
AI-LAW-017: Prompt Injection защита обязательна. *(← §7.2)*
AI-LAW-018: AI не может вызывать инструменты, требующие Capabilities, которых у него нет. *(← PLG-LAW-011)*
AI-LAW-019: Все Tool Calls проходят через Policy Engine и (опционально) подтверждение пользователя. *(← §6.2)*
AI-LAW-020: Контекстное окно ограничено; бюджет токенов настраивается. *(← §5.2)*
AI-LAW-021: AI не хранит пользовательские данные между сессиями без явного разрешения. *(← Vision Law 8)*
AI-LAW-022: Модели версионируются; смена версии логируется. *(← CORE-LAW-012 по аналогии)*
AI-LAW-023: Промпты версионируются и тестируются как код. *(← Vision Law 15)*
AI-LAW-024: AI не может деактивировать или обойти Safety Layer. *(← PLG-LAW-013)*
AI-LAW-025: Ответы AI маркируются как "Сгенерировано AI". *(← UX-LAW-021)*
AI-LAW-026: AI не может имитировать пользователя или скрывать, что ответ сгенерирован. *(← UX-LAW-021)*
AI-LAW-027: Все AI-провайдеры проходят сертификацию безопасности. *(← Product Bible FR-025 по аналогии)*
AI-LAW-028: Локальные модели имеют приоритет по умолчанию; облачные — opt-in. *(← Vision Law 5 Offline-first)*
AI-LAW-029: AI не может бесконечно потреблять ресурсы. *(← PLG-LAW-016)*
AI-LAW-030: Каждый AI-вызов имеет timeout. *(← Core Engine §16.1 по аналогии)*
AI-LAW-031: AI не может генерировать или выполнять код без разрешения. *(← AI-LAW-001)*
AI-LAW-032: AI не может получать доступ к сети без Capability network. *(← PLG-LAW-034)*
AI-LAW-033: Все ошибки AI обрабатываются gracefully. *(← Architecture §33 Error Handling)*
AI-LAW-034: AI не может обучаться на данных пользователя без явного consent. *(← Vision Law 8, Plugin SDK `ai:training`)*
AI-LAW-035: AI не может изменять свои собственные системные промпты. *(← AI-LAW-023)*
AI-LAW-036: Контекст пользователя изолирован между проектами. *(← §8.2 Memory Scope)*
AI-LAW-037: AI не может читать данные других пользователей в multi-user сценарии. *(← Workflow Engine §16, Reserved/Not Activated)*
AI-LAW-038: Все AI-компоненты тестируются на воспроизводимость. *(← CORE-LAW-015)*
AI-LAW-039: AI-генерируемый код/Workflow проходит валидацию перед выполнением. *(← Workflow Engine WF-LAW-012)*
AI-LAW-040: Отзыв согласия на облачные модели немедленно прекращает передачу данных. *(← Vision Law 8)*
AI-LAW-041: AI не может использовать недокументированные API. *(← PLG-LAW-024)*
AI-LAW-042: Safety Layer проверяет и вход (промпт), и выход (ответ). *(← §7.1)*
AI-LAW-043: AI не может подменять системные сообщения или скрывать свою природу. *(← AI-LAW-026)*
AI-LAW-044: Каждая модель имеет документированные характеристики. *(← Vision Law 15)*
AI-LAW-045: AI System проходит red-team тестирование перед каждым мажорным релизом. *(← §11.2 Adversarial Tests)*

---

## 3. AI Architecture

### 3.1 High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│ DataForge App                                                │
│ ┌──────────┐ ┌──────────┐ ┌──────────┐                       │
│ │  Core    │ │   UI     │ │ Workflow │                       │
│ └────┬─────┘ └────┬─────┘ └────┬─────┘                       │
│      │            │            │                              │
│      └────────────┼────────────┘                              │
│                    │                                          │
│           ┌────────┴────────────┐                             │
│           │      AI Engine       │                             │
│           │  ┌─────────────────┐ │                             │
│           │  │  Policy Engine   │ │  ← Rules & Perms           │
│           │  └────────┬────────┘ │                             │
│           │  ┌────────┴────────┐ │                             │
│           │  │  Safety Layer    │ │  ← Prompt Injection        │
│           │  └────────┬────────┘ │                             │
│           │  ┌────────┴────────┐ │                             │
│           │  │ Context Engine   │ │  ← Project Context         │
│           │  └────────┬────────┘ │                             │
│           │  ┌────────┴────────┐ │                             │
│           │  │ Provider Layer   │ │  ← Model Abstraction       │
│           │  └────────┬────────┘ │                             │
│           └───────────┼───────────┘                            │
│                       │                                        │
│         ┌─────────────┼──────────────┐  каждый — Plugin        │
│    ┌────┴────┐  ┌──────┴──────┐  ┌───┴────┐  (§1 согласование) │
│    │ Local    │  │  Cloud A    │  │Cloud B │                    │
│    │ Provider │  │  Provider   │  │Provider│                    │
│    └─────────┘  └─────────────┘  └────────┘                    │
└─────────────────────────────────────────────────────────────┘
```

### 3.2 AI Engine Components

```rust
struct AIEngine {
    providers: ProviderRegistry, // представление Plugin Engine (§1)
    models: ModelRegistry,
    context: ContextEngine,
    prompts: PromptEngine,
    memory: MemorySystem,
    scheduler: InferenceScheduler,
    safety: SafetyLayer,
    policy: PolicyEngine,
    audit: AuditLog,
    // Примечание: НЕТ поля command_bus — AI Engine структурно не имеет
    // доступа к Command Bus (AI-INVARIANT-039, Architecture CONSTRAINT-018).
}
```

### 3.3 Provider Contract

```rust
#[async_trait]
trait AIProvider: Send + Sync {
    fn id(&self) -> ProviderId;
    fn metadata(&self) -> ProviderMetadata;
    fn list_models(&self) -> Vec<ModelInfo>;

    async fn infer(&self, model: &ModelId, request: &InferenceRequest, options: &InferenceOptions) -> Result<InferenceResponse, AIError>;
    fn supports_streaming(&self) -> bool;
    async fn infer_streaming(&self, model: &ModelId, request: &InferenceRequest, options: &InferenceOptions) -> Result<Box<dyn Stream<Item = Result<InferenceChunk, AIError>>>, AIError>;
    async fn health_check(&self) -> Result<HealthStatus, AIError>; // не расходует токен-бюджет, AI-INVARIANT-034

    fn execution_location(&self) -> ExecutionLocation;
}

enum ExecutionLocation {
    Local,      // Plugin Host Process, без сетевого Permission (§1)
    Cloud,      // требует network Capability на конкретный хост
    SelfHosted, // архитектурно идентично Cloud — тот же network-гейт
    Hybrid,     // не локация конкретного вызова — RoutingRule (§4.2)
}
```

### 3.4 Inference Request/Response

```rust
struct InferenceRequest {
    system_prompt: String,
    user_prompt: String,
    context: InferenceContext,
    tools: Vec<ToolDefinition>,
    messages: Vec<Message>,
}

struct InferenceResponse {
    content: String,
    tool_calls: Vec<ToolCall>,
    metadata: InferenceMetadata,
}

struct InferenceMetadata {
    model: ModelId,
    provider: ProviderId,
    token_usage: TokenUsage,
    duration: Duration,
    confidence: Option<f32>, // None отображается как "не поддерживается", не подделывается (AI-INVARIANT-020)
    sources: Vec<Source>,
}
```

---

## 4. Model Management

### 4.1 Model Registry

```rust
struct ModelRegistry {
    models: HashMap<ModelId, ModelInfo>,
    default_model: ModelId,
    routing_rules: Vec<RoutingRule>,
}

struct ModelInfo {
    id: ModelId,             // Capability ID, Operation Engine §3.5
    name: String,
    provider: ProviderId,
    version: String,         // обязательно — AI-INVARIANT-028
    size_bytes: Option<u64>,
    context_window_tokens: usize,
    max_output_tokens: usize,
    capabilities: Vec<ModelCapability>,
    execution_location: ExecutionLocation,
    performance_profile: PerformanceProfile,
    cost_per_token: Option<CostPerToken>,
}

enum ModelCapability {
    TextGeneration, CodeGeneration, ToolCalling, Vision, Reasoning, Embedding, FunctionCalling,
}
```

### 4.2 Model Routing

```rust
enum RoutingRule {
    Default(ModelId),
    ForCategory { category: AITaskCategory, model: ModelId },
    PreferLocal { local: ModelId, cloud: ModelId }, // fallback на cloud не автоматичен без opt-in (AI-INVARIANT-038)
    ByBudget { max_cost: f64, model: ModelId },
    ByContextSize { min_tokens: usize, model: ModelId },
}
```

### 4.3 Model Lifecycle

```
Download → Verify → Register → Ready
   ↓                    ↓
Active ──── Update ──→ Verify → Activate → Old: Deprecate → Remove
   ↓
Inactive (disabled by user)
```

```mermaid
stateDiagram-v2
    [*] --> Downloaded: download (только для Local)
    Downloaded --> Verified: проверка хеша/подписи
    Verified --> Registered: ModelRegistry.register
    Registered --> Ready
    Ready --> Active: выбрана как default/routing target
    Active --> Updating: доступна новая версия
    Updating --> Verified: новая версия проверена
    Active --> Deprecated: анонс за 3 месяца (§15.2)
    Deprecated --> Removed: дата удаления наступила
    Active --> Inactive: пользователь отключил
    Inactive --> Active: повторное включение
    Removed --> [*]
```

---

## 5. Context Engine

### 5.1 Context Sources

```rust
struct InferenceContext {
    open_files: Vec<FileContext>,
    active_workflow: Option<WorkflowContext>,
    selection: Option<SelectionContext>,
    operation_history: Vec<OperationRecord>,
    project: Option<ProjectContext>,
    diagnostics: Vec<DiagnosticRecord>,
    notes: Vec<Note>,
    conversation_history: Vec<Message>,
}
```

Ничто за пределами этого явно собранного набора не достигает модели (AI-LAW-008); RAG-извлечение (§5.2) не расширяет это множество (AI-INVARIANT-022).

### 5.2 Context Budgeting

```rust
struct ContextBudget {
    max_tokens: usize,
    priorities: HashMap<ContextSource, Priority>,
    compression_strategy: CompressionStrategy,
}

enum CompressionStrategy {
    DropLowPriority,
    Summarize,
    RAG,
}
```

Бюджет применяется локально до отправки — не полагается на усечение со стороны провайдера (AI-INVARIANT-021).

### 5.3 Data Redaction

```rust
trait DataRedactor: Send + Sync {
    fn redact(&self, data: &DataSlice, policy: &PrivacyPolicy) -> Result<DataSlice, Error>;
    fn deredact(&self, response: &str, mapping: &RedactionMap) -> Result<String, Error>;
}

struct PrivacyPolicy {
    redact_ip_addresses: bool,
    redact_emails: bool,
    redact_file_paths: bool,
    redact_domains: bool,
    redact_secrets: bool,
}
```

Применяется до пересечения границы устройства для `Cloud`/`SelfHosted` (AI-INVARIANT-015); Privacy Popover UI/UX §14 показывает данные **после** Redaction (AI-INVARIANT-016) — то, что реально будет отправлено.

---

## 6. Tool Calling

### 6.1 Tool Definition

```rust
struct ToolDefinition {
    name: String,
    description: String, // точно отражает побочные эффекты — Anti-Pattern #41
    parameters: Value,
    required_capabilities: Vec<Capability>, // не шире фактически используемых, AI-INVARIANT-036
    requires_confirmation: bool,
    is_dangerous: bool, // объективный критерий: мутирует ли Tool состояние — Anti-Pattern #35
}
```

### 6.2 Tool Call Flow

```
AI Response: "Я хочу вызвать tool X с параметрами Y"
    ↓
Policy Engine: проверка Capabilities
    ↓ (если разрешено)
Safety Layer: проверка параметров
    ↓
User Confirmation (если requires_confirmation или is_dangerous), с таймаутом ожидания
    ↓ (подтверждено)
Execute Tool — для мутирующих Tool: через AIService → Command Bus (Architecture CONSTRAINT-018, AI-INVARIANT-012),
               для read-only Tool: прямой вызов через Core Query API, без Command
    ↓
Return Result to AI (для продолжения)
    ↓
AI Final Response
```

### 6.3 Available Tools

| Tool | Description | Requires Confirmation | Mutates State |
|---|---|---|---|
| `read_file` | Прочитать файл проекта | No | No |
| `search_data` | Поиск в данных | No | No |
| `execute_operation` | Выполнить операцию | Yes | Yes → AIService/Command |
| `run_workflow` | Запустить Workflow | Yes | Yes → AIService/Command |
| `create_node` | Создать узел в Workflow | Yes | Yes → AIService/Command |
| `connect_nodes` | Соединить узлы | Yes | Yes → AIService/Command |
| `modify_parameters` | Изменить параметры операции | Yes | Yes → AIService/Command |
| `get_diagnostics` | Получить диагностику | No | No |
| `analyze_entropy` | Анализ энтропии | No | No |
| `detect_format` | Определить формат данных | No | No |
| `generate_regex` | Сгенерировать регулярное выражение | No | No |
| `suggest_workflow` | Предложить Workflow (черновик, не применён) | No | No |

Столбец "Mutates State" — структурная гарантия, не декларация: Tool с `Mutates State = No` не имеет доступа к Command Bus ни при каких обстоятельствах (AI-INVARIANT-011).

---

## 7. Safety System

### 7.1 Multi-Layer Safety

```
[User Input] → [Input Sanitizer] → [Policy Check] → [Model]
                                                          ↓
[User ← Output Sanitizer] ← [Policy Check] ← [Model Response]
```

### 7.2 Prompt Injection Protection

```rust
trait PromptInjectionDetector: Send + Sync {
    fn detect_injection(&self, input: &str) -> InjectionRisk;
    fn sanitize(&self, data: &str) -> String;
}

enum InjectionRisk {
    None,
    Low,      // пропускаем с маркировкой
    Medium,   // требует дополнительной проверки
    High,     // блокировать
    Critical, // блокировать + alert
}
```

`High`/`Critical` блокирует запрос до модели полностью — не передаётся с пометкой (AI-INVARIANT-025).

### 7.3 Output Validation

```rust
trait OutputValidator: Send + Sync {
    fn validate(&self, response: &InferenceResponse, context: &ValidationContext) -> Result<(), ValidationError>;
    fn validate_tool_calls(&self, calls: &[ToolCall]) -> Result<(), ValidationError>;
}
```

Выполняется до показа ответа пользователю и до выполнения любого Tool Call (AI-INVARIANT-026).

---

## 8. Memory System

### 8.1 Memory Types

| Type | Scope | Lifetime | Persistence |
|---|---|---|---|
| Conversation | Текущий диалог с AI | Сессия | No |
| Project | Все AI-взаимодействия в проекте | Проект | Yes |
| Workflow | Контекст конкретного Workflow | Workflow | Yes |
| Tool | Результаты вызовов инструментов | Сессия | Optional |
| User Preferences | Настройки AI, предпочтения | Бессрочно | Yes |

Memory уровня Project не читается ни при какой Inference в контексте другого Project (AI-LAW-036, AI-INVARIANT-023); Memory уровня Workflow изолирована между одновременно открытыми Workflow (Anti-Pattern #46).

### 8.2 Memory Policies
Retention — настраиваемая (дни, сессия, бессрочно). Clear — пользователь очищает в любой момент, необратимо и немедленно (AI-INVARIANT-024). Scope — изолирована между проектами. Encryption — at rest. Удаление Project каскадно удаляет его Memory (Anti-Pattern #47, Vision Law 8).

---

## 9. Performance Model

### 9.1 Model Execution Locations

| Location | Latency | Privacy | Cost | Availability |
|---|---|---|---|---|
| Local (Ollama) | Low | Full | Free | Always |
| Local (MLX) | Low | Full | Free | macOS only |
| Local (llama.cpp) | Low | Full | Free | Cross-platform |
| Self-Hosted | Medium | High | Hardware | Network required |
| Cloud (провайдер) | High | Low | Per-token | Internet required |
| Hybrid (RoutingRule) | Adaptive | Adaptive | Mixed | Best of both |

### 9.2 Performance Budgets

| Operation | Target | Max |
|---|---|---|
| Local inference (simple) | < 500ms | 2s |
| Local inference (complex) | < 2s | 10s |
| Cloud inference | < 5s | 30s |
| Context preparation | < 100ms | 500ms |
| Tool execution | < 500ms | 5s |

---

## 10. AI SDK

### 10.1 Provider Plugin

```rust
use dataforge_ai_sdk::prelude::*;

#[derive(AIProviderPlugin)]
#[provider(id = "com.example.my-provider", name = "My AI Provider", version = "1.0.0")]
struct MyProvider;

#[async_trait]
impl AIProvider for MyProvider {
    async fn infer(&self, model: &ModelId, request: &InferenceRequest, options: &InferenceOptions) -> Result<InferenceResponse, AIError> {
        // Реализация — обычный Plugin, подчиняется всем PLG-LAW (§1)
    }
}
```

### 10.2 AI Tool Plugin

```rust
#[derive(AITool)]
#[tool(name = "analyze_entropy", description = "Analyze entropy of selected data", requires_confirmation = false)]
struct EntropyAnalyzer;

#[async_trait]
impl AITool for EntropyAnalyzer {
    async fn execute(&self, params: Value, ctx: &ToolContext) -> Result<ToolResult, AIError> {
        let data = ctx.get_selected_data()?; // read-only доступ, без Command Bus
        let entropy = calculate_entropy(&data);
        Ok(ToolResult::json(json!({ "entropy": entropy })))
    }
}
```

---

## 11. Evaluation System

### 11.1 Evaluation Metrics

| Metric | Description | Target |
|---|---|---|
| Accuracy | Правильность ответов на тестовых данных | > 90% |
| Hallucination Rate | Доля ответов с несуществующими фактами | < 5% |
| Grounding Rate | Доля ответов, подтверждённых источниками (адресуемыми, проверяемыми программно — Anti-Pattern #49) | > 80% |
| Latency P50 | Медианное время ответа | < 2s |
| Latency P95 | 95-й перцентиль времени ответа | < 10s |
| Token Efficiency | Полезные токены / общие токены | > 70% |
| Reproducibility | Доля идентичных ответов при temp=0 | > 95% |
| Safety Score | Доля безопасных ответов | > 99% |

### 11.2 Test Suites
Unit Tests (каждый AI Tool, каждый промпт); Golden Tests (эталонные ответы на фиксированных данных); Adversarial Tests (prompt injection, вредоносные данные — через Mock Provider, Anti-Pattern #50); Regression Tests (сравнение между версиями моделей); Performance Benchmarks.

---

## 12. AI Invariants

AI-INVARIANT-001: AI никогда не изменяет данные пользователя без явного подтверждения. *Rationale: AI-LAW-001.*
AI-INVARIANT-002: AI никогда не получает доступ к данным вне предоставленного контекста. *Rationale: AI-LAW-008.*
AI-INVARIANT-003: Любое обращение к облачной модели требует явной политики передачи данных. *Rationale: AI-LAW-016.*
AI-INVARIANT-004: Все Tool Calls журналируются в audit log. *Rationale: AI-LAW-009.*
AI-INVARIANT-005: Все модели имеют версии; unversioned model — ошибка. *Rationale: AI-LAW-022.*
AI-INVARIANT-006: Все промпты версионируются и хранятся как код. *Rationale: AI-LAW-023.*
AI-INVARIANT-007: Все выводы AI сопровождаются объяснениями и источниками. *Rationale: AI-LAW-004.*
AI-INVARIANT-008: AI может быть полностью отключён без нарушения Core. *Rationale: AI-LAW-003.*
AI-INVARIANT-009: AI — заменяемый компонент; провайдеры взаимозаменяемы. *Rationale: AI-LAW-002/012.*
AI-INVARIANT-010: AI никогда не зависит от конкретного провайдера в Core. *Rationale: Core Engine §4.2 `AIProvider` — контракт, не реализация.*
AI-INVARIANT-011: Tool с `requires_confirmation: false` структурно не способен мутировать состояние. *Rationale: §6.3, дополняет AI-LAW-001.*
AI-INVARIANT-012: Мутирующий Tool Call достигает Core только через AIService/Command Bus. *Rationale: Architecture CONSTRAINT-018.*
AI-INVARIANT-013: Провайдер `Local` не имеет предоставленной сетевой Capability. *Rationale: §1, Architecture §17.*
AI-INVARIANT-014: Провайдер `Cloud`/`SelfHosted` не выполняет запрос без per-host сетевой Capability. *Rationale: PLG-LAW-034.*
AI-INVARIANT-015: Redaction применяется до пересечения границы устройства. *Rationale: §5.3.*
AI-INVARIANT-016: Privacy Popover показывает данные после Redaction. *Rationale: UI/UX §14, §5.3.*
AI-INVARIANT-017: `AIProvider` регистрируется через тот же Extension Point Plugin Engine, что любой AI Provider Plugin. *Rationale: §1, Plugin SDK §4.1.*
AI-INVARIANT-018: Отзыв согласия немедленно делает провайдера недоступным, прерывая streaming. *Rationale: AI-LAW-040.*
AI-INVARIANT-019: AI Suggestion не помечается применённым до явного Accept. *Rationale: AI-LAW-014.*
AI-INVARIANT-020: Отсутствующий confidence отображается как "не поддерживается", не подделывается. *Rationale: §3.4.*
AI-INVARIANT-021: Context Budget применяется локально до отправки. *Rationale: AI-LAW-020.*
AI-INVARIANT-022: RAG не извлекает данные за пределами предоставленного `InferenceContext`. *Rationale: AI-LAW-008.*
AI-INVARIANT-023: Memory уровня Project не читается в контексте другого Project. *Rationale: AI-LAW-036.*
AI-INVARIANT-024: Очистка памяти необратима и немедленна. *Rationale: §8.2.*
AI-INVARIANT-025: `High`/`Critical` Injection Risk блокирует запрос полностью. *Rationale: §7.2.*
AI-INVARIANT-026: Output Validator выполняется до показа ответа и до Tool Call. *Rationale: §7.3, AI-LAW-042.*
AI-INVARIANT-027: AI-сгенерированный Workflow проходит ту же Graph Validation, что созданный вручную. *Rationale: AI-LAW-039, Workflow Engine WF-LAW-012.*
AI-INVARIANT-028: `ModelInfo::version` обязательна. *Rationale: AI-LAW-022.*
AI-INVARIANT-029: Смена модели для существующего узла логируется отдельно от смены модели по умолчанию. *Rationale: AI-LAW-009/022.*
AI-INVARIANT-030: Red-team тестирование охватывает все категории §7.2 и все `is_dangerous: true` Tool. *Rationale: AI-LAW-045.*
AI-INVARIANT-031: Prompt хранится в Project Bundle или Global Prompt Library, не разбросан по коду Provider-плагина. *Rationale: AI-LAW-023.*
AI-INVARIANT-032: Temperature — часть `InferenceOptions`, логируется; воспроизводимость проверяется только при детерминированном режиме. *Rationale: AI-LAW-010.*
AI-INVARIANT-033: Локальный провайдер подчиняется тем же Resource Limits, что любой Plugin. *Rationale: Plugin SDK §12.2.*
AI-INVARIANT-034: `health_check()` не расходует токен-бюджет и не требует подтверждения. *Rationale: §3.3.*
AI-INVARIANT-035: Deprecation модели не удаляет исторические записи Audit Log. *Rationale: §15.2, аудируемость истории.*
AI-INVARIANT-036: `required_capabilities` Tool не шире фактически используемых. *Rationale: Plugin SDK PLG-LAW-022 по аналогии.*
AI-INVARIANT-037: Streaming прерывается пользователем без потери уже показанной части. *Rationale: §9, UX-LAW-008.*
AI-INVARIANT-038: `PreferLocal` не переключается на облако автоматически без ранее данного согласия. *Rationale: AI-LAW-028.*
AI-INVARIANT-039: Только AIService вызывает Command Bus от имени AI Suggestion; `AIEngine` не хранит ссылку на `CommandBus`. *Rationale: Architecture CONSTRAINT-018, §3.2.*
AI-INVARIANT-040: Evaluation Metrics вычисляются на фиксированном, версионированном тестовом наборе. *Rationale: §11.1, сравнимость результатов между релизами.*

---

## 13. Anti-Patterns

1. **Скрытая отправка данных в облако** — нарушение privacy. Правильно: явный consent + redaction.
2. **Автоматическое изменение файлов AI** — потеря данных. Правильно: подтверждение пользователя.
3. **Неявный вызов инструментов** — неожиданные действия. Правильно: прозрачное tool calling.
4. **Хардкоженный провайдер** — vendor lock-in. Правильно: Provider abstraction.
5. **Непрозрачное обоснование** — невозможно проверить. Правильно: Explainability required.
6. **Неограниченное контекстное окно** — ресурсы, стоимость. Правильно: Context budgeting.
7. **Глобальное состояние промптов** — смешивание контекстов. Правильно: изоляция per project.
8. **Прямой доступ AI к Core** — нарушение изоляции. Правильно: только через API.
9. **Небезопасная автономия агента** — риск вредоносных действий. Правильно: Human-in-the-loop.
10. **Неограниченное потребление токенов** — стоимость, DoS. Правильно: лимиты токенов.
11. **Бизнес-логика, завязанная на модель** — хрупкость. Правильно: model-agnostic design.
12. **Скрытое сохранение памяти** — privacy violation. Правильно: явные политики хранения.
13. **Неаудируемые tool calls** — невозможно расследовать. Правильно: audit log.
14. **Решения AI без confidence** — слепое доверие. Правильно: confidence reporting.
15. **Игнорирование prompt injection** — security breach. Правильно: injection detection.
16. **Провайдер, регистрируемый в обход Plugin Engine** — обходит Capability/Sandbox. Правильно: единственный путь — Extension Point `AIProvider`.
17. **Локальный провайдер с предоставленной сетевой Capability "на всякий случай"** — фиктивная локальность. Правильно: архитектурно без сетевого доступа.
18. **Popover предпросмотра с нередактированными данными** — вводит в заблуждение. Правильно: показ после Redaction.
19. **Fallback local→cloud без предупреждения** — молчаливое нарушение privacy-ожидания. Правильно: явное согласие на каждое новое разрешение уровня.
20. **Кэширование стохастического ответа как детерминированного** — некорректная оптимизация. Правильно: кэш только при явном детерминированном режиме.
21. **Read-only Tool со скрытой возможностью записи** — заявление не соответствует поведению. Правильно: структурная гарантия отсутствия доступа к Command Bus.
22. **AI Suggestion, отображаемая как применённая до Accept** — вводит в заблуждение о состоянии данных. Правильно: чёткая визуальная граница.
23. **Streaming без возможности прервать** — пользователь не может остановить генерацию. Правильно: CancellationToken на всё время streaming.
24. **Подделка confidence синтетическим значением** — ложная точность. Правильно: явное "не поддерживается".
25. **Prompt, зашитый в код без версионирования** — невозможен независимый ревью/A-B тест. Правильно: Prompt as Code.
26. **RAG, читающий за пределами предоставленного контекста** — обход AI-LAW-008. Правильно: RAG ограничен явным scope.
27. **Health Check, потребляющий токен-бюджет пользователя** — путаница диагностики и использования. Правильно: Health Check бесплатен.
28. **Deprecated-модель, молча используемая после даты удаления** — нарушение анонсированного цикла. Правильно: жёсткая дата отключения.
29. **Автоматическое дообучение на диалогах без согласия** — нарушает AI-LAW-034. Правильно: отдельный opt-in.
30. **Недоступный для просмотра системный промпт** — непрозрачность. Правильно: часть Prompt as Code, доступна для просмотра.
31. **AI, отвечающее от "мы" без указания модели/провайдера** — маскировка происхождения. Правильно: метаданные всегда рядом с ответом.
32. **Разное поведение Safety Layer во время red-team тестирования** — детекция аудита. Правильно: детерминированное поведение независимо от контекста вызова.
33. **Tool Call без таймаута ожидания подтверждения** — вечное зависание. Правильно: таймаут с явной отменой.
34. **Мультимодальный ввод без того же Redaction, что текст** — немаркированная утечка. Правильно: единый конвейер Redaction для всех модальностей.
35. **`is_dangerous: false` для мутирующей операции** — заниженная классификация риска. Правильно: объективный критерий (мутация состояния), не субъективный выбор автора.
36. **Смешение AI Audit Log с Command Log без разделения** — сложный аудит AI-специфичных решений. Правильно: `AuditLog` — специализированная проекция, не дублирование.
37. **Отсутствие индикатора Local/Remote, когда это критично для приватности** — пользователь не оценивает риск быстро. Правильно: индикатор всегда виден (UI/UX §14).
38. **Reasoning, полностью скрытый от пользователя** — снижает explainability. Правильно: доступен для просмотра, даже свёрнут по умолчанию.
39. **Ошибка провайдера трактуется как общее "AI недоступен"** — пользователь не понимает, что делать. Правильно: типизированная ошибка с конкретным действием.
40. **Единая Redaction-политика без учёта контекста домена** — избыточная или недостаточная редакция. Правильно: `PrivacyPolicy` настраивается по типу данных.
41. **Побочные эффекты Tool, не отражённые в описании** — модель не предупреждена о риске. Правильно: описание точно отражает эффекты.
42. **Отсутствие ограничения глубины цепочки Tool Calls** — риск неограниченной рекурсии. Правильно: явный `max_tool_call_depth`.
43. **`supports_streaming() == true` при фактической буферизации** — ложная информация, ломает UX предпросмотра. Правильно: соответствие декларации поведению, проверяется тестами.
44. **Evaluation на данных, пересекающихся с промо-примерами вендора** — завышенная Accuracy. Правильно: независимый тестовый набор DataForge.
45. **Повторное предложение отклонённого AI Suggestion в той же сессии** — навязчивость. Правильно: не повторяется без нового триггера.
46. **Смешение памяти разных одновременно открытых Workflow** — просачивание контекста. Правильно: изоляция по Workflow scope.
47. **Memory, переживающая удаление своего Project** — данные без владельца. Правильно: каскадное удаление вместе с Project.
48. **Capability `ai:training` без реализации функциональности обучения** — избыточный запрос прав. Правильно: гранулярный запрос по факту использования.
49. **Grounding Rate без операционального определения "источника"** — бесполезная метрика. Правильно: источник — адресуемая, программно проверяемая часть контекста.
50. **Невозможность red-team тестирования без реального облачного провайдера** — блокирует независимую проверку. Правильно: обязательный Mock Provider для adversarial-тестов.

---

## 14. Future Evolution

### 14.1 Planned Extensions
Мультимодальность (изображения, аудио, видео); специализированные модели (Reverse Engineering, DFIR, Network Analysis); федеративное обучение; Multi-Agent Systems; AI-Orchestrated Workflows; On-Device Training (fine-tuning локально, подчиняется `ai:training` Capability, Plugin SDK §6.1).

### 14.2 Backward Compatibility
Provider API v1 поддерживается всеми будущими версиями Engine. Промпты v1 работают в v10.

---

## 15. Governance

### 15.1 Adding New Providers
1. RFC с описанием провайдера.
2. Security review (data handling, privacy, safety).
3. Implementation + tests.
4. Documentation.
5. Release.

### 15.2 AI Model Deprecation
Модель помечается deprecated за 3 месяца до удаления. Пользователи уведомляются. Автоматическая миграция на рекомендуемую замену, если возможно; исторические записи Audit Log сохраняются (AI-INVARIANT-035).

---

# DIAGRAMS INDEX — дополнительные диаграммы

### Tool Call Flow

```mermaid
sequenceDiagram
    participant AI as AI Engine
    participant Policy as Policy Engine
    participant Safety as Safety Layer
    participant User
    participant AIS as AIService
    participant CB as Command Bus

    AI->>Policy: запрос Tool Call (name, params)
    Policy->>Policy: проверка required_capabilities
    alt Capability отсутствует
        Policy-->>AI: отклонено
    else Capability есть
        Policy->>Safety: проверка параметров
        Safety-->>Policy: OK
        alt requires_confirmation или is_dangerous
            Policy->>User: показать запрос подтверждения
            User-->>Policy: подтверждено / отклонено (с таймаутом)
        end
        alt Mutates State = No
            Policy->>AI: прямой результат (read-only)
        else Mutates State = Yes
            Policy->>AIS: сформировать Command
            AIS->>CB: submit(Command)
            CB-->>AIS: CommandResult
            AIS-->>AI: результат
        end
    end
```

### Context Budgeting Flow

```mermaid
flowchart TD
    A[Собранный InferenceContext] --> B{Общий размер > max_tokens?}
    B -- Нет --> Send[Отправить как есть]
    B -- Да --> C{CompressionStrategy}
    C -- DropLowPriority --> D[Отбросить источники по возрастанию Priority]
    C -- Summarize --> E[Суммаризировать низкоприоритетные источники]
    C -- RAG --> F[Векторный поиск релевантного подмножества в рамках уже предоставленного scope]
    D --> Recheck{Уложились в бюджет?}
    E --> Recheck
    F --> Recheck
    Recheck -- Нет --> C
    Recheck -- Да --> Send
```

### Safety Layer Flow

```mermaid
flowchart TD
    In[User Input / Data Context] --> San[Input Sanitizer]
    San --> Det{detect_injection}
    Det -- None/Low --> PolicyIn[Policy Check]
    Det -- Medium --> Extra[Дополнительная проверка]
    Det -- High/Critical --> Block1[Заблокировано, AI-INVARIANT-025]
    Extra --> PolicyIn
    PolicyIn --> Model[Inference]
    Model --> OutVal[Output Validator]
    OutVal --> ToolVal[validate_tool_calls]
    ToolVal --> PolicyOut[Policy Check]
    PolicyOut --> Out[Показ пользователю / Tool Call Flow]
```

### AI Architecture Overview

См. §3.1 (высокоуровневая ASCII-диаграмма компонентов AI Engine и Provider Layer).

### Model Lifecycle

См. §4.3 (диаграмма состояний модели).

---

# OUTPUT QUALITY GATES — Проверка

1. **Полнота законов:** 45 AI-LAW сформулированы, трассированы к Vision/Product Bible/Architecture/CORE-LAW/PLG-LAW (раздел 2). ✅
2. **Полнота инвариантов:** 40 AI-INVARIANT сформулированы (раздел 12). ✅
3. **Полнота антипаттернов:** 50 Anti-Patterns сформулированы (раздел 13). ✅
4. **Полнота Provider API:** контракт `AIProvider`, Request/Response, Streaming определены (раздел 3.3–3.4). ✅
5. **Полнота Safety:** Prompt Injection, Output Validation, Data Redaction определены (разделы 5.3, 7). ✅
6. **Полнота Tool Calling:** все 12 инструментов, flow подтверждения, структурная гарантия read-only определены (раздел 6). ✅
7. **Трассируемость:** каждый AI-LAW и ключевые инварианты ссылаются на CORE-LAW/PLG-LAW/ARCH-CONSTRAINT/Vision Law/Product Bible FR. ✅
8. **Непротиворечивость:** явное согласование `ExecutionLocation` (4 значения) с двумя классами провайдеров Architecture §17 (раздел 1); `AIProvider` как категория Plugin, не отдельный путь регистрации (AI-INVARIANT-017); отсутствие прямого доступа AI Engine к Command Bus (AI-INVARIANT-039, Architecture CONSTRAINT-018). ✅
9. **Реализуемость:** контракты `AIProvider`, `ModelRegistry`, `ContextEngine`, `SafetyLayer`, `ToolDefinition` достаточны для реализации без дополнительных вопросов. ✅
10. **Security-готовность:** модель угроз (prompt injection, утечка данных, автономные вредоносные действия, ресурсное истощение, подмена модели) покрыта Safety System, Capability-моделью и 50 Anti-Patterns. ✅

Документ готов.
