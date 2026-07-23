# DataForge — Operation Engine

**Документ:** `docs/06_OPERATION_ENGINE.md`
**Статус:** Исчерпывающее определение движка операций — сердца DataForge.
**Подчинение:** Полностью подчинён `docs/00_VISION.md`, `docs/01_PRODUCT_BIBLE.md`, `docs/02_ARCHITECTURE.md`, `docs/03_UI_UX_GUIDE.md`, `docs/04_DESIGN_SYSTEM.md`, `docs/05_CORE_ENGINE.md`. Operation Engine — часть Core (см. `05_CORE_ENGINE.md` §1 согласование границ) и подчиняется всем CORE-LAW.
**Не описывает:** отображение операций в UI, загрузку/изоляцию плагинов, построение и редактирование Workflow.

---

## 0. Operation Engine Glossary

| Term | Definition |
|---|---|
| Operation | Чистая функция, преобразующая входные данные в выходные |
| DataSlice | Универсальный тип данных: байты + тип + метаданные |
| Chunk | Фрагмент данных при потоковой обработке |
| Pipeline | Последовательность операций, применяемых к данным (производная линейная проекция Workflow — Architecture §42) |
| Execution Context | Неизменяемое окружение выполнения: параметры, лимиты, токен отмены |
| Operation Registry | Реестр всех доступных операций |
| Operation Descriptor | Метаданные операции: ID, версия, сигнатура, категория |
| Backpressure | Механизм ограничения скорости производителя, если потребитель не успевает |
| CancellationToken | Токен для кооперативной отмены длительных операций |
| Operation SDK | Публичный API для создания операций (Core и Plugin) |
| Golden Test | Тест, сравнивающий вывод операции с эталонным выводом |

---

## 1. Operation Engine Vision

**Operation Engine — сердце DataForge.** Каждое преобразование данных, от Base64 Encode до ML-анализа, проходит через него.

**Operation Engine обеспечивает:** детерминизм (одинаковый вход → одинаковый выход, всегда); изоляцию (операции не разделяют состояние, не имеют побочных эффектов); композицию (цепочки, графы, макросы); наблюдаемость (логи, трассировка, метрики); расширяемость (Operation SDK); производительность (от микросекунд до потоковой обработки терабайтов).

**Operation Engine — это не:** не UI (операции не знают, как их отображают); не Plugin Engine (не управляет жизненным циклом плагинов); не Workflow Engine (не знает о графе Workflow); не AI Engine (AI-операции вызывают AI Provider через контракт, но сам инференс — вне Operation Engine).

**Согласование с `05_CORE_ENGINE.md`.** Operation Registry, Operation-контракт и типовая система этого документа реализуют Core Responsibility №5 (Operation Registry) и часть №6 (Execution Engine) из `05_CORE_ENGINE.md` §3 — конкретно крейт `df-operation` и операционно-специфичную часть `df-execution`. Раздел 5 этого документа ("Execution Engine") описывает контракт `OperationScheduler`, который планирование Workflow (Core Engine §10) вызывает для конкретной Operation — это не второй, конкурирующий движок выполнения, а операционно-ориентированная грань того же Execution Scheduler (единый источник истины, Vision Law 17).

---

## 2. Operation Laws

OP-LAW-001: Каждая операция детерминирована. `O(input, params) = output`. Всегда. *(← CORE-LAW-004)*
OP-LAW-002: Каждая операция имеет явно типизированный вход и выход. *(← CORE-LAW-009, §8)*
OP-LAW-003: Операция никогда не изменяет входные данные (immutable input). *(← CORE-LAW-018, Vision Law 1)*
OP-LAW-004: Каждая операция наблюдаема: логируется, трассируется, метрикуется. *(← CORE-LAW-007, §18)*
OP-LAW-005: Каждая операция отменяема. Длительные операции проверяют `CancellationToken`. *(← CORE-LAW-019, Core Engine §10.3)*
OP-LAW-006: Каждая операция тестируема изолированно (unit test). *(← CORE-LAW-015)*
OP-LAW-007: Операции компонуемы: выход одной — вход другой. *(← Product Bible §11 Workflow Model)*
OP-LAW-008: Операции не имеют скрытого состояния. Всё состояние — в параметрах и входных данных. *(← CORE-LAW-022)*
OP-LAW-009: Операции не зависят от порядка выполнения, если не объявлено иное. *(← Vision анти-паттерн Non-deterministic Pipelines)*
OP-LAW-010: Каждая операция валидирует входные данные и параметры до выполнения. *(← CORE-LAW-017, Fail Fast PRINCIPLE-005)*
OP-LAW-011: Операции никогда не обращаются к UI, файловой системе или сети напрямую. *(← CORE-LAW-001/002/003, Architecture Constraint-002/004)*
OP-LAW-012: Каждая операция имеет семантическое версионирование (SemVer). *(← CORE-LAW-012)*
OP-LAW-013: Каждая операция декларирует требования к ресурсам (память, время, I/O). *(← Architecture §35 Performance Architecture)*
OP-LAW-014: Операции воспроизводимы: replay с теми же входными даёт тот же выход. *(← CORE-LAW-004, GOAL-005 Architecture)*
OP-LAW-015: Каждая операция производит структурированные диагностические данные. *(← Core Engine §21 Structured Logging)*
OP-LAW-016: Каждая операция документирована: описание, примеры, ограничения. *(← Vision Law 15 Documentation is part of the product)*
OP-LAW-017: Операция не аллоцирует память без необходимости. Zero-copy предпочтителен. *(← CORE-LAW-011, §11.3 Core Engine)*
OP-LAW-018: Операция не блокирует поток выполнения без объявления. *(← CORE-LAW-019, Architecture Constraint-017)*
OP-LAW-019: Все ошибки операции типизированы и несут контекст. *(← CORE-LAW-009)*
OP-LAW-020: Параметры операции типизированы, валидируются и имеют значения по умолчанию. *(← OP-LAW-010, §9)*
OP-LAW-021: Операция не зависит от локали, часового пояса или переменных окружения, если не переданы явно в Context. *(← OP-LAW-001, Core Engine Anti-Pattern DateTime без Timezone)*
OP-LAW-022: Операция idempotent относительно повтора. *(← §13 Caching, CORE-LAW-004)*
OP-LAW-023: Streaming-операции поддерживают backpressure. *(← §6.2, Architecture §27 Async Model Backpressure)*
OP-LAW-024: Каждая операция имеет уникальный стабильный идентификатор (UUID v5 на основе реверсивного домена) — см. §3.5 согласование с CORE-LAW-023.
OP-LAW-025: Публичный API операции (сигнатура) не меняется без мажорной версии. *(← CORE-LAW-025, Vision Law 18)*
OP-LAW-026: Операция может быть выполнена повторно (retry) без побочных эффектов. *(← OP-LAW-022)*
OP-LAW-027: Операция не делает предположений о размере данных: работает с 1 байтом и с 100GB. *(← Product Bible GOAL-008 Architecture)*
OP-LAW-028: Операция не использует unbounded память. Потребление предсказуемо. *(← CORE-LAW-011, Anti-Pattern Unbounded Memory Growth)*
OP-LAW-029: Каждая операция регистрируется в Operation Registry с полными метаданными. *(← CORE-INVARIANT-014)*
OP-LAW-030: Операция может выполняться в изолированной среде (песочнице) без потери функциональности. *(← Architecture §16/§34, Product Bible FR-020)*

