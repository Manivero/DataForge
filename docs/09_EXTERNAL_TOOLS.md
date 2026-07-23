# DataForge — External Tools Integration

**Документ:** `docs/09_EXTERNAL_TOOLS.md`
**Статус:** Исчерпывающее определение интеграции с внешними (native) инструментами.
**Подчинение:** Полностью подчинён `docs/00_VISION.md`, `docs/01_PRODUCT_BIBLE.md`, `docs/02_ARCHITECTURE.md`, `docs/03_UI_UX_GUIDE.md`, `docs/04_DESIGN_SYSTEM.md`, `docs/05_CORE_ENGINE.md`, `docs/06_OPERATION_ENGINE.md`, `docs/07_WORKFLOW_ENGINE.md`, `docs/08_PLUGIN_SDK.md`. External Tools Integration — не самостоятельный Engine (см. §1 согласование) и не платформа, параллельная Plugin SDK; это специализация категории Plugin "External Tool" (`08_PLUGIN_SDK.md` §4.1 строка 17), подчиняющаяся всем PLG-LAW.
**Не описывает:** выполнение операций внутри Core (Operation Engine), общую загрузку плагинов (Plugin SDK), отображение в UI (UI/UX Guide).

---

## 0. External Tools Glossary

| Term | Definition |
|---|---|
| External Tool | Программа, скрипт или сервис, выполняемый вне процесса DataForge как native-исполняемый файл |
| Tool Descriptor | Декларативное описание конкретного инструмента: executable, capabilities, форматы (не путать с Plugin Manifest — см. §1) |
| Tool Registry | Индекс известных инструментов, поддерживаемый брокером `ExternalToolHost` внутри Plugin Engine |
| Sandbox | Изолированная OS-среда выполнения native-процесса (cgroups/Job Object/Seatbelt) |
| Capability | Именованное разрешение на доступ к ресурсу — тот же каталог, что Plugin SDK §6.1, расширенный tool-специфичными записями |
| IPC Channel | Канал межпроцессного взаимодействия (pipe, socket, shared memory) |
| Process Pool | Переиспользуемый пул предзапущенных процессов для ускорения |
| Wrapper | Адаптер, превращающий вызов внешнего инструмента в `Operation`/`NodeBehavior` |
| Tool Discovery | Процесс поиска установленных инструментов в системе |
| Graceful Shutdown | Корректное завершение процесса с таймаутом перед принудительным kill |
| Exit Code | Код возврата процесса (0 = success, non-zero = error) |
| Executable Provenance Trust | Уровень доверия конкретному бинарному файлу на диске (trusted/untrusted/blocked), независимый от Trust Level оборачивающего Plugin |

---

## 1. External Tools Vision

**External Tools Integration — мост между DataForge и существующим ПО.** DataForge не переизобретает Wireshark, Ghidra, FFmpeg, OpenSSL — он умеет их использовать.

**Согласование с предыдущими документами.** `02_ARCHITECTURE.md` §18, `05_CORE_ENGINE.md` §4.2, `06_OPERATION_ENGINE.md` §7.13 и `07_WORKFLOW_ENGINE.md` §1 независимо и последовательно установили, что отдельного "External Tool Engine" не существует: интеграция с внешними инструментами реализуется исключительно как категория Plugin с Capability `external-process` (`08_PLUGIN_SDK.md` §6.1), без повышенных привилегий относительно любого другого Plugin той же Trust Level (`08_PLUGIN_SDK.md` PLG-INVARIANT-039). Этот документ не пересматривает то решение — он специфицирует то, что уже было предусмотрено, но не детализировано: как именно устроена реализация `ExternalToolHost` контракта (`05_CORE_ENGINE.md` §4.2/§17.1), который Core определяет, а **Plugin Engine реализует** как часть своего брокера Capability, наравне с уже существующим брокерингом файловой системы и сети (`02_ARCHITECTURE.md` §16). Из этого следуют три структурных решения, которые отличают этот документ от буквального прочтения шаблона задания:

1. **"Tool Manifest" переименован в "Tool Descriptor"** и не является отдельным пакетным форматом, конкурирующим с `.dfplugin` (Plugin SDK §5). Tool Descriptor — это данные конфигурации, которые несёт с собой Plugin, объявивший Capability `external-process`; Core/Plugin Engine не распознаёт Tool Descriptor как самостоятельный артефакт установки.
2. **"Tool Registry" — не параллельный Core-реестр**, а индекс, который поддерживает реализация `ExternalToolHost` внутри Plugin Engine (аналогично тому, как `OperationRegistry` живёт внутри Operation Engine, Operation Engine §15).
3. **Capability Catalog переиспользуется, не дублируется.** Все Capability из Plugin SDK §6.1 (`filesystem:*`, `network:*`, `external-process`, `gpu`, `clipboard:*`, `ui:*`) применимы без изменений; этот документ добавляет только tool-специфичные записи (`ui:gui`, `network:raw`, `hardware:camera`, `hardware:microphone`), явно расширяя тот же каталог (§6), а не вводя параллельный Rust `enum Capability`.

**Дополнительная, независимая ось: Executable Provenance Trust (§8).** Trust Level Plugin (Plugin SDK §7) описывает, кто написал код-обёртку. Но код-обёртка вызывает произвольный, отдельно распространяемый бинарный файл (OpenSSL, Ghidra), который Plugin не писал и не может гарантировать. Поэтому конкретный исполняемый файл на диске пользователя получает **собственную** оценку доверия (trusted/untrusted/blocked), ортогональную Trust Level вызывающего Plugin — Verified-плагин не наделяет автоматическим доверием произвольный бинарник, который он оборачивает (EXT-INVARIANT-020).

**Платформа обеспечивает:** безопасность (Sandbox by default, Zero Trust к native-коду); универсальность (единый Wrapper-контракт для CLI/GUI/скриптов/сервисов); расширяемость (новый инструмент — новый Tool Descriptor, без изменения Core); воспроизводимость (насколько позволяет сам инструмент); интеграцию с Workflow (внешний инструмент — обычный `Operation` Node, Workflow Engine §1).

**Платформа — это не:** не замена Plugin SDK, а его специализация; не способ обойти изоляцию Core — внешний native-процесс изолирован **не слабее**, чем WASM-плагин, только другим механизмом (§6); не менеджер пакетов — может вызывать системные пакетные менеджеры, не заменяет их.

