# DataForge — Plugin SDK & Extension Platform

**Документ:** `docs/08_PLUGIN_SDK.md`
**Статус:** Исчерпывающее определение платформы расширений DataForge.
**Подчинение:** Полностью подчинён `docs/00_VISION.md`, `docs/01_PRODUCT_BIBLE.md`, `docs/02_ARCHITECTURE.md`, `docs/03_UI_UX_GUIDE.md`, `docs/04_DESIGN_SYSTEM.md`, `docs/05_CORE_ENGINE.md`, `docs/06_OPERATION_ENGINE.md`, `docs/07_WORKFLOW_ENGINE.md`.
**Не описывает:** реализацию операций внутри Core, отображение плагинов в UI, серверную часть Marketplace.

---

## 0. Plugin SDK Glossary

| Term | Definition |
|---|---|
| Plugin | Изолированное расширение, добавляющее функциональность без модификации Core |
| Extension Point | Стабильный контракт (trait), через который плагин расширяет систему |
| Manifest | Декларативное описание плагина: ID, версия, зависимости, права, точки входа |
| Capability | Именованное разрешение на доступ к ресурсу (файлы, сеть, GPU) |
| Sandbox | Изолированная среда выполнения (WASM/WASI внутри Plugin Host Process) с ограниченным доступом к системе |
| Plugin Host | Рантайм, управляющий жизненным циклом плагинов |
| Plugin Registry | Локальный реестр установленных плагинов |
| Marketplace | Внешний сервис для публикации и распространения плагинов |
| Trust Level | Уровень доверия к плагину: Core, Verified, Community, Untrusted |
| SDK Version | Версия публичного API, на которую написан плагин |
| Plugin Package | Архив (`.dfplugin`), содержащий Manifest, код и ресурсы плагина |
| Entry Point | Экспортируемая плагином функция или структура, реализующая Extension Point |
| Plugin Context | Изолированное окружение, предоставляемое плагину хостом |

---

## 1. Plugin SDK Vision

**Plugin SDK — фундамент экосистемы DataForge.** Если Core — ядро, плагины — всё остальное; ожидаемо, что большая часть функциональности DataForge со временем реализуется через плагины (Vision Law 6 Plugin-first).

**SDK обеспечивает:** безопасность (плагин не может навредить данным/системе, Sandbox by default); стабильность (SemVer, плагин v1.0 работает на Engine 1.x); расширяемость (новые Extension Points не ломают существующие); изоляцию (плагин A не ломает плагин B, не меняет Core напрямую); Developer Experience (`df plugin new` → код → `df plugin test` → `df plugin publish`).

**SDK — это не:** не способ обойти ограничения Core; не способ monkey-patch внутренние API; не способ получить доступ к данным пользователя без согласия; не инструмент для выполнения произвольного кода вне песочницы, кроме доверенных (Core) плагинов.

---

## 2. Plugin Laws

PLG-LAW-001: Каждый плагин использует только публичный SDK API. *(← CORE-LAW-021, Core Engine §17.1)*
PLG-LAW-002: Каждый плагин работает в песочнице по умолчанию. *(← Architecture §16/§34, Product Bible FR-020)*
PLG-LAW-003: Каждый плагин декларирует требуемые Capabilities явно в Manifest. *(← Product Bible RULE-004)*
PLG-LAW-004: Каждый плагин имеет уникальный стабильный идентификатор (reverse domain + name). *(← Operation Engine §3.5 Capability ID)*
PLG-LAW-005: Каждый плагин имеет семантическую версию (SemVer 2.0.0). *(← CORE-LAW-012)*
PLG-LAW-006: Каждый плагин тестируется изолированно от других плагинов. *(← CORE-LAW-015)*
PLG-LAW-007: Каждый плагин может быть установлен, отключён и удалён без нарушения работы приложения. *(← Product Bible FR-021)*
PLG-LAW-008: Каждый плагин может быть безопасно обновлён; миграция данных — обязанность плагина. *(← Architecture §38 Update System)*
PLG-LAW-009: Плагин никогда не изменяет состояние Core напрямую. *(← CORE-LAW-005/006)*
PLG-LAW-010: Публичный SDK API обратно совместим в рамках мажорной версии. *(← Vision Law 18)*
PLG-LAW-011: Capabilities явны и гранулярны. Нет Capability "ALL". *(← Product Bible RULE-004, Architecture Constraint-002)*
PLG-LAW-012: Доверие основано на проверке, а не на обещаниях. *(← Product Bible FR-025)*
PLG-LAW-013: Плагин не может повысить свои привилегии во время выполнения. *(← Architecture §34)*
PLG-LAW-014: Плагин не может обойти систему разрешений через другой плагин. *(← Architecture Constraint-005)*
PLG-LAW-015: Плагин не может блокировать UI-поток. *(← Architecture GOAL-001, Constraint-001)*
PLG-LAW-016: Плагин не может потреблять неограниченные ресурсы. *(← Architecture §34, RISK-007 Bible)*
PLG-LAW-017: Плагин не может взаимодействовать с другими плагинами напрямую. *(← Architecture Constraint-005, CONSTRAINT-016)*
PLG-LAW-018: Все ошибки плагина изолированы. Падение плагина не роняет Core. *(← Architecture §16, §33 PluginReportedError)*
PLG-LAW-019: Плагин не может подменять системные библиотеки или API. *(← CORE-LAW-021)*
PLG-LAW-020: Плагин не может выполняться в фоне без явного разрешения пользователя. *(← UX-LAW-012)*
PLG-LAW-021: Manifest плагина иммутабелен после публикации конкретной версии. *(← CORE-INVARIANT-009 append-only по аналогии)*
PLG-LAW-022: Плагин не может требовать Capability, которую не использует. *(← §6.2)*
PLG-LAW-023: Плагин не может экспортировать данные пользователя без явного действия пользователя. *(← Vision Law 8)*
PLG-LAW-024: Плагин не может использовать недокументированные API. *(← PLG-LAW-001)*
PLG-LAW-025: Каждый плагин имеет документированный жизненный цикл. *(← §8)*
PLG-LAW-026: Плагин не может регистрировать глобальные горячие клавиши без разрешения. *(← UI/UX §19 Customizable)*
PLG-LAW-027: Плагин не может изменять UI за пределами предоставленных ему контейнеров. *(← Design System §3.9 z-index, DS-LAW-020)*
PLG-LAW-028: Плагин не может читать или писать файлы других плагинов. *(← Architecture Constraint-005)*
PLG-LAW-029: Зависимости плагина разрешаются детерминированно; версии фиксируются в lock-файле. *(← CORE-LAW-004)*
PLG-LAW-030: Плагин не может вызывать unsafe-код без пометки и аудита. *(← Core Engine §15.3, Anti-Pattern Unsafe без документирования)*
PLG-LAW-031: Плагин не может использовать eval/dynamic code execution. *(← PLG-LAW-002 Sandbox)*
PLG-LAW-032: Плагин не может устанавливать другие плагины без явного согласия пользователя. *(← UX-LAW-012)*
PLG-LAW-033: Плагин не может изменять свой Manifest во время выполнения. *(← PLG-LAW-021)*
PLG-LAW-034: Плагин не может получать доступ к сети без Capability `network`. *(← Architecture Constraint-002)*
PLG-LAW-035: Плагин не может получать доступ к файловой системе без Capability `filesystem`. *(← Architecture Constraint-002/004)*
PLG-LAW-036: Плагин не может использовать GPU без Capability `gpu`. *(← §6.1)*
PLG-LAW-037: Плагин не может запускать внешние процессы без Capability `external-process`. *(← Core Engine §4.2 ExternalToolHost)*
PLG-LAW-038: Плагин не может читать буфер обмена без Capability `clipboard-read`. *(← §6.1)*
PLG-LAW-039: Плагин не может писать в буфер обмена без Capability `clipboard-write`. *(← §6.1)*
PLG-LAW-040: Каждый плагин имеет документированный changelog между версиями. *(← Vision Law 15)*