**Требование:** все последующие секции выводятся из этих 30 законов.

---

## 3. Operation Model

### 3.1 Фундаментальное определение

```rust
/// Основной контракт операции.
///
/// # Законы
/// - Детерминизм: `execute(a, p, ctx) == execute(a, p, ctx)` всегда.
/// - Иммутабельность входа: `input` не изменяется.
/// - Отсутствие скрытого состояния: результат зависит только от `input`, `params`, `ctx`.
trait Operation: Send + Sync {
    fn id(&self) -> OperationId;
    fn version(&self) -> Version;
    fn metadata(&self) -> OperationMetadata;
    fn signature(&self) -> OperationSignature;

    /// Выполнить операцию.
    /// `input` не изменяется. Ошибка — типизированный `OperationError`.
    fn execute(
        &self,
        input: &DataSlice,
        params: &Parameters,
        ctx: &ExecutionContext,
    ) -> Result<DataSlice, OperationError>;

    fn is_cancellable(&self) -> bool;
    fn complexity(&self, input_size: usize) -> Complexity;
    fn supports_streaming(&self) -> bool;

    /// Потоковая версия execute. По умолчанию — вызов execute для каждого чанка.
    fn execute_streaming(
        &self,
        input: Box<dyn Stream<Item = Result<DataSlice, OperationError>>>,
        params: &Parameters,
        ctx: &ExecutionContext,
    ) -> Box<dyn Stream<Item = Result<DataSlice, OperationError>>>;
}
```

### 3.2 OperationMetadata

```rust
struct OperationMetadata {
    name: String,
    description: String,
    category: OperationCategory,
    tags: Vec<String>,
    author: Option<String>,
    documentation_url: Option<String>,
    examples: Vec<OperationExample>,
    icon: IconId,
    is_builtin: bool,
    minimum_engine_version: Version,
}
```

### 3.3 OperationSignature

```rust
struct OperationSignature {
    input_type: DataType,
    output_type: DataType,
    parameters: Vec<ParameterDescriptor>,
    reversible: bool,
    idempotent: bool,
    time_complexity: TimeComplexity,
    space_complexity: SpaceComplexity,
}
```

### 3.4 DataSlice

```rust
/// Универсальный контейнер данных в DataForge.
enum DataSlice {
    Owned(Vec<u8>),
    Borrowed(Arc<[u8]>),
    Mapped(MemMap),
    Stream(Box<dyn Stream<Item = Result<Chunk, Error>>>),
}

impl DataSlice {
    fn data_type(&self) -> DataType;
    fn size(&self) -> Option<usize>;
    fn as_bytes(&self) -> Result<&[u8], Error>;
    fn into_stream(self) -> Box<dyn Stream<Item = Result<Chunk, Error>>>;
}
```

`Mapped(MemMap)` реализует Core Engine §11.2 (memory-mapped файлы, только для чтения — CORE-INVARIANT-020); `Borrowed(Arc<[u8]>)` реализует Zero-Copy Sharing (Core Engine §11.1/11.3).

### 3.5 Идентификаторы операций: согласование с CORE-LAW-023

`05_CORE_ENGINE.md` CORE-LAW-023 требует UUID v7 (time-ordered) для всех ID *сущностей* — Project, Workflow, Snapshot, Execution и подобных *экземпляров*, создаваемых во времени, для которых порядок создания значим (сортировка в History, отладка). `OperationId` — не экземпляр, а стабильный идентификатор *возможности* (capability), который обязан быть одинаковым на любой машине, при любой переустановке, без центрального координатора между независимыми авторами плагинов. Поэтому Operation Engine вводит вторую, специализированную категорию идентификаторов: **Capability ID** — детерминированный (UUID v5 от namespace + строка реверсивного домена, например `com.example.my-operation`), в противоположность **Instance ID** (UUID v7) для сущностей Core. Это не нарушение CORE-LAW-023, а явно объявленное исключение для класса идентификаторов, для которого требование "time-ordered" не имеет смысла и было бы вредно (два экземпляра одной и той же операции на разных машинах обязаны иметь совпадающий ID). То же правило Capability ID распространяется на `DataType::Custom` идентификаторы, регистрируемые Plugin (Product Bible §12).