---

## 2. External Tools Laws

EXT-LAW-001: Каждый внешний инструмент запускается в изолированной среде. Sandbox by default. *(← PLG-LAW-002)*
EXT-LAW-002: Каждое выполнение наблюдаемо: логируется, трассируется, метрикуется. *(← CORE-LAW-007, OP-LAW-004)*
EXT-LAW-003: Каждый процесс можно принудительно остановить: таймаут + kill. *(← PLG-LAW-016)*
EXT-LAW-004: Каждая интеграция заменяема: пользователь может переключиться на другой инструмент. *(← Vision §24 Extensibility Vision)*
EXT-LAW-005: Каждое разрешение явно; инструмент не получает доступ к ресурсу без Capability. *(← PLG-LAW-003/011)*
EXT-LAW-006: Каждый исполняемый файл валидируется перед запуском: подпись, хеш, происхождение. *(← PLG-LAW-012)*
EXT-LAW-007: Каждое выполнение логируется в audit trail. *(← CORE-LAW-007)*
EXT-LAW-008: Каждый инструмент декларирует поддерживаемые форматы входных и выходных данных. *(← OP-LAW-002)*
EXT-LAW-009: Каждая интеграция версионируется; Tool Descriptor содержит версию инструмента и совместимость. *(← PLG-LAW-005)*
EXT-LAW-010: Внешние инструменты никогда не обходят безопасность Core. *(← CORE-LAW-001/003, PLG-LAW-002)*
EXT-LAW-011: Запуск недоверенного исполняемого файла требует явного согласия пользователя. *(← §8, PLG-LAW-032 по аналогии)*
EXT-LAW-012: Окружение процесса детерминировано; все переменные окружения контролируются платформой. *(← OP-LAW-021)*
EXT-LAW-013: Внешний инструмент не имеет доступа к памяти Core; данные передаются через IPC или файлы. *(← PLG-LAW-009, CORE-LAW-005)*
EXT-LAW-014: Внешний инструмент не может запускать другие процессы без Capability `external-process`, запрошенной отдельно для вложенного порождения. *(← PLG-LAW-037)*
EXT-LAW-015: Сетевой доступ запрещён по умолчанию; требуется Capability `network:*`. *(← PLG-LAW-034)*
EXT-LAW-016: Доступ к файловой системе ограничен временной директорией; для проекта требуется отдельная Capability. *(← PLG-LAW-035)*
EXT-LAW-017: Каждый процесс имеет лимиты: CPU, память, время, диск. *(← PLG-LAW-016)*
EXT-LAW-018: STDERR логируется, не выводится пользователю напрямую. *(← Core Engine §21.3 Privacy)*
EXT-LAW-019: Код возврата проверяется; non-zero = ошибка. *(← RULE-003 Product Bible)*
EXT-LAW-020: Аргументы командной строки экранируются; никаких shell-инъекций. *(← PLG-LAW-031 по аналогии)*
EXT-LAW-021: Внешний инструмент не наследует привилегии DataForge; минимальные права. *(← PLG-LAW-013)*
EXT-LAW-022: Каждый инструмент имеет уникальный стабильный идентификатор в реестре. *(← Operation Engine §3.5 Capability ID)*
EXT-LAW-023: Инструмент можно обновить независимо от DataForge. *(← PLG-LAW-008)*
EXT-LAW-024: Инструмент можно удалить; все его временные данные очищаются. *(← PLG-LAW-007)*
EXT-LAW-025: Пользователь может просмотреть точную команду до запуска. *(← UX-LAW-001)*
EXT-LAW-026: Все пути к исполняемым файлам валидируются; никаких относительных путей в неожиданных местах. *(← Anti-Pattern #6)*
EXT-LAW-027: Инструмент не может изменять свой Tool Descriptor во время выполнения. *(← PLG-LAW-033)*
EXT-LAW-028: Повторный запуск с теми же входами даёт тот же результат, где это возможно. *(← OP-LAW-014)*
EXT-LAW-029: Инструмент можно запустить в режиме предпросмотра (dry-run). *(← UX-LAW-006)*
EXT-LAW-030: Платформа поддерживает graceful shutdown: SIGTERM → таймаут → SIGKILL. *(← Core Engine §6.3 по аналогии)*
EXT-LAW-031: Инструменты изолированы друг от друга; процесс A не видит процесс B. *(← PLG-LAW-017)*
EXT-LAW-032: Временные файлы создаются в изолированной директории, уникальной для каждого запуска. *(← PLG-LAW-028)*
EXT-LAW-033: Инструмент не может читать/писать в директории других инструментов. *(← PLG-LAW-028)*
EXT-LAW-034: Подписанные инструменты имеют выше уровень доверия, но всё равно ограничены Capabilities. *(← §7 Trust Model Plugin SDK)*
EXT-LAW-035: Инструмент, требующий GUI, запрашивает Capability `ui:gui`. *(← §6.1 расширение каталога)*
EXT-LAW-036: Инструмент, требующий GPU, запрашивает Capability `gpu`. *(← PLG-LAW-036)*
EXT-LAW-037: Переменные окружения фильтруются: только явно разрешённые передаются процессу. *(← EXT-LAW-012)*
EXT-LAW-038: Инструмент не может подменить системные библиотеки (LD_PRELOAD запрещён). *(← PLG-LAW-019)*
EXT-LAW-039: Инструмент не может использовать ptrace/debug APIs для атаки на DataForge. *(← Architecture §34, PLG-LAW-013)*
EXT-LAW-040: Каждый запуск имеет уникальный `execution_id` для трассировки. *(← CORE-LAW-023 Instance ID)*

---

## 3. Tool Descriptor

### 3.1 Descriptor Structure

```json
{
  "descriptor_version": "1",
  "tool": {
    "id": "com.openssl.cli",
    "name": "OpenSSL",
    "version": "3.2.0",
    "vendor": "OpenSSL Foundation",
    "description": "Cryptography toolkit",
    "homepage": "https://www.openssl.org",
    "license": "Apache-2.0",
    "category": "Cryptography",
    "tags": ["crypto", "ssl", "tls", "certificates", "hashing"]
  },
  "platform": {
    "os": ["windows", "linux", "macos"],
    "arch": ["x86_64", "aarch64"],
    "min_os_version": { "windows": "10.0", "linux": "5.0", "macos": "12.0" }
  },
  "execution": {
    "type": "cli",
    "executable": "openssl",
    "discovery": {
      "method": "path",
      "paths": ["openssl"],
      "windows_paths": ["C:\\Program Files\\OpenSSL\\bin\\openssl.exe"],
      "linux_paths": ["/usr/bin/openssl"],
      "macos_paths": ["/usr/local/bin/openssl", "/opt/homebrew/bin/openssl"]
    },
    "arguments": [
      {"name": "command", "type": "string", "required": true},
      {"name": "options", "type": "string[]", "required": false}
    ],
    "working_directory": "$TEMP",
    "environment": { "inherit": false, "variables": { "OPENSSL_CONF": "/dev/null", "HOME": "$TEMP" } }
  },
  "capabilities": ["filesystem:read:temp", "filesystem:write:temp"],
  "io": {
    "input": { "method": "stdin", "formats": ["binary", "pem", "der"] },
    "output": { "method": "stdout", "formats": ["binary", "pem", "der", "text"] },
    "error": { "method": "stderr" }
  },
  "limits": { "timeout_seconds": 300, "memory_mb": 512, "cpu_cores": 1 },
  "exit_codes": { "0": "success", "1": "error" },
  "signature": { "algorithm": "ed25519", "public_key": "abc123...", "signature": "def456..." }
}
```

Discovery обязана поддерживать хотя бы платформонезависимый PATH-поиск в дополнение к платформоспецифичным подсказкам (EXT-INVARIANT-034) — захардкоженный абсолютный путь как единственный метод запрещён.

### 3.2 Execution Types

| Type | Description | Example |
|---|---|---|
| cli | Командная строка | OpenSSL, FFmpeg, YARA |
| gui | Графическое приложение | Ghidra, Wireshark, Binary Ninja |
| script | Скрипт (Python, PowerShell) | Скрипты анализа |
| service | Долгоживущий сервис | REST API, gRPC |
| container | Docker-контейнер | Изолированные среды |
| wasm | WebAssembly модуль | Обычный Plugin (не External Tool — см. §1) |
| library | Нативная библиотека (FFI) | Capstone, Unicorn |

### 3.3 I/O Methods

| Method | Direction | Use Case |
|---|---|---|
| stdin | Input | Данные через STDIN |
| stdout | Output | Результат из STDOUT |
| stderr | Error | Ошибки из STDERR |
| file | Bidirectional | Данные через временные файлы |
| pipe | Bidirectional | Именованные пайпы (Windows) |
| socket | Bidirectional | Unix domain socket или TCP |
| shared_memory | Bidirectional | Высокопроизводительный обмен |
| http | Bidirectional | REST API |
| grpc | Bidirectional | gRPC сервис |

---

## 4. Tool Registry

### 4.1 Registry Structure (реализация `ExternalToolHost` внутри Plugin Engine)

```rust
trait ToolRegistry: Send + Sync {
    fn register(&mut self, descriptor: ToolDescriptor) -> Result<ToolId, RegistryError>;
    fn unregister(&mut self, id: &ToolId) -> Result<(), RegistryError>;
    fn get(&self, id: &ToolId) -> Option<&ToolDescriptor>;
    fn by_category(&self, category: &str) -> Vec<&ToolDescriptor>;
    fn by_format(&self, format: &str, direction: IoDirection) -> Vec<&ToolDescriptor>;
    fn discover(&mut self) -> Vec<ToolId>;
    fn check_availability(&self, id: &ToolId) -> AvailabilityStatus;
}

enum AvailabilityStatus {
    Available { version: String, path: PathBuf },
    NotInstalled { install_command: Option<String> },
    IncompatibleVersion { required: String, found: String },
    PlatformNotSupported,
}
```

### 4.2 Reference Tool Descriptors

DataForge распространяет предопределённые Tool Descriptor для популярных инструментов как часть Community/Verified плагинов, поддерживаемых командой платформы — не как встроенные привилегии Core (EXT-INVARIANT-030).

| Tool ID | Tool | Category |
|---|---|---|
| `com.openssl.cli` | OpenSSL | Cryptography |
| `com.ffmpeg.cli` | FFmpeg | Media |
| `com.yara.cli` | YARA | Malware Analysis |
| `com.wireshark.tshark` | TShark | Network Analysis |
| `com.ghidra.headless` | Ghidra (headless) | Reverse Engineering |
| `com.exiftool.cli` | ExifTool | Metadata |
| `com.sevenzip.cli` | 7-Zip | Compression |
| `com.hashcat.cli` | Hashcat | Password Recovery |
| `com.imagemagick.cli` | ImageMagick | Image Processing |
| `com.binwalk.cli` | Binwalk | Firmware Analysis |
| `com.capstone.library` | Capstone | Disassembly |
| `com.unicorn.library` | Unicorn | Emulation |
| `com.python.script` | Python 3 | Scripting |
| `com.git.cli` | Git | Version Control |
| `com.docker.cli` | Docker | Containers |

---

## 5. Execution Engine

### 5.1 Process Lifecycle

```rust
enum ProcessState {
    Created,
    Starting,
    Running { pid: u32, started_at: Timestamp },
    WaitingForInput,
    Streaming { bytes_processed: u64 },
    Completed { exit_code: i32, duration: Duration },
    Failed { error: ProcessError },
    Cancelled,
    TimedOut { limit: Duration },
    Killed { signal: Signal },
}

struct ProcessHandle {
    id: ExecutionId, // UUID v7, EXT-INVARIANT-038
    tool_id: ToolId,
    state: ProcessState,
    pid: Option<u32>,
    stdin: Option<Box<dyn Write + Send>>,
    stdout: Option<Box<dyn Read + Send>>,
    stderr: Option<Box<dyn Read + Send>>,
    cancellation: CancellationToken,
    resource_limits: ResourceLimits,
}
```

```mermaid
stateDiagram-v2
    [*] --> Created
    Created --> Starting: build_command + apply sandbox
    Starting --> Running: spawn успешен
    Starting --> Failed: spawn отклонён (Capability/подпись)
    Running --> WaitingForInput: ожидает STDIN
    WaitingForInput --> Running: данные записаны
    Running --> Streaming: STDOUT потоково читается
    Streaming --> Completed: процесс завершился, exit_code получен
    Running --> TimedOut: превышен limits.timeout_seconds
    Running --> Cancelled: CancellationToken
    TimedOut --> Killed: SIGKILL после grace_period
    Cancelled --> Killed: SIGKILL после grace_period
    Completed --> [*]
    Failed --> [*]
    Killed --> [*]
```

### 5.2 Execution Flow

```
User Request
    ↓
[1] Resolve Tool (Registry)
    ↓
[2] Validate Descriptor
    ↓
[3] Check Capabilities (ask user if needed)
    ↓
[4] Check Executable Provenance Trust (§8)
    ↓
[5] Build Command (escape arguments)
    ↓
[6] Create Sandbox (cgroups/namespaces/job object)
    ↓
[7] Apply Resource Limits
    ↓
[8] Spawn Process
    ↓
[9] Stream Data (STDIN → process → STDOUT), monitor CancellationToken concurrently
    ↓
[10] Monitor (timeout, memory, cancellation)
    ↓
[11] Collect Result (exit code, output; validate STDOUT before treating as DataSlice — EXT-INVARIANT-026)
    ↓
[12] Cleanup (temp files, sandbox)
```

### 5.3 Argument Escaping

```rust
fn build_command(descriptor: &ToolDescriptor, args: &HashMap<String, Value>) -> Result<Command, Error> {
    let mut cmd = Command::new(&descriptor.execution.executable);
    cmd.raw_arg_mode(true); // никогда не через /bin/sh или cmd.exe

    for arg_def in &descriptor.execution.arguments {
        if let Some(value) = args.get(&arg_def.name) {
            let escaped = escape_arg(&value.to_string())?;
            cmd.arg(&escaped);
        } else if arg_def.required {
            return Err(Error::MissingRequiredArgument(arg_def.name.clone()));
        }
    }
    Ok(cmd)
}

fn escape_arg(arg: &str) -> Result<String, Error> {
    if arg.contains(';') || arg.contains('|') || arg.contains('`') || arg.contains('$') {
        return Err(Error::DangerousCharacter);
    }
    Ok(arg.to_string())
}
```

Единственный путь построения команды: `dry-run` (EXT-LAW-029) вызывает ту же `build_command`, что реальный запуск — не отдельную, потенциально расходящуюся логику (EXT-INVARIANT-027).

### 5.4 Resource Limits

```rust
struct ResourceLimits {
    timeout: Duration,            // default: 300s
    max_memory: usize,            // default: 512 MB
    max_cpu_time: Duration,       // default: timeout * 2
    max_file_size: usize,         // default: 1 GB
    max_child_processes: usize,   // default: 0
    max_open_files: usize,        // default: 64
    cpu_affinity: Option<Vec<usize>>,
}
```

Лимиты применяются ОС-механизмом до старта процесса, не опросом постфактум (EXT-INVARIANT-028).

### 5.5 Graceful Shutdown

```
1. Cancellation requested
2. Send SIGTERM (или эквивалент платформы)
3. Wait grace_period (default: 5s)
4. Если всё ещё выполняется: SIGKILL (или TerminateProcess)
5. Каскадное завершение всех дочерних процессов (EXT-INVARIANT-023)
6. Force cleanup resources
7. Report as Cancelled
```

---

## 6. Sandbox Model

### 6.1 Platform-Specific Isolation

| Mechanism | Linux | macOS | Windows |
|---|---|---|---|
| Process isolation | PID namespace | Process groups | Job Objects |
| Filesystem | chroot / pivot_root | chroot (limited) | Integrity levels |
| Network | Network namespace | Sandbox (App Sandbox) | WinSock restrictions |
| Memory limits | cgroups v2 | ulimit / sandbox | Job Objects |
| CPU limits | cgroups v2 | QoS classes | Job Objects |
| User | User namespace | Sandbox user | Low integrity |
| System calls | seccomp-bpf | Seatbelt/sandbox | Win32 filter |

**Почему не WASM/WASI (согласование с Plugin SDK §12.1).** Обычный Plugin компилируется в WASM и получает двухуровневую изоляцию (Plugin Host Process + WASM linear memory, Architecture §16). External Tool — по определению существующий native-бинарник, который невозможно перекомпилировать в WASM. Native-процесс порождается как потомок того же Plugin Host Process (EXT-INVARIANT-022), но поскольку уровня WASM linear memory для него не существует, вся тяжесть изоляции переносится на нативные ОС-примитивы этой таблицы — изоляция не слабее, чем у WASM-плагина, но достигается другим механизмом. Отсутствие поддерживаемого механизма на конкретной платформе блокирует выполнение, а не тихо снижает уровень изоляции (EXT-INVARIANT-040).

### 6.2 Capability Enforcement (расширение каталога Plugin SDK §6.1)

Все Capability из Plugin SDK §6.1 применимы без изменений. Ниже — только новые записи, специфичные для native-инструментов:

| Capability | Description | User Consent Required | Default |
|---|---|---|---|
| `ui:gui` | Запуск инструмента с графическим интерфейсом | Yes | Deny |
| `network:raw` | Сырые сокеты (сверх `network:http`/`network:dns`) — отдельное, усиленное предупреждение (Anti-Pattern #36) | Yes | Deny |
| `hardware:camera` | Доступ к камере | Yes | Deny |
| `hardware:microphone` | Доступ к микрофону | Yes | Deny |

`external-process` (уже определена в Plugin SDK §6.1) — обязательная Capability для любого External Tool; `process:spawn` как отдельное имя не вводится (переиспользование, не дублирование).

---

## 7. Data Exchange Patterns

### 7.1 Pattern Selection

| Pattern | Latency | Throughput | Max Size | Complexity |
|---|---|---|---|---|
| STDIN/STDOUT | Low | High | Unlimited (streaming) | Low |
| Temp File | Medium | High | Disk-limited | Low |
| Named Pipe | Low | High | Unlimited | Medium |
| Unix Socket | Low | High | Unlimited | Medium |
| Shared Memory | Very Low | Very High | RAM-limited | High |
| REST API | High | Medium | Depends | Medium |
| gRPC | Medium | High | Unlimited | High |

Отдельный входной и отдельный выходной временный файл — никогда не один и тот же файл для обоих направлений (Anti-Pattern #29).

### 7.2 Streaming Support

```rust
fn stream_to_stdin(
    mut stdin: ChildStdin,
    data: Box<dyn Stream<Item = Result<Chunk, Error>>>,
    cancellation: CancellationToken,
) -> JoinHandle<Result<(), Error>> {
    tokio::spawn(async move {
        while let Some(chunk) = data.next().await {
            if cancellation.is_cancelled() { break; }
            stdin.write_all(&chunk?.data).await?;
        }
        Ok(())
    })
}
```

STDOUT читается потоково с верхней границей на объём, буферизуемый в память; превышение переключает на файловый обмен (Anti-Pattern #30, `max_file_size` §5.4).

---

## 8. Executable Integration (Custom Executables)

### 8.1 User-Defined Tool Descriptor

```json
{
  "descriptor_version": "1",
  "tool": { "id": "user.custom-tool", "name": "My Custom Tool", "version": "1.0.0", "vendor": "user", "category": "Custom" },
  "execution": {
    "type": "cli",
    "executable": "/path/to/my-tool",
    "arguments": [
      {"name": "input", "type": "file", "required": true},
      {"name": "output", "type": "file", "required": true}
    ]
  },
  "capabilities": ["filesystem:read:temp", "filesystem:write:temp"],
  "provenance": { "level": "untrusted", "user_approved": false },
  "limits": { "timeout_seconds": 60, "memory_mb": 256 }
}
```

### 8.2 Executable Provenance Trust (ось, независимая от Plugin Trust Level — см. §1)

| Level | Description | Capabilities | User Approval |
|---|---|---|---|
| trusted | Подписанный, проверенный пользователем | Все запрошенные | Один раз, повторная проверка хеша при каждом запуске (EXT-INVARIANT-019) |
| untrusted | Неподписанный, новый | Только temp | Каждый запуск |
| blocked | Известно вредоносный | Никакие | N/A — не снимается пользовательским согласием (EXT-INVARIANT-037) |

### 8.3 Validation Before Execution
Проверка цифровой подписи (Authenticode, Mach-O signing, ELF signature). Проверка хеша по белому списку. Проверка пути (не системная директория без явного разрешения, EXT-LAW-026). Проверка расширения (`.exe`, `.app`, ELF — платформоспецифично). Антивирусная проверка, если доступен системный API.

---

## 9. Workflow Integration

### 9.1 External Tool as Workflow Node

```yaml
workflow:
  nodes:
    - id: openssl_hash
      type: Operation          # не отдельный NodeType — Workflow Engine §1
      operation: com.openssl.cli.dgst
      parameters: { algorithm: sha256 }
      inputs: { data: input.data }
      outputs: { hash: output.hash }