---

## 3. Plugin Architecture

### 3.1 High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│ DataForge App                                                │
│ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌─────────────┐       │
│ │  Core    │ │   UI     │ │  Viewer  │ │  AI Engine  │       │
│ └────┬─────┘ └────┬─────┘ └────┬─────┘ └──────┬──────┘       │
│      │            │            │              │              │
│      └────────────┼────────────┼──────────────┘              │
│                    │            │                             │
│           ┌────────┴────────────┴────────┐                    │
│           │        Plugin Host            │                    │
│           │ (Lifecycle, Security, API)    │                    │
│           └────────┬────────────┬─────────┘                    │
│                    │            │                             │
│         ┌──────────┴──┐   ┌─────┴───────────┐                 │
│         │  Plugin A    │   │  Plugin B       │                 │
│         │  (Sandbox)   │   │  (Sandbox)      │                 │
│         └──────────────┘   └─────────────────┘                 │
└─────────────────────────────────────────────────────────────┘
```

Согласовано с Architecture §11/§16: каждый прямоугольник Sandbox — отдельный **Plugin Host Process** (граница ОС-процесса), внутри которого работает WASI-рантайм (граница WASM linear memory) — двухуровневая изоляция, не только логическая на диаграмме.

### 3.2 Plugin Host

```rust
trait PluginHost: Send + Sync {
    fn load_plugin(&self, package: &PluginPackage) -> Result<PluginHandle, PluginError>;
    fn activate_plugin(&self, handle: &PluginHandle) -> Result<(), PluginError>;
    fn deactivate_plugin(&self, handle: &PluginHandle) -> Result<(), PluginError>;
    fn update_plugin(&self, handle: &PluginHandle, new_package: &PluginPackage) -> Result<PluginHandle, PluginError>;
    fn unload_plugin(&self, handle: &PluginHandle) -> Result<(), PluginError>;
    fn loaded_plugins(&self) -> Vec<PluginInfo>;
    fn check_compatibility(&self, manifest: &Manifest) -> CompatibilityResult;
}
```

Это конкретная реализация `PluginHost` контракта, определённого Core Engine (`05_CORE_ENGINE.md` §5.2/§17.1) — Core знает лишь абстрактный трейт, эта реализация принадлежит Plugin Engine.

### 3.3 Plugin Runtime

```rust
trait PluginRuntime: Send + Sync {
    fn load(&self, code: &[u8], manifest: &Manifest) -> Result<Box<dyn PluginInstance>, PluginError>;
    fn create_context(&self, permissions: &Permissions) -> PluginContext;
}