---

## 4. Operation Lifecycle

| State | Description | Trigger |
|---|---|---|
| Registered | Операция зарегистрирована в Operation Registry | `registry.register(op)` |
| Validated | Входные данные и параметры проверены | Перед выполнением |
| Initialized | Выделены ресурсы, готово к выполнению | `op.initialize(ctx)` |
| Running | Операция выполняется | `op.execute(input, params, ctx)` |
| Completed | Успешное завершение | `execute` вернул `Ok` |
| Failed | Ошибка выполнения | `execute` вернул `Err` |
| Cancelled | Отменено пользователем или по таймауту | `ctx.cancellation_token.cancel()` |
| Disposed | Ресурсы освобождены | `op.dispose()` |

```mermaid
stateDiagram-v2
    [*] --> Registered: registry.register(op)
    Registered --> Validated: перед выполнением
    Validated --> Initialized: op.initialize(ctx)
    Validated --> Failed: параметры/тип невалидны (OP-INVARIANT-017)
    Initialized --> Running: op.execute(input, params, ctx)
    Running --> Completed: execute вернул Ok
    Running --> Failed: execute вернул Err
    Running --> Cancelled: cancellation_token.cancel()
    Completed --> Disposed: op.dispose()
    Failed --> Disposed: op.dispose()
    Cancelled --> Disposed: op.dispose()
    Disposed --> [*]
```

---

## 5. Execution Engine

*(Операционная грань Execution Scheduler из `05_CORE_ENGINE.md` §10 — см. согласование §1.)*

### 5.1 Execution Models

| Model | When | How | Example |
|---|---|---|---|
| Batch | Все данные доступны сразу | Вход → Операция → Выход | Base64 Encode файла 1MB |
| Streaming | Данные поступают потоком | Чанк → Операция → Чанк | Gunzip 100GB архива |
| Incremental | Изменилась часть данных | Пересчитывается только изменённая часть | Пересчёт хеша при дописывании в файл |
| Lazy | Результат может не понадобиться | Операция не выполняется до востребования | Предпросмотр в Viewer |

Порог перехода к Streaming (§10.1, >10MB) — независимая ось от порога memory-mapping Core Engine (§11.2, >100MB): Storage Layer может отобразить файл в память через `mmap` и одновременно Operation Engine — обрабатывать его чанками поверх этого отображения; оба механизма дополняют, а не заменяют друг друга.

### 5.2 Scheduler

```rust
trait OperationScheduler: Send + Sync {
    fn schedule(
        &self,
        operation: &dyn Operation,
        input: DataSlice,
        params: Parameters,
        ctx: ExecutionContext,
        priority: Priority,
    ) -> JoinHandle<Result<DataSlice, OperationError>>;

    fn schedule_pipeline(
        &self,
        pipeline: &Pipeline,
        input: DataSlice,
        ctx: ExecutionContext,
    ) -> JoinHandle<Result<DataSlice, OperationError>>;

    fn cancel(&self, handle: &JoinHandle<()>) -> Result<(), Error>;
    fn load(&self) -> f32;
}
```

### 5.3 Execution Context

```rust
struct ExecutionContext {
    cancellation_token: CancellationToken,
    timeout: Option<Duration>,
    memory_limit: Option<usize>,
    priority: Priority,
    environment: HashMap<String, String>,
    project_id: Option<ProjectId>,
    workflow_id: Option<WorkflowId>,
    execution_id: ExecutionId,
    depth: usize,
    max_depth: usize,
}
```

`max_depth` реализует OP-INVARIANT-028 — предел рекурсивной вложенности Sub-Workflow (Product Bible FR-010) проверяется до превышения, не после.

### 5.4 Priority Levels

| Priority | Value | Description |
|---|---|---|
| Critical | 0 | Интерактивные операции (пользователь ждёт) |
| High | 1 | Важные фоновые операции |
| Normal | 2 | Обычные операции в Workflow |
| Low | 3 | Предварительные вычисления, кэширование |
| Background | 4 | Несрочные задачи |

Пятиуровневая шкала — уточнение двух широких категорий Core Engine §10.2 (foreground/background): Critical/High/Normal соответствуют foreground, Low/Background — background.

---

## 6. Data Pipeline

### 6.1 Pipeline Model

```
Input → [Op1] → [Op2] → [Op3] → Output
```

Режимы выполнения: **Sequential** (операции одна за другой), **Pipelined** (конвейерный параллелизм — пока Op2 обрабатывает чанк 1, Op1 обрабатывает чанк 2), **Fused** (несколько операций компилируются в одну, JIT/operator fusion).

### 6.2 Backpressure

```
Producer ──data──> Channel (bounded) ──data──> Consumer
                      ↑
              Если канал заполнен:
              - Producer блокируется
              - Или Producer снижает скорость
              - Или данные буферизируются на диск
```

Размер канала — настраиваемый, по умолчанию 16 чанков. Стратегия при заполнении — блокировка по умолчанию, сброс на диск для очень больших данных. Канал никогда не отбрасывает чанк молча (OP-INVARIANT-023).

### 6.3 Chunking

```rust
struct Chunk {
    data: Vec<u8>,
    index: u64,
    is_last: bool,
    offset: u64,
}
```