```

### 9.2 Wrapper Contract

```rust
trait ExternalToolWrapper: Send + Sync {
    fn tool_id(&self) -> &ToolId;
    fn as_operation(&self, params: &ToolParams) -> Result<Box<dyn Operation>, Error>;
    fn as_workflow_node(&self, params: &ToolParams) -> Result<Box<dyn NodeBehavior>, Error>;
}
```

Произведённые `Operation`/`NodeBehavior` подчиняются тем же OP-INVARIANT/WF-INVARIANT, что любая другая Operation/Node, включая явную маркировку `Reversible: No`, если инструмент не гарантирует обратимость (EXT-INVARIANT-039). Кэширование результата (Operation Engine §13) допустимо только для оберток, явно проверенных на детерминизм (EXT-INVARIANT-033/Anti-Pattern #33) — не по умолчанию.

---

## 10. Package Management Integration

### 10.1 Supported Package Managers

| Manager | Platform | Install Command |
|---|---|---|
| Winget | Windows | `winget install {package}` |
| Chocolatey | Windows | `choco install {package}` |
| Scoop | Windows | `scoop install {package}` |
| Homebrew | macOS | `brew install {package}` |
| apt | Linux | `sudo apt install {package}` |
| dnf | Linux | `sudo dnf install {package}` |
| pacman | Linux | `sudo pacman -S {package}` |
| npm | Cross | `npm install -g {package}` |
| pip | Cross | `pip install {package}` |
| cargo | Cross | `cargo install {package}` |

### 10.2 Auto-Install Flow

```
1. Tool requested but not found
2. Check Tool Descriptor for install_command
3. Show user: "Tool X is not installed. Install via Homebrew?"
4. User approves (one-time, для этого конкретного пакета — EXT-INVARIANT-032)
5. Execute package manager command
6. Verify installation
7. Register tool in Registry — БЕЗ автоматического Executable Provenance Trust = trusted (EXT-INVARIANT-033)
```

---

## 11. Testing Model

### 11.1 Test Types

| Type | Description |
|---|---|
| Unit | Тестирование парсинга/валидации Descriptor |
| Integration | Запуск реального инструмента в sandbox |
| Compatibility | Проверка на всех заявленных `platform.os` (Anti-Pattern #49) |
| Performance | Бенчмарки времени запуска и throughput |
| Sandbox Escape | Попытки обойти изоляцию |
| Regression | Повторные запуски на детерминированность |

### 11.2 Mock External Process

```rust
struct MockExternalProcess {
    exit_code: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl MockExternalProcess {
    fn with_output(stdout: &[u8]) -> Self { }
    fn with_error(stderr: &str) -> Self { }
    fn with_timeout() -> Self { }
}
```

---

## 12. External Tool Invariants

EXT-INVARIANT-001: Внешний инструмент никогда не имеет прямого доступа к памяти Core. *Rationale: EXT-LAW-013.*
EXT-INVARIANT-002: Любой внешний процесс можно принудительно остановить. *Rationale: EXT-LAW-003.*
EXT-INVARIANT-003: Каждый запуск журналируется: tool_id, execution_id, PID, аргументы, время. *Rationale: EXT-LAW-007.*
EXT-INVARIANT-004: Все аргументы проходят валидацию и экранирование до запуска. *Rationale: EXT-LAW-020.*
EXT-INVARIANT-005: Внешние процессы не наследуют привилегии процесса DataForge. *Rationale: EXT-LAW-021.*
EXT-INVARIANT-006: Каждая интеграция имеет Tool Descriptor. *Rationale: EXT-LAW-008/009.*
EXT-INVARIANT-007: Каждая интеграция может быть отключена без нарушения Core. *Rationale: EXT-LAW-004, PLG-LAW-007.*
EXT-INVARIANT-008: Каждая интеграция имеет типизированные входы и выходы. *Rationale: EXT-LAW-008.*
EXT-INVARIANT-009: Результаты воспроизводимы при одинаковых входных данных, насколько возможно. *Rationale: EXT-LAW-028.*
EXT-INVARIANT-010: Каждый запуск имеет лимиты: timeout, memory, CPU. *Rationale: EXT-LAW-017.*
EXT-INVARIANT-011: Временные файлы создаются в уникальной изолированной директории. *Rationale: EXT-LAW-032.*
EXT-INVARIANT-012: Переменные окружения фильтруются: только явно разрешённые. *Rationale: EXT-LAW-037.*
EXT-INVARIANT-013: Инструмент не может читать файлы других инструментов без явного контракта. *Rationale: EXT-LAW-033.*
EXT-INVARIANT-014: Сетевой доступ запрещён по умолчанию. *Rationale: EXT-LAW-015.*
EXT-INVARIANT-015: STDERR логируется, а не выводится напрямую пользователю. *Rationale: EXT-LAW-018.*
EXT-INVARIANT-016: Код возврата проверяется; non-zero = ошибка. *Rationale: EXT-LAW-019.*
EXT-INVARIANT-017: Пользователь может просмотреть точную команду до выполнения. *Rationale: EXT-LAW-025.*
EXT-INVARIANT-018: Запуск недоверенного EXE требует явного согласия. *Rationale: EXT-LAW-011.*
EXT-INVARIANT-019: Trusted-бинарник повторно проверяется по хешу при каждом запуске; изменение содержимого переводит его обратно в untrusted. *Rationale: подпись/хеш удостоверяет конкретные байты, не имя файла.*
EXT-INVARIANT-020: Trust Level Plugin и Executable Provenance Trust — независимые оси. *Rationale: §1, §8.2.*
EXT-INVARIANT-021: Ни один Tool Descriptor не регистрируется вне Plugin с Capability `external-process`. *Rationale: PLG-LAW-003.*
EXT-INVARIANT-022: Native-процесс — потомок Plugin Host Process вызывающего Plugin. *Rationale: Architecture §11.*
EXT-INVARIANT-023: Дочерний процесс не переживает завершение родительского Plugin Host Process. *Rationale: предотвращение zombie-процессов (Anti-Pattern #25).*
EXT-INVARIANT-024: Временная директория запуска уничтожается по завершении независимо от исхода. *Rationale: EXT-LAW-032, отсутствие накопления.*
EXT-INVARIANT-025: Ни один аргумент из пользовательских данных не передаётся без `escape_arg`. *Rationale: EXT-LAW-020.*
EXT-INVARIANT-026: STDOUT, интерпретируемый как структурированные данные, валидируется перед использованием как `DataSlice`. *Rationale: exit code 0 не гарантирует корректность содержимого.*
EXT-INVARIANT-027: `dry-run` детерминированно показывает ту же команду, что реальный запуск. *Rationale: EXT-LAW-029, §5.3.*
EXT-INVARIANT-028: Лимиты ресурсов применяются ОС-механизмом до старта процесса. *Rationale: §5.4.*
EXT-INVARIANT-029: Discovery не выполняет бинарный файл для проверки наличия. *Rationale: исполнение непроверенного кода до решения о доверии недопустимо.*
EXT-INVARIANT-030: Reference Tool Descriptor не предоставляет более широких Capability по умолчанию, чем пользовательский Custom Tool с теми же потребностями. *Rationale: §4.2, отсутствие привилегии "по имени".*
EXT-INVARIANT-031: Ни один External Tool не обходит `ExternalToolHost`, вызывая процесс напрямую средствами вне Plugin API. *Rationale: CORE-LAW-003/021.*
EXT-INVARIANT-032: Package Manager Auto-Install требует явного одобрения на конкретный вызов, не переиспользует прошлое согласие. *Rationale: §10.2.*
EXT-INVARIANT-033: Установка через Package Manager не присваивает Executable Provenance Trust = trusted автоматически. *Rationale: §10.2, §8.2.*
EXT-INVARIANT-034: Ни один Tool Descriptor не полагается исключительно на захардкоженный абсолютный путь. *Rationale: §3.1.*
EXT-INVARIANT-035: Переменная окружения, не перечисленная явно, не передаётся процессу. *Rationale: EXT-LAW-012/037.*
EXT-INVARIANT-036: STDERR полностью сохраняется в audit trail независимо от кода возврата. *Rationale: EXT-LAW-007/018.*
EXT-INVARIANT-037: Blocked-статус не снимается пользовательским согласием. *Rationale: §8.2.*
EXT-INVARIANT-038: Каждый `execution_id` — уникальный UUID v7. *Rationale: CORE-LAW-023.*
EXT-INVARIANT-039: Wrapper-произведённые `Operation`/`NodeBehavior` подчиняются тем же OP-INVARIANT/WF-INVARIANT. *Rationale: §9.2, единая модель для всех Operation независимо от происхождения.*
EXT-INVARIANT-040: Sandbox-механизм соответствует фактической ОС хоста; отсутствие поддержки блокирует выполнение, не понижает изоляцию. *Rationale: §6.1.*

---

## 13. Anti-Patterns

1. **Прямой доступ к памяти Core** — нарушение изоляции. Правильно: данные через IPC/файлы.
2. **Скрытое выполнение процессов** — пользователь не знает, что запущено. Правильно: явный запуск с индикацией.
3. **Неявный сетевой доступ** — утечка данных. Правильно: Capability `network:*`.
4. **Бесконечные фоновые процессы** — потребление ресурсов. Правильно: таймауты, лимиты.
5. **Запуск без подписи без согласия** — риск безопасности. Правильно: проверка + user consent.
6. **Хардкоженные пути** — не portable. Правильно: Discovery через PATH.
7. **Невалидированные аргументы** — shell injection. Правильно: валидация + escaping.
8. **Общие глобальные временные файлы** — race conditions, утечки. Правильно: изолированная temp-директория на запуск.
9. **Блокировка UI во время выполнения** — деградация UX. Правильно: async + progress.
10. **Запуск с правами администратора** — эскалация привилегий. Правильно: минимальные права.
11. **Тихая установка без ведома пользователя** — нарушение доверия. Правильно: явное согласие.
12. **Неограниченное потребление ресурсов** — OOM, зависание системы. Правильно: лимиты CPU/памяти/времени.
13. **Скрытые переменные окружения** — недетерминизм. Правильно: контроль environment.
14. **Shell-инъекции через аргументы** — RCE. Правильно: экранирование, raw args.
15. **Неявное доверие внешним программам** — уязвимость нулевого дня. Правильно: Zero Trust модель.
16. **Выполнение GUI-инструмента без Capability `ui:gui`** — обход системы разрешений. Правильно: отдельная явная Capability.
17. **Доверие коду возврата 0 как гарантии корректности вывода** — некоторые инструменты возвращают 0 при частичном сбое. Правильно: валидация фактического содержимого STDOUT.
18. **Переиспользование временной директории между независимыми запусками** — гонка, утечка между Workflow-выполнениями. Правильно: уникальная директория на `execution_id`.
19. **Discovery, выполняющий бинарник для определения версии без песочницы** — исполнение непроверенного кода до решения о доверии. Правильно: версионно-безопасные механизмы метаданных.
20. **`dry-run`, отличающийся от реальной команды** — вводит в заблуждение. Правильно: единый путь построения команды.
21. **Игнорирование `working_directory` и использование текущей директории DataForge** — неожиданный доступ к ФС. Правильно: явная изолированная рабочая директория.
22. **Вызов процесса напрямую из кода Plugin в обход `ExternalToolHost`** — обход брокера Capability. Правильно: единственный путь запуска — контракт `ExternalToolHost`.
23. **Автоприсвоение `trusted` после установки через Package Manager** — установка ≠ аудит. Правильно: Provenance Trust оценивается отдельно.
24. **Built-in Descriptor, наделяющий себя правами без согласия "потому что известный инструмент"** — привилегия по репутации имени. Правильно: та же процедура согласия, что для Custom Tool.
25. **Zombie-процессы после Graceful Shutdown** — утечка ресурсов ОС. Правильно: каскадное завершение потомков.
26. **Смешение STDOUT данных и диагностики в одном потоке** — данные результата загрязнены логами. Правильно: строгое разделение STDOUT/STDERR.
27. **Трактовка любого non-zero кода как одной неразличимой ошибки** — потеря диагностической информации. Правильно: маппинг конкретных кодов на структурированные `ProcessError`.
28. **Блокирующее ожидание вывода без учёта CancellationToken** — отмена без эффекта. Правильно: мониторинг токена параллельно с чтением.
29. **Один и тот же временный файл для входа и выхода** — гонка чтение/запись. Правильно: отдельные файлы.
30. **Отсутствие верхней границы на объём STDOUT в памяти** — OOM при большом выводе. Правильно: потоковое чтение с лимитом, переход на файл.
31. **Игнорирование `platform.os`/`arch` при запуске на неподдерживаемой платформе** — неопределённое поведение. Правильно: проверка совместимости до Discovery.
32. **Несколько версий одного инструмента без явного выбора используемой** — недетерминированный результат. Правильно: явный выбор версии в конфигурации Workflow.
33. **Кэширование результата недетерминированного инструмента как детерминированного** — некорректная оптимизация. Правильно: кэш только для явно проверенных на детерминизм оберток.
34. **Отсутствие таймаута на Discovery** — зависшая проверка блокирует запуск приложения. Правильно: тот же лимит времени, что обычный запуск.
35. **Экспонирование сырых системных путей пользователя в UI без нормализации** — утечка структуры ФС. Правильно: относительные, санитизированные пути.
36. **`network:raw` без отдельного усиленного предупреждения** — сырые сокеты обходят прикладные ограничения. Правильно: отдельное, более заметное предупреждение.
37. **Повторный запуск с идентичными параметрами без проверки дублирования** — конкурентная запись в одну директорию. Правильно: дедупликация на уровне `ExternalToolHost`.
38. **Отсутствие индикатора в UI, что результат — от External Tool** — пользователь не понимает происхождение и уровень доверия. Правильно: визуальная маркировка (аналог AI-маркировки).
39. **Descriptor, объявляющий Capability шире фактического использования** — избыточные права. Правильно: гранулярный запрос по факту использования.
40. **Использование вывода untrusted-инструмента дальше по Workflow без пометки** — то же доверие, что trusted Core Operation. Правильно: пометка в Provenance как менее доверенного.
41. **Единый глобальный таймаут для всех инструментов** — не учитывает природу конкретного инструмента. Правильно: `timeout_seconds` специфичен для Descriptor.
42. **Автоматический перезапуск упавшего процесса без ограничения попыток** — бесконечный цикл при систематической ошибке. Правильно: ограниченный retry с задержкой, затем явная ошибка.
43. **Разная логика Capability-брокеринга для файлов/сети и для процессов** — Duplicate Logic. Правильно: единый брокер в Plugin Engine.
44. **Пропуск проверки подписи для built-in инструментов "потому что они от нас"** — фактический бинарник на диске пользователя не аудирован автоматически. Правильно: проверка хеша/подписи при первом использовании даже для built-in.
45. **Отсутствие способа вручную указать путь к инструменту при неудачном Discovery** — блокирует легитимное использование. Правильно: явный UI-путь ручного указания, проходящий ту же валидацию.
46. **Логирование полного STDOUT/STDIN без ограничения размера** — раздувание логов, утечка данных в диагностику. Правильно: метаданные + усечённый превью.
47. **Continue-on-error по умолчанию для сбойного External Tool в Workflow** — маскирует проблему. Правильно: обычная `NodeError`, обычные Recovery Strategies.
48. **Игнорирование архитектурного несоответствия (x86_64 на aarch64)** — попытка запуска через эмуляцию без предупреждения. Правильно: явная проверка `platform.arch`, предупреждение о деградации.
49. **Публикация Descriptor без Compatibility-тестов на всех заявленных платформах** — незаявленная кроссплатформенность. Правильно: обязательные тесты перед публикацией.
50. **Отсутствие глобального kill switch для категории External Tool целиком** — пользователь не может одним действием отключить весь native-исполняемый код. Правильно: настройка Settings System (Global scope), отключающая брокеринг `external-process` для всех Plugin.

---

## 14. Future Evolution

### 14.1 Planned Extensions
Tool Pipelines (цепочки внешних инструментов через пайпы); Remote Agents (выполнение на удалённых машинах — потребует пересмотра Product Bible §14 Out of Scope "Remote Execution"); GPU Sandboxing; Serverless Tools; Tool Warmup (предзапуск часто используемых); E2E Encryption данных при передаче во внешний процесс.

### 14.2 Backward Compatibility
Tool Descriptor v1 читается всеми будущими версиями. Инструменты, работающие сегодня, работают через 10 лет (compatibility layer).

---

## 15. Governance

### 15.1 Adding New Reference Tool Descriptors
1. RFC с описанием инструмента и Descriptor.
2. Security review: какие Capability нужны, риски.
3. Testing на всех заявленных платформах.
4. Добавление в §4.2 как Community/Verified плагин.
5. Документация + примеры.

### 15.2 Policy: Core vs Plugin (общий) vs Plugin (External Tool)

| Criteria | Core | Plugin (общий) | Plugin — External Tool |
|---|---|---|---|
| Нужен доступ к внутреннему состоянию | ✅ | ❌ | ❌ |
| Детерминированность гарантирована | ✅ | ✅ | ❌ (зависит от инструмента) |
| Производительность критична | ✅ | ✅ | ❌ |
| Существующий native-инструмент | ❌ | ❌ | ✅ |
| Разработка быстрее интеграции | ❌ | ✅ | ❌ |
| Изоляция — WASM/WASI | N/A | ✅ | ❌ (ОС-примитивы, §6.1) |

Таблица уточняет, а не заменяет Plugin SDK §22.1/§23.1 критерии "когда Core, когда Plugin" — третий столбец здесь остаётся внутри категории "Plugin", просто с другим механизмом изоляции.

---

# DIAGRAMS INDEX — дополнительные диаграммы

### Data Exchange Patterns

```mermaid
graph LR
    DF[DataForge / Plugin Host Process] -->|STDIN, streaming| Ext[External Process]
    Ext -->|STDOUT, streaming| DF
    Ext -->|STDERR| Log[Audit Log, не пользователю напрямую]
    DF -.temp file in/out.-> FS[(Изолированная temp-директория)]
    FS -.-> Ext
```

### Sandbox Architecture

```mermaid
graph TD
    subgraph PHP["Plugin Host Process (Architecture §11)"]
        Wrapper["External Tool Wrapper (WASM Plugin code)"]
        Native["Native External Process — дочерний"]
    end
    Wrapper -->|spawn через ExternalToolHost broker| Native
    Native -.ограничен.-> OS["ОС-примитивы: cgroups / Job Object / Seatbelt (§6.1)"]
    Native -.нет доступа к.-> CoreMem["Память Core Engine"]
    Native -.нет доступа к.-> OtherTool["Процессы других инструментов"]
```

### Trust Decision Flowchart

```mermaid
flowchart TD
    Start[Запуск External Tool запрошен] --> Q1{Capability external-process предоставлена?}
    Q1 -- Нет --> Deny1[Отклонено]
    Q1 -- Да --> Q2{Executable Provenance Trust?}
    Q2 -- blocked --> Deny2[Отклонено безусловно, EXT-INVARIANT-037]
    Q2 -- untrusted --> Ask[Запросить согласие на этот запуск]
    Ask -- отказ --> Deny3[Отклонено]
    Ask -- согласие --> Limited[Только filesystem:temp, минимальные лимиты]
    Q2 -- trusted --> Verify{Хеш бинарника совпадает с одобренным?}
    Verify -- Нет --> Reset[Понижение до untrusted, EXT-INVARIANT-019]
    Verify -- Да --> Full[Запрошенные Capability применяются]
    Limited --> Run[Sandbox + Resource Limits + Spawn]
    Full --> Run
```

### Workflow Integration Sequence

```mermaid
sequenceDiagram
    participant WFE as Workflow Engine
    participant OpReg as Operation Registry
    participant Broker as ExternalToolHost (Plugin Engine)
    participant Sandbox as OS Sandbox
    participant Proc as External Process