trait PluginInstance: Send {
    fn init(&mut self, ctx: &PluginContext) -> Result<(), PluginError>;
    fn call_entry_point(&self, name: &str, args: &[Value]) -> Result<Value, PluginError>;
    fn shutdown(&mut self) -> Result<(), PluginError>;
}
```

`init()` подчиняется тому же CPU-лимиту, что обычный вызов Extension Point (PLG-INVARIANT-033, Anti-Pattern #33 — зависший `init()` не блокирует остальную систему).

---

## 4. Plugin Types

### 4.1 Category Catalog

| # | Type | Extension Point | Description | Core API Dependency |
|---|---|---|---|---|
| 1 | Operation / Workflow Node | `Operation` trait | Новая операция; появляется в графе как `Operation` Node (Workflow Engine не вводит отдельного `NodeType` для плагинов — см. §4.3) | Operation Engine |
| 2 | Viewer | `Viewer` trait | Новый способ визуализации данных | Viewer Engine |
| 3 | Inspector | `Inspector` trait | Новая панель инспектирования | Inspector API |
| 4 | Importer | `Operation` trait (Source-семантика) | Импорт данных из нового формата | Operation Engine |
| 5 | Exporter | `Operation` trait (Sink-семантика) | Экспорт данных в новый формат | Operation Engine |
| 6 | Parser | `Operation` trait, категория Parsing | Парсинг нового формата данных | Operation Engine §7.6 |
| 7 | Analyzer | `Operation` trait, категория Binary Analysis | Анализ данных (энтропия, паттерны) | Operation Engine §7.7 |
| 8 | Formatter | `Viewer`/`Operation` trait | Форматирование данных для отображения | Viewer Engine |
| 9 | Generator | `Operation` trait (без обязательного входа) | Генерация тестовых/случайных данных | Operation Engine |
| 10 | AI Provider | `AIProvider` trait | Подключение новой AI-модели | AI Engine |
| 11 | Theme | Design Token override | Тема оформления | Design System |
| 12 | Icon Pack | `IconPack` trait | Набор иконок | Design System |
| 13 | Language Pack | `LanguagePack` trait | Локализация | UI Framework |
| 14 | File Format | `StorageBackend`-совместимый `Operation` | Поддержка нового формата файлов | Persistence |
| 15 | Binary Template | `BinaryTemplate` trait | Шаблон разбора бинарных данных | Hex Viewer |
| 16 | Protocol Decoder | `ProtocolDecoder` trait | Декодирование сетевого протокола | Network Viewer |
| 17 | External Tool | `Operation` trait, категория External Tools | Интеграция с внешним инструментом (не отдельный Engine — см. §4.3) | Operation Engine §7.13 |
| 18 | Command | `Command` trait | Новая команда для Command Palette | Command Bus |
| 19 | Search Provider | `SearchProvider` trait | Новый источник поиска (в рамках метаданных, §4.3) | Search System |
| 20 | Template | `WorkflowTemplate` | Шаблон Workflow | Workflow Engine §15 |
| 21 | Automation | External Event subscriber | Автоматизация действий | Event Bus (External Events) |
| 22 | Project Template | `ProjectTemplate` | Шаблон нового проекта | Project System |
| 23 | Diagnostics | `DiagnosticsProvider` trait | Диагностика и health checks | Diagnostics |

### 4.2 Example: Operation Plugin

```rust
use dataforge_sdk::prelude::*;

#[derive(OperationPlugin)]
#[plugin(
    id = "com.example.rot13",
    name = "ROT13 Encoder",
    version = "1.0.0",
    category = "Encoding",
    author = "Jane Doe",
    description = "Encodes text using ROT13 cipher"
)]
struct Rot13Plugin;

#[operation]
impl Rot13Plugin {
    #[execute]
    fn rot13_encode(&self, input: &DataSlice, _params: &Parameters, _ctx: &ExecutionContext) -> Result<DataSlice, OperationError> {
        let text = input.as_text()?;
        let encoded: String = text.chars().map(|c| match c {
            'a'..='m' | 'A'..='M' => (c as u8 + 13) as char,
            'n'..='z' | 'N'..='Z' => (c as u8 - 13) as char,
            _ => c,
        }).collect();
        Ok(DataSlice::from_text(encoded))
    }
}
```

### 4.3 Согласование каталога типов с предыдущими документами

Три расхождения с шаблоном задания разрешены явно:

1. **"Workflow Node" не является отдельным `NodeType`.** `07_WORKFLOW_ENGINE.md` §1 закрыл множество `NodeType` шестью структурными значениями и явно постановил, что Plugin-возможности регистрируются как `Operation`, появляющийся в графе как узел типа `Operation` (WF-INVARIANT-034). Строка №1 этой таблицы объединяет "Operation" и "Workflow Node" в одну запись, чтобы не вводить второй, противоречащий Extension Point.
2. **"External Tool" не зависит от несуществующего "External Tool Engine".** `05_CORE_ENGINE.md` §4.2 и `02_ARCHITECTURE.md` §18 явно постановили, что отдельного движка внешних инструментов не существует — эта функциональность реализуется исключительно как категория `Operation` (Operation Engine §7.13). Строка №17 скорректирована соответственно.
3. **Importer/Exporter/Parser/Analyzer/Formatter/Generator — SDK-эргономика поверх Operation Registry, не отдельные Core-реестры.** Дифференцированные derive-макросы (`#[derive(ImporterPlugin)]` и т. п.) улучшают Developer Experience (§1) и определяют, где именно результат появляется в UI (например, Importer — в меню File ▸ Import, а не в Operations Palette), но все они компилируются в регистрацию через единственный `OperationRegistry::register()` (PLG-INVARIANT-038) — не создают параллельного реестра, что нарушило бы Vision Law 17 (One source of truth per fact).

---

## 5. Plugin Manifest

### 5.1 Manifest Structure

```json
{
  "manifest_version": "1",
  "plugin": {
    "id": "com.example.my-plugin",
    "name": "My Plugin",
    "version": "1.0.0",
    "description": "Description of my plugin",
    "author": { "name": "Jane Doe", "email": "jane@example.com", "url": "https://example.com" },
    "license": "MIT",
    "homepage": "https://example.com/my-plugin",
    "repository": "https://github.com/example/my-plugin",
    "icon": "icon.svg",
    "category": "Encoding",
    "tags": ["base64", "encoding", "example"]
  },
  "engine": { "min_sdk_version": "1.0.0", "max_sdk_version": "1.999.999" },
  "capabilities": ["filesystem:read:project", "network:http"],
  "entry_points": {
    "operations": ["com.example.my-plugin.operations"],
    "commands": ["com.example.my-plugin.commands"]
  },
  "dependencies": { "com.other.library": "^2.0.0" },
  "optional_dependencies": { "com.optional.integration": "^1.0.0" },
  "conflicts": { "com.incompatible.plugin": "<3.0.0" },
  "signature": { "algorithm": "ed25519", "public_key": "abc123...", "signature": "def456..." }
}
```