Размер чанка по умолчанию — 64KB, настраивается для конкретной операции (§10.3).

---

## 7. Operation Categories

**7.1 Encoding / Decoding:** Base64, Base32, Base58, Base85; Hex, Binary, Octal; URL Encode/Decode; HTML Entity Encode/Decode; Unicode (UTF-8/16/32); Punycode; Quoted-Printable; Percent Encoding; Entity Encoding.

**7.2 Hashing:** MD5, SHA-1, SHA-2 (224/256/384/512), SHA-3, BLAKE2, BLAKE3; CRC (8/16/32/64); Adler-32; xxHash, CityHash, MurmurHash; HMAC; PBKDF2, Argon2, bcrypt, scrypt.

**7.3 Encryption / Decryption:** AES (ECB/CBC/CTR/GCM); ChaCha20-Poly1305; RSA; ECC (ECDH/ECDSA); GPG; XOR (single/multi-byte, repeating key); ROT13, ROT47.

**7.4 Compression / Decompression:** Gzip, Zlib, Deflate; Brotli; LZ4, LZMA, LZMA2; Zstd; Snappy; Bzip2.

**7.5 Archives:** ZIP, TAR, GZIP, BZIP2; 7z, RAR; ISO; CPIO.

**7.6 Parsing / Serialization:** JSON, JSON5, JSON Lines; XML, HTML; YAML; TOML; CSV, TSV; MessagePack, CBOR, BSON; Protobuf, Thrift, Avro; ASN.1, DER, PEM; URL Query String; INI, Properties; SQL.

**7.7 Binary Analysis:** Extract bytes/slices/ranges; Find patterns/strings; Entropy analysis; Byte frequency; Magic bytes detection; Structure parsing (Kaitai Struct/Grammar).

**7.8 Data Transformation:** Sort, Reverse; Deduplicate; Merge, Split; Padding, Truncation; Endianness swap; Bit manipulation (AND/OR/XOR/NOT/shift).

**7.9 Network:** Parse IP/CIDR/MAC; Parse HTTP/DNS/TLS; Parse PCAP; Generate network packets.

**7.10 Image:** Metadata extraction (EXIF); Pixel manipulation; Format conversion (PNG↔JPEG↔WebP); Steganography (LSB).

**7.11 Text:** Regex (search/replace/extract); String operations; Case conversion; Diff (text); Levenshtein distance; Natural language detection.

**7.12 AI-Assisted:** Classification; Anomaly detection; Pattern recognition; Natural language explanation — реализуются как операции, вызывающие `AIProvider` контракт Core Engine (§17.1), не как прямой инференс внутри Operation Engine.

**7.13 External Tools:** Execute script; Call external API (через контракт); Pipe data to external process — реализуются исключительно как категория Plugin (Core Engine §4.2 `ExternalToolHost`, Architecture §18).

---

## 8. Type System

### 8.1 DataType Enum

```rust
enum DataType {
    Binary,
    Text(TextEncoding),
    Json, Xml, Yaml, Toml, Csv(CsvDialect),
    HexString, Base64, Pem,
    Image(ImageFormat), Audio(AudioFormat),
    Pcap, HttpRequest, HttpResponse,
    Custom(CustomTypeId),
    Table(TableSchema), Tree,
    Any,
}
```

### 8.2 Type Compatibility

```rust
fn is_compatible(output: DataType, input: DataType) -> bool {
    match (output, input) {
        (a, b) if a == b => true,
        (_, Any) => true,
        (Any, _) => true,
        (Binary, _) => true,
        (_, Binary) => true,
        (Text(_), Text(_)) => true,
        _ => false,
    }
}
```

```mermaid
graph LR
    Any((Any)) -.совместим со всем.- Binary
    Binary -.принимает всё.- Text
    Binary -.принимает всё.- Json
    Binary -.принимает всё.- Custom["Custom - Plugin"]
    Text --совпадение любой кодировки--> Text
    Json --Text with formatting--> Text
    Binary --если валидный UTF-8--> Text
    Custom -."Any" принимает.- Any
```

### 8.3 Implicit Conversions (разрешённые)

| From | To | Condition |
|---|---|---|
| Binary | Text(UTF-8) | Если валидный UTF-8 |
| Json | Text | С форматированием |
| Any | Binary | Всегда |

**Правило:** неявные преобразования — только те, что гарантированно не теряют информацию. Все остальные — явные Operation.

---

## 9. Parameters System

```rust
struct ParameterDescriptor {
    name: String,
    description: String,
    param_type: ParameterType,
    default: Option<ParameterValue>,
    required: bool,
    validators: Vec<Validator>,
}

enum ParameterType {
    Boolean,
    Integer(IntegerConstraints),
    Float(FloatConstraints),
    String(StringConstraints),
    Enum(Vec<String>),
    Bytes(BytesConstraints),
    DataSlice,
    FilePath,
    Color,
    KeyValue,
    Array(Box<ParameterType>),
    Object(Vec<ParameterDescriptor>),
}
```