    WFE->>OpReg: get(operation_id = "com.openssl.cli.dgst")
    OpReg-->>WFE: Operation (ExternalToolWrapper)
    WFE->>Broker: execute(input, params, ctx)
    Broker->>Broker: build_command + escape_arg
    Broker->>Broker: check Capability + Provenance Trust
    Broker->>Sandbox: apply cgroups/Job Object + limits
    Sandbox->>Proc: spawn (child of Plugin Host Process)
    Broker->>Proc: stream STDIN
    Proc-->>Broker: stream STDOUT
    Proc-->>Broker: exit_code
    Broker->>Broker: validate STDOUT before DataSlice
    Broker-->>WFE: Result<DataSlice, OperationError>
```

---

# OUTPUT QUALITY GATES — Проверка

1. **Полнота законов:** 40 EXT-LAW сформулированы, трассированы к PLG-LAW/CORE-LAW/OP-LAW (раздел 2). ✅
2. **Полнота инвариантов:** 40 EXT-INVARIANT сформулированы (раздел 12). ✅
3. **Полнота антипаттернов:** 50 Anti-Patterns сформулированы (раздел 13). ✅
4. **Полнота Descriptor:** все поля документированы (раздел 3). ✅
5. **Полнота Sandbox Model:** Linux, macOS, Windows покрыты с явным объяснением отличия от WASM-модели Plugin SDK (раздел 6.1). ✅
6. **Полнота I/O Patterns:** все методы обмена данными определены (раздел 7.1). ✅
7. **Трассируемость:** каждый EXT-LAW и ключевые инварианты ссылаются на PLG-LAW/CORE-LAW/ARCH-CONSTRAINT. ✅
8. **Непротиворечивость:** явное согласование с четырьмя документами, ранее установившими отсутствие отдельного "External Tool Engine" (раздел 1) — Tool Manifest переименован в Tool Descriptor, Tool Registry живёт внутри Plugin Engine, Capability Catalog расширяет, а не дублирует Plugin SDK §6.1, Trust Model вводит независимую ось Executable Provenance Trust вместо конкурирующей замены Plugin Trust Level. ✅
9. **Реализуемость:** контракты `ToolDescriptor`, `ToolRegistry`, `ExternalToolWrapper`, `ProcessHandle` достаточны для реализации без дополнительных вопросов. ✅
10. **Security-готовность:** модель угроз (вредоносный EXE, shell injection, ресурсное истощение, побег из песочницы, namespace-доверие) покрыта Capability Model, двухосевым Trust Model и 50 Anti-Patterns. ✅

Документ готов.