### 5.2 Manifest Validation
`id`: reverse domain + unique name, `^[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*)+$` — Capability ID, согласовано с Operation Engine §3.5. `version`: строгий SemVer 2.0.0. `capabilities`: только из разрешённого списка §6.1. `entry_points`: каждый ссылается на существующий модуль (PLG-INVARIANT-019). `dependencies`: версии разрешаются по SemVer, детерминированно (PLG-LAW-029). `signature`: обязательна для Verified-плагинов. `license`: обязательное непустое поле (Anti-Pattern #34).

---

## 6. Capability Model

### 6.1 Capability Catalog

| Capability | Description | User Consent Required | Default |
|---|---|---|---|
| `filesystem:read:project` | Чтение файлов в проекте | Yes | Deny |
| `filesystem:write:project` | Запись файлов в проекте | Yes | Deny |
| `filesystem:read:config` | Чтение конфигурации | Yes | Deny |
| `filesystem:write:config` | Запись конфигурации | Yes | Deny |
| `filesystem:read:temp` | Чтение временных файлов | No | Allow |
| `filesystem:write:temp` | Запись временных файлов | No | Allow |
| `network:http` | HTTP/HTTPS запросы | Yes | Deny |
| `network:dns` | DNS-запросы | Yes | Deny |
| `network:raw` | Сырые сокеты | Yes | Deny |
| `clipboard:read` | Чтение из буфера обмена | Yes | Deny |
| `clipboard:write` | Запись в буфер обмена | No | Allow |
| `external-process` | Запуск внешних процессов | Yes | Deny |
| `gpu` | Доступ к GPU | No | Allow |
| `ai:inference` | Использование AI-инференса | No | Allow |
| `ai:training` | Локальное дообучение AI-модели внутри плагина (не относится к Core — Product Bible §13, DataForge сам моделей не обучает) | Yes | Deny |
| `ui:notification` | Показ уведомлений | No | Allow |
| `ui:panel` | Создание UI-панелей | No | Allow |
| `ui:shortcut` | Регистрация горячих клавиш | Yes | Deny |
| `settings:read` | Чтение настроек | No | Allow |
| `settings:write` | Запись настроек | Yes | Deny |
| `project:read` | Чтение структуры проекта | No | Allow |
| `project:write` | Изменение проекта | Yes | Deny |
| `workflow:read` | Чтение Workflow | No | Allow |
| `workflow:execute` | Запуск Workflow | Yes | Deny |

### 6.2 Capability Rules
Capability, требующая согласия, показывается при установке. Пользователь отзывает Capability в любой момент; отзыв деактивирует плагин до восстановления разрешения (проверка — при каждом использовании, не по кэшу, PLG-INVARIANT-020). Плагин не может запросить Capability, не объявленную в Manifest. Объявленная, но неиспользуемая Capability — предупреждение при аудите (PLG-LAW-022).

---

## 7. Trust Model

| Level | Description | Signature | Sandbox | Capability Limits |
|---|---|---|---|---|
| Core | Встроенный в DataForge | N/A (часть Core) | None | Полный доступ |
| Verified Publisher | Автор подтверждён, код аудирован | Ed25519 | Relaxed | Запрошенные Capability |
| Community | Плагин из Marketplace | Ed25519 (автоматическая) | Standard | Запрошенные Capability (ограничены) |
| Untrusted | Плагин из неизвестного источника | None или самоподписанный | Strict | Только `filesystem:temp`, `ui:notification` |

Четыре уровня этой таблицы — то же множество, что Trust Levels Operation Engine §14.1 (Trusted/Verified/Community/Untrusted): "Core" здесь и "Trusted" там — один и тот же уровень, названный для аудитории разработчиков плагинов, которые никогда сами не окажутся на этом уровне.

---

## 8. Plugin Lifecycle

| State | Description |
|---|---|
| Downloaded | Пакет загружен, но не загружен в память |
| Loaded | Код загружен, Manifest проверен |
| Initialized | Плагин инициализирован, зависимости разрешены |
| Active | Плагин активен, Extension Points зарегистрированы |
| Inactive | Плагин деактивирован, Extension Points удалены |
| Updating | Происходит обновление плагина |
| Error | Плагин завершился с ошибкой |
| Removed | Плагин удалён, все данные очищены |

```mermaid
stateDiagram-v2
    [*] --> Downloaded: пакет .dfplugin получен
    Downloaded --> Loaded: Manifest валиден (§5.2)
    Downloaded --> Error: Manifest невалиден
    Loaded --> Initialized: зависимости разрешены (dependencies/conflicts)
    Loaded --> Error: зависимости неразрешимы
    Initialized --> Active: activate_plugin — Extension Points зарегистрированы
    Active --> Inactive: deactivate_plugin — Extension Points сняты
    Inactive --> Active: повторная активация
    Active --> Updating: update_plugin — старая версия остаётся Active
    Updating --> Active: новая версия успешно инициализирована
    Updating --> Active: сбой — откат к старой версии (PLG-INVARIANT-027)
    Active --> Error: необработанное исключение внутри Sandbox
    Inactive --> Error: сбой при повторной активации
    Error --> Inactive: пользователь перезапускает плагин
    Inactive --> Removed: unload_plugin
    Error --> Removed: unload_plugin
    Removed --> [*]
```

---

## 9. Extension Points

### 9.1 What Can Be Extended

| Extension Point | Registration | Plugin Type |
|---|---|---|
| operations | `registry.register_operation()` | Operation / Importer / Exporter / Parser / Analyzer / Generator / External Tool |
| workflow_templates | `registry.register_template()` | Template Plugin |
| viewers | `registry.register_viewer()` | Viewer Plugin |
| inspectors | `registry.register_inspector()` | Inspector Plugin |
| ai_providers | `registry.register_ai_provider()` | AI Provider Plugin |
| themes | `registry.register_theme()` | Theme Plugin |
| icon_packs | `registry.register_icon_pack()` | Icon Pack Plugin |
| language_packs | `registry.register_language_pack()` | Language Pack Plugin |
| commands | `registry.register_command()` | Command Plugin |
| search_providers | `registry.register_search_provider()` | Search Provider Plugin |
| project_templates | `registry.register_project_template()` | Project Template Plugin |
| diagnostics | `registry.register_diagnostics()` | Diagnostics Plugin |
| binary_templates | `registry.register_binary_template()` | Binary Template Plugin |
| protocol_decoders | `registry.register_protocol_decoder()` | Protocol Decoder Plugin |

### 9.2 What Cannot Be Extended
Core Engine (изменение Core); Plugin Host (управление плагинами); Security Model (обход ограничений); Sandbox implementation (выход из песочницы); реестр Extension Points сам по себе (новый Extension Point — только через обновление SDK, §17.1, PLG-INVARIANT-032).

---

## 10. Plugin Development Kit

### 10.1 CLI

```bash
df plugin new my-plugin --type operation

my-plugin/
├── Cargo.toml
├── manifest.json
├── src/
│   └── lib.rs
├── tests/
│   └── integration.rs
├── examples/
│   └── usage.dfworkflow
└── README.md
```

### 10.2 Commands

```bash
df plugin new <name>       # Создать новый плагин
df plugin build            # Собрать плагин
df plugin test              # Запустить тесты в sandbox
df plugin run                # Запустить плагин локально
df plugin debug               # Отладка плагина
df plugin package               # Создать .dfplugin пакет
df plugin publish                  # Опубликовать в Marketplace (требует lint+test, Anti-Pattern #39)
df plugin update                     # Обновить зависимости
df plugin lint                          # Проверить на соответствие стандартам
df plugin docs                             # Сгенерировать документацию
```

### 10.3 SDK Crate

```toml
[dependencies]
dataforge-sdk = "1.0.0"

[dev-dependencies]
dataforge-sdk-test = "1.0.0"
```

---

## 11. Testing Model

### 11.1 Test Environment

```rust
use dataforge_sdk_test::prelude::*;

#[test]
fn test_my_plugin() {
    let mut env = TestEnv::new(); // использует те же ResourceLimits, что Production Plugin Host (Anti-Pattern #24)
    let plugin = env.load_plugin("my-plugin.dfplugin").unwrap();
    env.activate_plugin(&plugin).unwrap();
    let input = DataSlice::from("test");
    let result = env.execute_operation("com.example.my-op", &input).unwrap();
    assert_eq!(result.as_text().unwrap(), "expected");
}
```

### 11.2 Required Tests per Plugin
Unit (корректность каждой entry point); Integration (работа с реальным SDK); Compatibility (заявленные версии SDK); Security (не выходит за пределы запрошенных Capability, воспроизводит Marketplace-аудит локально, PLG-INVARIANT-040); Performance (укладывается в лимиты, размеры 1KB/1MB/100MB — согласовано с Operation Engine §12.3); Migration (обновление не теряет данные).

---

## 12. Security Model

### 12.1 Sandbox Implementation
Технология: WebAssembly (WASM) + WASI. **Двухуровневая изоляция** (согласовано с Architecture §11/§16/§34): (1) каждый плагин — отдельный **Plugin Host Process** (граница ОС-процесса); (2) внутри процесса — отдельный WASM-инстанс с линейной памятью (PLG-INVARIANT-021, ни один плагин не адресует память другого). I/O — только через WASI-интерфейсы, проброшенные хостом. Сеть — только через виртуальные сокеты, фильтруемые хостом. Файловая система — виртуальная, с префиксами.

### 12.2 Resource Limits

| Resource | Default Limit | Overridable |
|---|---|---|
| Память (на плагин) | 256 MB | Yes (через Capability) |
| CPU время (на вызов) | 30 секунд | Yes |
| Файловые дескрипторы | 16 | No |
| Сетевые соединения | 4 | Yes (через Capability) |
| Глубина рекурсии | 64 | No |
| Размер пакета | 50 MB | No |

Лимит применяется до фактического исчерпания ресурса — Plugin Host прерывает плагин на достижении лимита, не постфактум (PLG-INVARIANT-035).

---

## 13. Versioning & Compatibility

### 13.1 SDK Versioning

```
SDK Version: MAJOR.MINOR.PATCH
MAJOR: Breaking changes
MINOR: New features (новые API, новые Extension Points)
PATCH: Bug fixes
```

### 13.2 Compatibility Matrix

| Plugin SDK | Engine 1.0 | Engine 1.1 | Engine 2.0 |
|---|---|---|---|
| SDK 1.0 | ✅ Full | ✅ Full | ✅ Compat mode |
| SDK 1.1 | ❌ (too new) | ✅ Full | ✅ Compat mode |
| SDK 2.0 | ❌ | ❌ | ✅ Full |

### 13.3 Deprecation Policy
API помечается `#[deprecated(since = "...", note = "удаляется в vX.0")]` за 1 минорную версию до удаления, с обязательным указанием целевой версии удаления (Anti-Pattern #48). Deprecated API работает весь период. Удаление — только в мажорной версии. LTS-версии SDK поддерживаются 3 года.

---

## 14. Plugin Invariants

PLG-INVARIANT-001: Core никогда не зависит от плагина; зависимость всегда в обратную сторону. *Rationale: CORE-LAW-003.*
PLG-INVARIANT-002: Плагин никогда не имеет прямого доступа к внутреннему состоянию Core. *Rationale: CORE-LAW-005.*
PLG-INVARIANT-003: Плагин использует только публичный SDK API. *Rationale: PLG-LAW-001.*
PLG-INVARIANT-004: Любой плагин можно отключить без нарушения работы Core. *Rationale: PLG-LAW-007.*
PLG-INVARIANT-005: Все плагины имеют корректный Manifest. *Rationale: §5.2.*
PLG-INVARIANT-006: Все плагины имеют семантическую версию. *Rationale: PLG-LAW-005.*
PLG-INVARIANT-007: Все плагины проходят валидацию Manifest перед загрузкой. *Rationale: Fail Fast.*
PLG-INVARIANT-008: Плагин может быть безопасно обновлён; старая версия сохраняется до успешной активации новой. *Rationale: атомарность обновления.*
PLG-INVARIANT-009: Плагин может быть безопасно удалён; все его данные удаляются, если не помечены persistent. *Rationale: PLG-LAW-007.*
PLG-INVARIANT-010: Плагин не может обойти систему Capabilities. *Rationale: PLG-LAW-011.*
PLG-INVARIANT-011: Плагин не может повысить свои Capabilities во время выполнения. *Rationale: PLG-LAW-013.*
PLG-INVARIANT-012: Плагин не может получить Capability, не объявленную в Manifest. *Rationale: PLG-LAW-022.*
PLG-INVARIANT-013: Падение плагина не влияет на Core и другие плагины. *Rationale: PLG-LAW-018.*
PLG-INVARIANT-014: Плагин не может блокировать основной поток приложения. *Rationale: PLG-LAW-015.*
PLG-INVARIANT-015: Плагин не может потреблять неограниченные ресурсы. *Rationale: PLG-LAW-016.*
PLG-INVARIANT-016: Плагин не может получить доступ к файлам другого плагина без явного контракта. *Rationale: PLG-LAW-028.*
PLG-INVARIANT-017: Плагин не может перехватывать вызовы другого плагина. *Rationale: PLG-LAW-017.*
PLG-INVARIANT-018: Плагин не может подменять системные API. *Rationale: PLG-LAW-019.*
PLG-INVARIANT-019: Обновление плагина не объявляет меньше Capability, чем фактически использует новая версия кода. *Rationale: расширение неявного объёма прав запрещено (PLG-LAW-022 на обновлениях).*
PLG-INVARIANT-020: Отзыв Capability обнаруживается плагином не позже следующего вызова, требующего эту Capability. *Rationale: PLG-INVARIANT-011, не кэшированное разрешение.*
PLG-INVARIANT-021: WASM-инстанс одного плагина не имеет адресуемого доступа к линейной памяти другого. *Rationale: двухуровневая изоляция §12.1.*
PLG-INVARIANT-022: Опубликованный Manifest конкретной версии идентичен байт-в-байт при каждой последующей загрузке. *Rationale: PLG-LAW-021.*
PLG-INVARIANT-023: Компиляция плагина в WASM детерминирована для данного исходного кода и версии тулчейна. *Rationale: CORE-LAW-004 на уровне сборки.*
PLG-INVARIANT-024: Ни один Extension Point не вызывается для плагина с невалидным Manifest. *Rationale: §5.2.*
PLG-INVARIANT-025: Удаление плагина освобождает все Capability-гранты; они не переносятся на переустановку без повторного согласия. *Rationale: PLG-LAW-023.*
PLG-INVARIANT-026: Два плагина с одинаковым `id`, но разными подписями, не активны одновременно. *Rationale: предотвращение подмены/namespace squatting (Anti-Pattern #31).*
PLG-INVARIANT-027: Обновление плагина сохраняет старую версию активной до успешной инициализации новой. *Rationale: атомарность перехода.*
PLG-INVARIANT-028: Ни один Command, зарегистрированный плагином, не обходит Command Bus. *Rationale: Core Engine §7, CORE-LAW-006.*
PLG-INVARIANT-029: Automation-плагин получает только External Events. *Rationale: Architecture §8.4, изоляция Internal Events.*
PLG-INVARIANT-030: Search Provider плагин не индексирует содержимое Data Slice сверх охвата Global Search. *Rationale: UI/UX §13.1, отсутствие незаявленной FR-функциональности полнотекстового поиска.*
PLG-INVARIANT-031: Theme-плагин выражает изменения исключительно через Design Token override. *Rationale: DS-LAW-020.*
PLG-INVARIANT-032: Плагин не может зарегистрировать Extension Point вне каталога §9.1. *Rationale: §9.2, набор закрыт без обновления SDK.*
PLG-INVARIANT-033: Fuzz-тестирование не обнаруживает путь выхода за пределы Capability за согласованный период до допуска в Marketplace. *Rationale: аналог Operation Engine OP-INVARIANT-029.*
PLG-INVARIANT-034: Untrusted-плагин ограничен `{filesystem:temp, ui:notification}` независимо от заявленного Manifest. *Rationale: §7 Trust Model.*
PLG-INVARIANT-035: Ресурсный лимит применяется до фактического исчерпания ресурса. *Rationale: §12.2.*
PLG-INVARIANT-036: Diff между версиями Manifest включает явный список изменённых Capability, видимый пользователю. *Rationale: осознанное согласие на обновление.*
PLG-INVARIANT-037: Ни один плагин не регистрирует Extension Point дважды под тем же именем без `unregister`. *Rationale: согласовано с Operation Engine OP-INVARIANT-012.*
PLG-INVARIANT-038: Importer/Exporter-плагин регистрируется как обычная `Operation`; отдельного реестра для них не существует. *Rationale: §4.3, Vision Law 17.*
PLG-INVARIANT-039: External Tool плагин не получает более широких Capability, чем любой другой плагин той же Trust Level. *Rationale: привилегия проистекает из Trust Level, не из категории плагина.*
PLG-INVARIANT-040: Локальный `df plugin test` воспроизводит те же ограничения Capability/Sandbox, что Marketplace-аудит. *Rationale: раннее обнаружение нарушений автором.*

---

## 15. Anti-Patterns

1. **Прямой доступ к внутренним API Core** — ломает Safe Core. Правильно: публичный SDK API.
2. **Reflection/интроспекция внутренних структур** — нестабильно, ломается при обновлении. Правильно: строгая типизация через контракты.
3. **Скрытые Capabilities** — пользователь не знает, что делает плагин. Правильно: явное объявление в Manifest.
4. **Глобальное изменяемое состояние** — недетерминизм, гонки данных. Правильно: состояние через `PluginContext`.
5. **Monkey-patching системных функций** — ломает Core и другие плагины. Правильно: Extension Points.
6. **Нарушение обратной совместимости в публичном API** — ломает все существующие плагины. Правильно: SemVer + deprecation period.
7. **Неявные зависимости между плагинами** — сложно разрешать, порядок загрузки непредсказуем. Правильно: явные зависимости в Manifest.
8. **unsafe-код без аудита** — риск безопасности памяти. Правильно: `unsafe` только с документированием (`// SAFETY:`).
9. **Жёсткая привязка Plugin A → Plugin B** — хрупкая экосистема. Правильно: опциональные зависимости.
10. **Блокирующая инициализация** — задерживает запуск приложения. Правильно: ленивая инициализация.
11. **Запрос широкой Capability вместо гранулярной** — нарушает PLG-LAW-011. Правильно: максимально узкая Capability.
12. **Кэширование отозванной Capability** — плагин продолжает действовать после отзыва. Правильно: проверка при каждом использовании.
13. **Динамическая загрузка кода после установки (eval/dlopen)** — обходит аудит. Правильно: весь код — часть аудированного пакета.
14. **Зависимость от порядка загрузки плагинов** — недетерминированное поведение. Правильно: явные зависимости в Manifest.
15. **Утечка внутреннего состояния Core через ошибку, возвращаемую плагину** — плагин получает недоступные данные. Правильно: санитизация ошибок на границе Plugin Host.
16. **Завышенный `max_sdk_version` "на будущее"** — плагин ломается на непротестированной версии. Правильно: только реально протестированные версии.
17. **Поведение, зависящее от того, идёт ли аудит** ("detection evasion") — обман процесса верификации. Правильно: детерминированное поведение независимо от контекста вызова.
18. **Хранение данных вне предоставленной директории Sandbox** — обход изоляции ФС. Правильно: запись только в предоставленный scope.
19. **Extension Point без записи в `entry_points` Manifest** — невозможна статическая проверка состава. Правильно: явный список в Manifest.
20. **Обновление с идентичным номером версии, но другим содержимым** — нарушает воспроизводимость установки. Правильно: любое изменение — новая версия SemVer.
21. **Игнорирование `conflicts` при установке** — повреждение общего состояния. Правильно: проверка `conflicts`/`dependencies` до активации.
22. **Рост памяти без освобождения между вызовами** — превышение лимита со временем. Правильно: явное освобождение ресурсов; отслеживание тренда.
23. **Регистрация горячей клавиши без `ui:shortcut`** — обход системы разрешений. Правильно: явная Capability и согласие.
24. **`TestEnv`, не воспроизводящий реальные лимиты Sandbox** — плагин проходит тесты, но падает в продакшне. Правильно: те же `ResourceLimits`, что Production.
25. **Несколько Extension Point в одном неразделимом модуле** — невозможно отключить один независимо. Правильно: независимая активация там, где осмысленно.
26. **AI Provider, отправляющий данные без предварительного показа что именно** — нарушает Architecture §17 Privacy. Правильно: тот же Privacy Popover, что для AI Engine.
27. **Собственная реализация криптографии вместо предоставленной** — риск некорректной криптографии. Правильно: только Operation Engine Hashing/Encryption категории.
28. **Самостоятельное повышение Trust Level плагином** — Trust Level не является полем Manifest. Правильно: вычисляется исключительно процессом аудита.
29. **Циклическая зависимость между плагинами** — невозможно определить порядок активации. Правильно: обнаружение цикла при установке, явная ошибка.
30. **Недетерминированные ID для воспроизводимых сущностей** — ломает Golden Test/Replay Workflow. Правильно: детерминированная генерация через переданный seed/Context.
31. **Namespace Squatting** — `id`, совпадающий с доверенным издателем, принадлежащий другому автору. Правильно: reverse-domain `id` привязан к верифицированному владению доменом при Verified-публикации.
32. **Повторное использование WASM-инстанса между сессиями без сброса состояния** — утечка данных между проектами. Правильно: новый инстанс на активацию, если не объявлен явно stateless-safe.
33. **Отсутствие таймаута на `init()`** — зависание блокирует активацию системы. Правильно: тот же CPU-лимит, что обычный вызов.
34. **Публикация без `license`** — юридическая неопределённость. Правильно: `license` — обязательное поле.
35. **UI плагина поверх системных диалогов (z-index override)** — нарушает визуальную предсказуемость. Правильно: контейнер плагина ограничен предоставленным слоем.
36. **Молчаливое понижение функциональности при отсутствии опциональной зависимости** — пользователь не понимает, почему функция недоступна. Правильно: явное сообщение.
37. **Хранение Capability-грантов вне аудируемого журнала** — невозможен аудит согласий. Правильно: гранты — часть Command Log.
38. **Бинарные зависимости произвольной архитектуры внутри `.dfplugin`** — обход песочницы. Правильно: единственный артефакт — WASM/WASI.
39. **Пропуск локального `lint`/`test` перед `publish`** — некачественные плагины попадают в очередь аудита. Правильно: `publish` требует успешных `lint`+`test`.
40. **Оценка производительности только на тривиальных данных** — деградация на реальных объёмах пропущена аудитом. Правильно: тесты на 1KB/1MB/100MB.
41. **Реклама или партнёрский контент внутри UI-контейнера плагина** — нарушает Product Values (без тёмных паттернов). Правильно: монетизация только через официальный механизм (§16.1, зарезервировано).
42. **Command без namespace-префикса, совпадающий с именем команды Core** — путаница в Command Palette. Правильно: команды плагина всегда префиксуются его `id`.
43. **Тихий даунгрейд зависимости ниже версии в lock-файле** — нарушает детерминированное разрешение зависимостей. Правильно: lock-файл — обязательный источник истины.
44. **Продолжение вызовов Extension Point в плагин в состоянии `Error`** — неопределённое поведение. Правильно: переход в `Error` немедленно снимает регистрацию.
45. **Игнорирование `max_sdk_version` при загрузке на более новом Engine** — запуск на несовместимой версии без предупреждения. Правильно: `check_compatibility` — обязательный шаг перед `load_plugin`.
46. **Встраивание неаудированного стороннего кода внутрь Verified-плагина** — Verified-статус не распространяется автоматически. Правильно: любая встроенная зависимость подлежит тому же аудиту.
47. **Отсутствие diff Capability при обновлении, видимого пользователю** — согласие вслепую. Правильно: обязательный показ изменений Capability перед подтверждением.
48. **`#[deprecated]` без указания версии удаления** — разработчик не знает срок миграции. Правильно: атрибут всегда содержит целевую версию.
49. **Diagnostics Provider, собирающий данные без охвата Telemetry-политики Core** — обход opt-in через "диагностику". Правильно: те же правила opt-in/anonymization, что Core Telemetry.
50. **Документация плагина не соответствует фактическому Capability-профилю** — вводит пользователя в заблуждение. Правильно: Marketplace-аудит сверяет описание с фактическими Capability.

---

## 16. Future Evolution

### 16.1 Planned Extensions
Plugin Hot Reload (перезагрузка без перезапуска приложения); Plugin-to-Plugin Contracts (стабильные API межплагинного взаимодействия — потребует пересмотра PLG-LAW-017 через Evolution Rules Vision); Plugin Analytics (анонимная статистика, opt-in, подчинена тем же правилам, что Architecture §40 Telemetry); Plugin Monetization (платные плагины в Marketplace — реализация Anti-Pattern #41's "официальный механизм"); Plugin Federation (распределённое выполнение плагинов).

### 16.2 Backward Compatibility Promise
Plugin SDK 1.x API поддерживается во всех Engine 1.x. SDK 1.x работает в Engine 2.x через compatibility layer. Deprecated API поддерживается минимум 1 год. LTS-версии SDK — 3 года.

---

## 17. Governance

### 17.1 Adding New Extension Points
1. RFC с описанием нового Extension Point.
2. Review командой Platform (2+ архитектора).
3. Проверка: реализуемо ли без нового Extension Point (например, через существующий `Operation`, §4.3)?
4. Реализация в минорной версии SDK.
5. Документация + примеры.
6. Стабилизация в следующей мажорной версии.

### 17.2 Modifying Existing API
Non-breaking (методы, параметры с default) — минорная версия. Breaking (сигнатуры, удаление) — мажорная версия. Deprecation — 1 минорная версия предупреждения перед удалением.

---

# DIAGRAMS INDEX — дополнительные диаграммы

### Plugin Loading Sequence

```mermaid
sequenceDiagram
    participant User
    participant PLS as PluginService
    participant Host as Plugin Host
    participant Runtime as Plugin Runtime
    participant WASM as WASM Sandbox

    User->>PLS: install(package)
    PLS->>Host: load_plugin(package)
    Host->>Host: validate Manifest (§5.2)
    Host-->>PLS: declared Capabilities
    PLS-->>User: показать запрошенные Capability
    User->>PLS: подтвердить
    PLS->>Host: activate_plugin(handle)
    Host->>Runtime: load(code, manifest)
    Runtime->>WASM: spawn instance (Plugin Host Process)
    WASM-->>Runtime: ready
    Runtime->>WASM: init(ctx)
    WASM-->>Host: Extension Points зарегистрированы
    Host-->>PLS: Active
```

### Capability Request Flow

```mermaid
flowchart TD
    A[Плагин вызывает Capability-gated API] --> B{Capability объявлена в Manifest?}
    B -- Нет --> C[Отклонено: PLG-LAW-022]
    B -- Да --> D{Пользователь предоставил согласие?}
    D -- Нет --> E[Отклонено: ожидание согласия]
    D -- Да, но отозвано --> F[Отклонено: PLG-INVARIANT-020]
    D -- Да, активно --> G{Trust Level допускает эту Capability?}
    G -- Нет, например Untrusted --> H[Отклонено: PLG-INVARIANT-034]
    G -- Да --> I[Вызов выполнен через WASI-брокер]
```

### Trust Level Decision Tree

```mermaid
flowchart TD
    Start[Плагин загружается] --> Q1{Источник — Core?}
    Q1 -- Да --> Core[Trust Level: Core]
    Q1 -- Нет --> Q2{Прошёл ручной аудит издателя?}
    Q2 -- Да, подпись Ed25519 верифицирована --> Verified[Trust Level: Verified]
    Q2 -- Нет --> Q3{Прошёл автоматический аудит Marketplace?}
    Q3 -- Да --> Community[Trust Level: Community]
    Q3 -- Нет / установлен вручную --> Untrusted[Trust Level: Untrusted]
```

---

# OUTPUT QUALITY GATES — Проверка

1. **Полнота законов:** 40 PLG-LAW сформулированы, трассированы к CORE-LAW/Architecture/Product Bible/Vision (раздел 2). ✅
2. **Полнота инвариантов:** 40 PLG-INVARIANT сформулированы (раздел 14). ✅
3. **Полнота антипаттернов:** 50 Anti-Patterns сформулированы (раздел 15). ✅
4. **Полнота Capability Model:** все Capability определены с consent requirements (раздел 6.1). ✅
5. **Полнота Plugin Types:** 23 типа с Extension Point и явным согласованием расхождений с прежними документами (раздел 4). ✅
6. **Полнота Manifest:** каждое поле документировано (раздел 5). ✅
7. **Полнота Lifecycle:** 8 состояний и все переходы определены с диаграммой (раздел 8). ✅
8. **Трассируемость:** каждый PLG-LAW и ключевые инварианты ссылаются на CORE-LAW/WF-LAW/OP-LAW/ARCH-CONSTRAINT/Vision Law. ✅
9. **Непротиворечивость:** явное согласование Plugin Type Catalog с Workflow Engine §1 (NodeType) и Core Engine §4.2/Architecture §18 (несуществующий External Tool Engine) — раздел 4.3; двухуровневый Sandbox согласован с Architecture §11/§16 — раздел 12.1; Trust Levels переиспользованы из Operation Engine §14.1 — раздел 7. ✅
10. **Developer-готовность:** CLI (раздел 10), пример плагина (раздел 4.2), тестовое окружение (раздел 11.1) достаточны для создания рабочего плагина без дополнительных вопросов. ✅
11. **Security-готовность:** Capability Model (раздел 6), Trust Model (раздел 7), двухуровневый Sandbox (раздел 12.1), Resource Limits (раздел 12.2) и 50 Anti-Patterns покрывают основные векторы атаки (эскалация привилегий, утечка между плагинами, обход аудита, ресурсное истощение). ✅

Документ готов.