Единица измерения числового параметра (байты/секунды/мс и т. д.) обязана быть отражена в `name` или отдельном поле `unit` дескриптора (Anti-Pattern #26).

---

## 10. Streaming Engine

### 10.1 When to Stream
Файл > 10MB → streaming автоматически. Выходные данные > 10MB → streaming автоматически. Операция поддерживает streaming → предпочтителен streaming. Интерактивный предпросмотр → streaming для первых чанков.

### 10.2 Streaming Contract

```rust
trait StreamingOperation: Operation {
    fn execute_streaming(
        &self,
        input: Box<dyn Stream<Item = Result<Chunk, Error>>>,
        params: &Parameters,
        ctx: &ExecutionContext,
    ) -> Box<dyn Stream<Item = Result<Chunk, Error>>>;
}
```

### 10.3 Chunk Size Selection

| Scenario | Chunk Size |
|---|---|
| Интерактивный UI | 4KB (быстрый первый результат) |
| Пакетная обработка | 1MB (максимальная пропускная способность) |
| Сеть | 64KB (стандартный MTU-aware) |
| Память ограничена | 4KB–16KB |

```mermaid
graph TD
    subgraph Batch["Batch модель"]
        B1[Весь вход в памяти] --> B2[Operation.execute] --> B3[Весь выход]
    end
    subgraph Streaming["Streaming модель"]
        S1[Chunk 1] --> S2[Operation на Chunk 1] --> S3[Output Chunk 1]
        S1b[Chunk 2] --> S2b[Operation на Chunk 2] --> S3b[Output Chunk 2]
        S3 -.Backpressure, если Consumer не успевает.-> S1b
    end
```

---

## 11. Error Model

```rust
enum OperationError {
    Validation { message: String, field: Option<String>, expected: Option<String>, actual: Option<String> },
    Execution { message: String, code: ErrorCode, context: ErrorContext },
    Cancelled { by_user: bool, reason: Option<String> },
    Timeout { limit: Duration, elapsed: Duration },
    OutOfMemory { limit: usize, requested: usize },
    UnsupportedFormat { expected: Vec<DataType>, actual: DataType },
    Internal { message: String, bug_id: Uuid },
}
```

`Internal` не содержит утечки типов реализации сторонних библиотек — только `message` и `bug_id` (Anti-Pattern #39).

---

## 12. Performance Model

### 12.1 Performance Contracts

| Operation Class | Max Latency (1MB) | Max Memory | Streaming |
|---|---|---|---|
| Simple (XOR) | < 1ms | O(1) | Yes |
| Standard (Base64) | < 10ms | O(n) | Yes |
| Complex (Gzip) | < 100ms | O(n) | Yes |
| Heavy (AI) | < 10s | O(n) | Optional |

### 12.2 Optimization Techniques

| Technique | When | Example |
|---|---|---|
| SIMD | Параллельная обработка байтов | XOR, поиск паттернов |
| Zero-copy | Данные не изменяются | Base64 Decode (новый буфер) |
| Memory pools | Много мелких аллокаций | JSON парсинг |
| Lazy evaluation | Результат может не понадобиться | Предпросмотр |
| Operator fusion | Последовательность операций | Encode + Compress |
| Parallel chunks | Независимые чанки | Gzip распаковка |
| Incremental | Частичное обновление | Хеш при дописывании |

### 12.3 Benchmarking
Каждая операция имеет бенчмарки в CI. Регрессия > 5% блокирует PR. Бенчмарки на размерах: 1B, 1KB, 1MB, 100MB, 1GB (если применимо).

---

## 13. Caching

### 13.1 When Caching is Allowed
Операция помечена `idempotent: true`; входные данные и параметры точно совпадают; кэш не заблокирован контекстом (`ctx.cache_enabled == true`).

### 13.2 When Caching is Forbidden
Операция не идемпотентна; операция использует случайные данные (даже семантически идемпотентная, но с nonce); контекст явно запрещает кэш; токен отмены отличается от предыдущего выполнения.

### 13.3 Cache Invalidation
LRU с ограничением по размеру. TTL — по умолчанию до конца сессии. Инвалидация при изменении версии операции. Инвалидация при изменении Operation Registry. Ключ кэша — хеш от `input`+`params`+версии операции, никогда не включает недетерминированные данные (Anti-Pattern #35).

---

## 14. Security Model

### 14.1 Trust Levels

| Level | Source | Capabilities |
|---|---|---|
| Trusted | Core operations | Полный доступ (в рамках Core) |
| Verified | Проверенные плагины из Marketplace | Ограниченный доступ через контракты |
| Community | Плагины сообщества | Сильно ограниченный доступ |
| Untrusted | Неизвестные плагины | Только изолированная песочница |

Эти четыре уровня — техническая реализация Trust-бейджей, показываемых пользователю в `03_UI_UX_GUIDE.md` §15 (Verified/Automated-Only/Local): Trusted не отображается как категория Plugin (это Core), Verified↔Verified, Community↔Automated-Only, Untrusted↔Local до прохождения первого автоматического аудита.

### 14.2 Sandbox
Untrusted-операции выполняются в WASM/WASI sandbox (Architecture §16/§34). Доступ к файловой системе — только через виртуальный FS, ограниченный временной директорией. Доступ к сети — только через `NetworkProvider` контракт, если разрешён. Жёсткие лимиты памяти, времени; throttling CPU при превышении. Уровень Sandbox не повышается автоматически (OP-INVARIANT-025).

---

## 15. Operation Registry

```rust
trait OperationRegistry: Send + Sync {
    fn register(&mut self, operation: Box<dyn Operation>) -> Result<(), RegistryError>;
    fn unregister(&mut self, id: &OperationId) -> Result<(), RegistryError>;
    fn get(&self, id: &OperationId) -> Option<&dyn Operation>;
    fn get_version(&self, id: &OperationId, version: &VersionReq) -> Option<&dyn Operation>;
    fn list_all(&self) -> Vec<OperationMetadata>;
    fn search(&self, query: &SearchQuery) -> Vec<OperationMetadata>;
    fn by_category(&self, category: &OperationCategory) -> Vec<OperationMetadata>;
    fn check_compatibility(&self, id: &OperationId, version: &Version) -> CompatibilityResult;
}
```

Реализует Core Engine `df-operation` (§5.1); реестр всегда консистентен — не существует "частично зарегистрированной" операции (OP-INVARIANT-003, CORE-INVARIANT-001).

---

## 16. Plugin Integration

```rust
use dataforge_sdk::prelude::*;

#[derive(OperationPlugin)]
#[operation(
    id = "com.example.my-operation",
    name = "My Operation",
    category = "Transform",
    version = "1.0.0"
)]
struct MyOperation;

impl Operation for MyOperation {
    fn execute(&self, input: &DataSlice, params: &Parameters, ctx: &ExecutionContext) -> Result<DataSlice, OperationError> {
        let bytes = input.as_bytes()?;
        let result = process_bytes(bytes, params)?;
        Ok(DataSlice::Owned(result))
    }
}
```

`id` в атрибуте — Capability ID реверсивного домена (§3.5), не Instance ID Core.

---

## 17. Testing Model

### 17.1 Test Pyramid for Operations

```
        ┌──────┐
        │ E2E  │  Workflow integration tests
        ├──────┤
        │Golden│  Deterministic output tests
        ├──────┤
        │ Prop │  Property-based tests
        ├──────┤
        │ Fuzz │  Fuzz testing
        ├──────┤
        │ Unit │  Isolated unit tests
        └──────┘
```

### 17.2 Required Tests per Operation
Unit (корректность на известных входах); Unit (обработка ошибок); Golden (детерминированный вывод); Property (idempotent, roundtrip encode→decode); Fuzz (случайные входы не вызывают панику); Performance (бенчмарк 1KB/1MB/100MB); Cancellation (корректная отмена); Streaming (корректная работа с потоковым входом, если применимо).

---

## 18. Observability

### 18.1 Metrics per Operation

| Metric | Type | Description |
|---|---|---|
| `operation_executions_total` | Counter | Общее количество выполнений |
| `operation_execution_duration_seconds` | Histogram | Время выполнения |
| `operation_input_size_bytes` | Histogram | Размер входных данных |
| `operation_output_size_bytes` | Histogram | Размер выходных данных |
| `operation_errors_total` | Counter | Количество ошибок |
| `operation_cancellations_total` | Counter | Количество отмен |
| `operation_memory_bytes` | Gauge | Потребление памяти |

Лейблы метрик — из фиксированного, малого набора значений (категория, статус), никогда — из содержимого данных (Anti-Pattern #32).

### 18.2 Tracing

```json
{
  "trace_id": "abc123",
  "operation_id": "0193...",
  "operation_name": "Base64 Encode",
  "start_time": "2026-01-15T10:30:00.000Z",
  "duration_ms": 15,
  "input_size_bytes": 1048576,
  "output_size_bytes": 1398101,
  "status": "success",
  "chunks_processed": 16
}
```

```mermaid
sequenceDiagram
    participant WFE as Workflow Engine
    participant Sched as OperationScheduler
    participant Reg as Operation Registry
    participant Op as Operation
    participant Obs as Observability

    WFE->>Sched: schedule_pipeline(pipeline, input, ctx)
    loop для каждой Operation в Pipeline
        Sched->>Reg: get(operation_id)
        Reg-->>Sched: &dyn Operation
        Sched->>Op: execute(input, params, ctx)
        Op-->>Sched: Result DataSlice
        Sched->>Obs: emit metrics + trace
    end
    Sched-->>WFE: итоговый Result
```

---

## 19. Engine Invariants

OP-INVARIANT-001: `Operation.execute(a, p, ctx) == Operation.execute(a, p, ctx)` всегда. *Rationale: детерминизм — фундамент replay, отладки, golden tests.*
OP-INVARIANT-002: Входные данные никогда не изменяются операцией. *Rationale: неразрушающее редактирование, Vision Law 1.*
OP-INVARIANT-003: Реестр операций всегда консистентен; нет "частично зарегистрированных" операций. *Rationale: иначе операция может быть вызвана в некорректном состоянии.*
OP-INVARIANT-004: Каждая операция имеет уникальный `OperationId`. *Rationale: избегаем коллизий при установке плагинов из разных источников.*
OP-INVARIANT-005: Типы входа и выхода проверяются до выполнения. *Rationale: раннее обнаружение ошибок экономит ресурсы и улучшает UX.*
OP-INVARIANT-006: Отмена операции безопасна и не оставляет побочных эффектов. *Rationale: пользователь должен иметь возможность прервать любую операцию.*
OP-INVARIANT-007: Потребление памяти операцией ограничено и предсказуемо. *Rationale: OOM убивает всё приложение.*
OP-INVARIANT-008: Все параметры валидируются до использования. *Rationale: раннее обнаружение ошибок конфигурации.*
OP-INVARIANT-009: Операция не паникует; все ошибки — через `Result`. *Rationale: паника в операции = потеря данных пользователя.*
OP-INVARIANT-010: Выходной тип всегда соответствует объявленному в сигнатуре. *Rationale: следующая операция в Pipeline полагается на тип.*
OP-INVARIANT-011: Операция с `supports_streaming() == true` производит побайтово идентичный результат в потоковом и batch-режиме. *Rationale: выбор стратегии выполнения не должен быть наблюдаем пользователем.*
OP-INVARIANT-012: `OperationId` уникален в реестре в любой момент; повторная регистрация без `unregister` отклоняется. *Rationale: предотвращает скрытую подмену поведения существующих Workflow.*
OP-INVARIANT-013: Версия операции монотонно возрастает; понижение версии для опубликованного `OperationId` запрещено. *Rationale: обратная совместимость Workflow.*
OP-INVARIANT-014: Golden Test, однажды зафиксированный, не изменяется тихо без пересмотра версии операции. *Rationale: Golden Test — контракт детерминизма.*
OP-INVARIANT-015: Сумма чанков `execute_streaming` равна размеру результата эквивалентного batch `execute`. *Rationale: streaming не производит больше/меньше данных, чем batch.*
OP-INVARIANT-016: Отменённый `CancellationToken` прерывает выполнение до следующей побочно-видимой мутации ресурса. *Rationale: отмена не оставляет частичных необъяснённых эффектов.*
OP-INVARIANT-017: Параметры, провалившие валидацию, никогда не достигают тела `execute`. *Rationale: разделение Validated/Running состояний реально, не номинально.*
OP-INVARIANT-018: Операция `idempotent: true` не производит наблюдаемых побочных эффектов при повторном вызове с идентичными аргументами. *Rationale: предпосылка безопасности кэширования.*
OP-INVARIANT-019: Реестр не возвращает `Operation`, чья регистрация отменена, даже при гонке потоков. *Rationale: консистентность реестра распространяется на удаление.*
OP-INVARIANT-020: Каждая ошибка содержит достаточно контекста для воспроизведения без обращения к пользовательским данным. *Rationale: Privacy, соответствует CORE-INVARIANT-021.*
OP-INVARIANT-021: `complexity()` — верхняя граница, никогда не заниженная относительно фактического потребления ресурсов. *Rationale: планировщик полагается на оценку для приоритизации.*
OP-INVARIANT-022: Тип выхода, фактически произведённый `execute`, совпадает с `output_type()` сигнатуры. *Rationale: статическая проверка Pipeline полагается на это.*
OP-INVARIANT-023: Backpressure-канал никогда не отбрасывает чанк молча. *Rationale: RULE-003 Product Bible — ни одна операция не теряет данные молча.*
OP-INVARIANT-024: Кэшированный результат неотличим по значению от результата повторного `execute`. *Rationale: кэш — оптимизация, не альтернативная семантика.*
OP-INVARIANT-025: Sandbox-уровень, присвоенный при регистрации, не повышается автоматически. *Rationale: эскалация без нового аудита нарушила бы Security Model.*
OP-INVARIANT-026: `metadata()` идентичны для одного `OperationId`+`version` при каждом вызове в пределах процесса. *Rationale: UI/Command Palette кэшируют метаданные для поиска.*
OP-INVARIANT-027: Операция не имеет доступа к `ExecutionContext` другой, параллельно выполняющейся операции. *Rationale: изоляция контекста — предпосылка детерминизма при параллельном планировании.*
OP-INVARIANT-028: `max_depth` конечна и проверяется до превышения, не после. *Rationale: предотвращение переполнения ресурсов при рекурсивной композиции Sub-Workflow.*
OP-INVARIANT-029: Fuzz-тестирование не обнаруживает путь к панике за согласованный период (24ч) до допуска к Marketplace-аудиту. *Rationale: паника операции — то же нарушение, что паника Core Engine, обнаруживаемое на уровне операции.*
OP-INVARIANT-030: Операция `is_builtin: true` не зависит от `DataType::Custom`, объявленного исключительно Plugin. *Rationale: иначе Core приобрёл бы неявную зависимость от конкретного Plugin, нарушая CORE-LAW-003.*

---

## 20. Anti-Patterns

1. **Операция изменяет входные данные** — нарушает неразрушающее редактирование. Правильно: создавать новый `DataSlice`.
2. **Скрытое глобальное состояние** — нарушает детерминизм. Правильно: всё состояние — в параметрах.
3. **Блокирующий I/O в execute** — блокирует поток выполнения. Правильно: async I/O + streaming.
4. **Неявные преобразования типов** — потеря данных без предупреждения. Правильно: явные операции конвертации.
5. **Зависимость от порядка выполнения** — недетерминированное поведение. Правильно: явные зависимости в графе.
6. **Неограниченная аллокация памяти** — OOM. Правильно: чанкинг, streaming, лимиты.
7. **Silent error swallowing** — ошибки теряются. Правильно: всегда возвращать `Result`.
8. **Доступ к UI из операции** — нарушает CORE-LAW-001. Правильно: операция не знает о UI.
9. **Зависимость от локали** — недетерминизм. Правильно: locale передаётся явно в Context.
10. **Зависимость от времени суток** — недетерминизм. Правильно: время передаётся явно или monotonic clock.
11. **Random без сида** — недетерминизм. Правильно: seed передаётся в параметрах.
12. **Операция-монолит на 10 000 строк** — нетестируемо. Правильно: декомпозиция на composable операции.
13. **Хардкоженные форматы данных** — не расширяемо. Правильно: `DataType` + контракты.
14. **Операция вызывает другую операцию напрямую, минуя Pipeline** — обход планировщика. Правильно: композиция через Pipeline.
15. **CPU-bound операция на async runtime** — блокирует другие задачи. Правильно: выделенный worker pool.
16. **Игнорирование CancellationToken** — невозможно отменить. Правильно: проверять `token.is_cancelled()`.
17. **Возврат Ok при частичном выполнении** — ложный успех. Правильно: `Err` с контекстом.
18. **Unbounded кэш** — утечка памяти. Правильно: LRU с лимитом.
19. **Мутабельные параметры** — недетерминизм. Правильно: параметры иммутабельны после создания.
20. **FFI без проверки границ** — безопасность памяти. Правильно: все FFI-вызовы обёрнуты в safe Rust.
21. **Пропуск валидации типов "ради производительности"** — неопределённое поведение при несовместимости, обнаруживается позже и дороже. Правильно: валидация — O(1) сверка дескриптора.
22. **Возврат разных типов выхода в зависимости от ветки** — нарушает OP-INVARIANT-022, ломает статическую проверку Pipeline. Правильно: один `output_type` на сигнатуру; вариативность — отдельные операции.
23. **Встраивание проверки Trust Level в код операции** — обход Security Model. Правильно: Trust Level применяется исключительно средой выполнения.
24. **Тихий откат к медленному пути без сигнала** — непредсказуемая производительность без диагностики. Правильно: fallback логируется как диагностическое событие.
25. **Захардкоженный размер чанка вне зависимости от сценария** — либо медленный первый результат, либо низкая пропускная способность. Правильно: размер чанка — часть контекста/конфигурации.
26. **Параметр с неоднозначной единицей измерения** — ошибки конфигурации Workflow. Правильно: единица — часть дескриптора или имени параметра.
27. **Зависимость операции от глобального singleton-реестра** — невозможно тестировать изолированно. Правильно: все зависимости — явные, через контекст.
28. **Сравнение float на точное равенство в Golden Test** — ложные срабатывания на разных платформах. Правильно: сравнение с задокументированным эпсилон-допуском.
29. **Чтение wall-clock времени для бизнес-логики внутри операции** — недетерминизм. Правильно: время передаётся явно через Context, если вообще нужно.
30. **Вложенный вызов операции в обход планировщика** — обход отмены и наблюдаемости. Правильно: композиция только на уровне Pipeline/Workflow.
31. **`is_cancellable() == true` без фактической проверки токена** — ложное обещание пользователю. Правильно: декларация соответствует реализации.
32. **Метрики с неограниченной кардинальностью лейблов** — рост системы метрик, утечка приватных данных. Правильно: лейблы — фиксированный малый набор значений.
33. **Тестирование только happy path** — неполное покрытие, скрытые баги. Правильно: обязательные тесты ошибок — часть Quality Bar.
34. **Собственная retry-логика внутри execute** — конфликт с общей политикой повторов. Правильно: retry — ответственность вызывающей стороны.
35. **Ключ кэша включает недетерминированные данные** — кэш никогда не срабатывает или срабатывает некорректно. Правильно: ключ — хеш от input+params+версии.
36. **Валидация типов разделена между Registry и операцией без единого источника** — расхождение правил (Duplicate Logic). Правильно: валидация типов — единая ответственность сигнатуры.
37. **Предположение об однопоточном выполнении внутри операции** — data race при параллельном планировании. Правильно: `Send + Sync` соблюдается фактически.
38. **Расхождение документации с фактическим поведением** — нарушение OP-LAW-016, недоверие пользователя. Правильно: документация — часть definition of done.
39. **Утечка внутренних типов реализации через `OperationError::Internal`** — нестабильный публичный контракт. Правильно: `Internal` несёт только `message` и `bug_id`.
40. **Категории операций как взаимоисключающий hard-enum без тегов** — ухудшение обнаруживаемости. Правильно: категория — основная группировка, `tags` — дополнительные множественные метки.

---

## 21. Future Evolution

### 21.1 Allowed Extensions
Новые категории операций (например, Quantum, Bioinformatic); новые типы данных; новые стратегии выполнения (GPU, FPGA); оптимизация планировщика; JIT-компиляция цепочек операций.

### 21.2 Forbidden Changes (без мажорной версии)
Изменение сигнатуры `Operation` trait; изменение поведения существующей операции; удаление типа данных; изменение модели памяти.

---

## 22. Governance

### 22.1 Adding Core Operations
Критерии: нужна 80%+ пользователей; не может быть качественно реализована как Plugin; требует доступа к внутренним API Core; прошла полный цикл тестирования.
Процесс: RFC → Review → Implementation → Testing → Documentation → Release.

### 22.2 Operation Quality Bar
Все тесты §17.2 пройдены; документация полна (описание, примеры, ограничения); бенчмарки без регрессий; fuzz-тестирование 24ч без падений (OP-INVARIANT-029); код-ревью минимум 2 Core-разработчиков.

---

# OUTPUT QUALITY GATES — Проверка

1. **Полнота законов:** 30 OP-LAW сформулированы, каждый трассирован к CORE-LAW/Architecture/Vision (раздел 2). ✅
2. **Полнота инвариантов:** 30 OP-INVARIANT сформулированы (раздел 19). ✅
3. **Полнота антипаттернов:** 40 Anti-Patterns сформулированы (раздел 20). ✅
4. **Полнота контрактов:** `Operation`, `OperationMetadata`, `DataSlice`, `ExecutionContext`, `Parameters` определены (разделы 3, 5.3, 9). ✅
5. **Полнота категорий:** 13 категорий операций перечислены (раздел 7). ✅
6. **Полнота типов:** все варианты `DataType` определены (раздел 8). ✅
7. **Полнота моделей:** Batch, Streaming, Incremental, Lazy описаны (раздел 5.1). ✅
8. **Трассируемость:** каждый OP-LAW и ключевые инварианты ссылаются на CORE-LAW/ARCH-CONSTRAINT/Vision Law. ✅
9. **Непротиворечивость:** явное согласование Capability ID vs Instance ID (§3.5, разрешает видимое расхождение с CORE-LAW-023); согласование Execution Engine с Core Engine §10 (раздел 1, 5); согласование Trust Levels с UI/UX §15 (§14.1). ✅
10. **Реализуемость:** контракты и модели данного документа достаточны для реализации инженером без дополнительных вопросов. ✅
11. **Тестируемость:** Test Pyramid и обязательные тесты на операцию определены (раздел 17). ✅

Документ готов.
