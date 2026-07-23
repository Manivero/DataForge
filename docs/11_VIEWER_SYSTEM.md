# DataForge — Viewer System

**Документ:** `docs/11_VIEWER_SYSTEM.md`
**Статус:** Исчерпывающее определение системы визуализации — глаз DataForge.
**Подчинение:** Полностью подчинён всем документам `docs/00_VISION.md` — `docs/10_AI_SYSTEM.md`.
**Не описывает:** хранение данных в Core (Core Engine), выполнение операций (Operation Engine), визуальный стиль конкретных элементов (UI/UX Guide, Design System).

---

## 0. Viewer System Glossary

| Term | Definition |
|---|---|
| Viewer | Компонент визуализации, отображающий данные определённого типа |
| Viewport | Видимая область Viewer, которая рендерится на экране |
| Virtual Rendering | Техника рендеринга только видимой части данных |
| Tile | Прямоугольный блок рендеринга, кэшируемый на GPU |
| Selection | Выделенная пользователем область данных (байты, узлы, строки) |
| Cursor | Позиция в данных (адрес, строка, offset) |
| Synchronization | Механизм согласования selection/cursor/scroll между Viewer |
| Annotation | Пользовательская или AI-генерируемая метка на данных |
| Overlay | Дополнительный визуальный слой поверх данных (подсветка, аннотации) |
| Data Reference | Неизменяемая ссылка на данные (`Arc<DataSlice>`), разделяемая между Viewer |
| Viewer Contract | Стабильный trait, который реализует каждый Viewer |
| Frame Budget | Максимальное время на рендеринг одного кадра (16.6ms для 60 FPS) |

---

## 1. Viewer Vision

**Viewer System — глаза DataForge.** Данные без визуализации — просто байты; Viewer превращает байты в понимание.

**Viewer System обеспечивает:** множественные перспективы (Hex+Text+JSON+Entropy одновременно); синхронизацию (выделение в одном — подсветка во всех); производительность (терабайтные файлы, 60 FPS, UI никогда не блокируется); расширяемость (SDK, новый формат → новый Viewer); безопасность (Viewer не владеет данными, сбой Viewer не портит данные).

**Viewer System — это не:** не редактор (чтение — primary, редактирование — explicit opt-in); не монолит; не привязана к форматам файлов (работает с `DataSlice`, не с `.pdf`/`.exe`).

**Согласование с предыдущими документами.** `02_ARCHITECTURE.md` §15 установила две структурные гарантии, которые этот документ обязан сохранить буквально: (1) "ни один Viewer не имеет метода записи в Data Slice — структурная гарантия на уровне трейта"; (2) "взаимодействие пользователя внутри Viewer порождает Command через Command Bus, а не прямую мутацию". Раздел 7 (Editing Model) специфицирует это именно так — `EditableViewer` не мутирует данные напрямую и не хранит собственный стек Undo/Redo (тот живёт единственно в Core Engine §7.3, Vision Law 17 One source of truth). Кроме того, Product Bible §3 явно определяет DataForge как **не** Reverse Engineering Tool уровня Ghidra/Binary Ninja — поэтому Viewer Catalog (раздел 6) не включает полноценный Disassembly Viewer в список Core; он перенесён в категорию Plugin Viewers с явным обоснованием (§6.3).

---

## 2. Viewer Laws

VWR-LAW-001: Viewer никогда не владеет данными; получает `Arc<DataSlice>`. *(← CORE-LAW-005, Architecture §15)*
VWR-LAW-002: Рендеринг никогда не изменяет данные; Read-only — default, Edit — explicit mode. *(← Vision Law 1)*
VWR-LAW-003: Один набор данных отображается N Viewer одновременно без копирования. *(← Architecture §25 Memory Model)*
VWR-LAW-004: Все Viewer используют единый контракт `trait Viewer`. *(← CORE-LAW-021)*
VWR-LAW-005: Любой Viewer может быть выгружен без нарушения работы приложения. *(← PLG-LAW-007 по аналогии)*
VWR-LAW-006: Все Viewer поддерживают виртуализацию, если данных больше размера экрана. *(← Architecture GOAL-008)*
VWR-LAW-007: Выделение синхронизируется через SelectionManager. *(← §5)*
VWR-LAW-008: Viewer не изменяет данные без явного режима редактирования и подтверждения. *(← VWR-LAW-002)*
VWR-LAW-009: Все Viewer могут работать в режиме только чтения. *(← VWR-LAW-002)*
VWR-LAW-010: Любой Viewer расширяется через Plugin SDK; Core Viewer = Plugin Viewer по возможностям. *(← Plugin SDK §4.1 строка 2)*
VWR-LAW-011: Каждый Viewer заменяем. *(← UI/UX §11 Anti-Pattern избегания vendor lock на уровне UX)*
VWR-LAW-012: Каждый Viewer виртуализирован, когда данных больше viewport. *(← VWR-LAW-006)*
VWR-LAW-013: Каждый Viewer не зависит от формата файла — работает с `DataSlice`. *(← Operation Engine §8 Type System)*
VWR-LAW-014: Каждый Viewer использует GPU для рендеринга где применимо. *(← Architecture Assumption 3)*
VWR-LAW-015: Каждый Viewer наблюдаем: FPS, latency, memory. *(← CORE-LAW-007)*
VWR-LAW-016: Каждый Viewer поддерживает accessibility. *(← Product Bible NFR-009, UI/UX §22)*
VWR-LAW-017: Большие файлы никогда не требуют полной загрузки в память. *(← Core Engine §11.2)*
VWR-LAW-018: Латентность рендеринга предсказуема; никаких "внезапных" фризов. *(← Architecture GOAL-001)*
VWR-LAW-019: Всё состояние Viewer сериализуемо. *(← Architecture §20 Workspace State)*
VWR-LAW-020: Viewer API обратно совместим в рамках мажорной версии. *(← Vision Law 18)*
VWR-LAW-021: Сбои рендеринга никогда не крашат приложение. *(← CORE-LAW-017, PLG-LAW-018 по аналогии)*
VWR-LAW-022: Multiple Viewers всегда имеют консистентный источник истины (один `Arc<DataSlice>`). *(← VWR-LAW-001)*
VWR-LAW-023: Рендеринг отменяем. *(← Architecture §27 Cancellation)*
VWR-LAW-024: Аннотации хранятся отдельно от данных. *(← Product Bible Glossary Annotation)*
VWR-LAW-025: Каждый Viewer имеет документированные performance characteristics. *(← Vision Law 15)*
VWR-LAW-026: Viewer не блокирует UI-поток. *(← Architecture GOAL-001, Constraint-017)*
VWR-LAW-027: Поиск в данных асинхронный. *(← UI/UX §13)*
VWR-LAW-028: Viewer не знает о других Viewer; синхронизация — только через SelectionManager. *(← PRINCIPLE-001 Separation of Concerns)*
VWR-LAW-029: Каждый Viewer может быть использован как компонент внутри Workflow (просмотр intermediate results). *(← UI/UX §10 Breakpoints)*
VWR-LAW-030: Все Viewer проходят Golden Image Tests. *(← Operation Engine §17 Golden Test по аналогии)*
VWR-LAW-031: Цвета в Viewer используют Design System токены. *(← DS-LAW-020)*
VWR-LAW-032: Шрифты в Viewer: моноширинные для данных, пропорциональные для UI. *(← Design System §5.5)*
VWR-LAW-033: Зум работает одинаково во всех Viewer. *(← UI/UX PRINCIPLE-008 Consistency)*
VWR-LAW-034: Контекстное меню консистентно между Viewer. *(← Design System §9.6)*
VWR-LAW-035: Drag & Drop данных между Viewer работает через `DataSlice` reference. *(← VWR-LAW-001)*
VWR-LAW-036: Viewer может экспортировать видимую область как изображение/текст. *(← Product Bible FR-007 по аналогии)*
VWR-LAW-037: Viewer может быть закреплён (pinned). *(← UI/UX §9 Window Management)*
VWR-LAW-038: Каждый Viewer поддерживает тёмную и светлую темы. *(← Design System §12)*
VWR-LAW-039: Viewer может отображать прогресс загрузки данных. *(← UI/UX §25 Loading UX)*
VWR-LAW-040: Viewer не делает предположений о размере данных — от 0 байт до 1TB. *(← OP-LAW-027)*
VWR-LAW-041: Все viewer-специфичные горячие клавиши конфигурируемы. *(← UI/UX §19)*
VWR-LAW-042: Viewer может быть открыт в отдельном окне (detached mode). *(← Architecture §11 Multiple Windows)*
VWR-LAW-043: Разделение экрана: два Viewer рядом с одним набором данных. *(← UI/UX §9 Split View)*
VWR-LAW-044: Diff Viewer показывает различия между двумя `DataSlice` с попиксельной точностью. *(← Product Bible FR-018)*
VWR-LAW-045: Каждый Viewer имеет документированный API для AI-анализа. *(← AI System §5.1 Context Sources)*

---

## 3. Viewer Architecture

### 3.1 High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│ UI Layer                                                      │
│ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌─────────────┐        │
│ │Hex Viewer│ │TextViewer│ │Struct.View│ │Packet Viewer│        │
│ └────┬─────┘ └────┬─────┘ └────┬─────┘ └──────┬──────┘        │
│      │            │            │              │               │
│      └────────────┼────────────┼──────────────┘               │
│                    │            │                              │
│           ┌────────┴────────────┴───────┐                      │
│           │       Viewer Manager          │                     │
│           │ (Registry, Lifecycle,         │                     │
│           │  Sync, Selection)             │                     │
│           └────────┬──────────────┬───────┘                    │
│                    │              │                            │
│           ┌────────┴──────┐ ┌─────┴────────┐                   │
│           │  Rendering     │ │  Selection    │                   │
│           │  Engine        │ │  Manager      │                   │
│           └────────┬──────┘ └──────────────┘                   │
│                    │                                            │
│           ┌────────┴──────┐                                    │
│           │  GPU Layer     │                                    │
│           │  (WebGPU/GL)   │                                    │
│           └───────────────┘                                    │
└─────────────────────────────────────────────────────────────┘
                     │
                     │ Arc<DataSlice> (read-only)
                     ▼
            ┌──────────────────┐
            │   Core Engine     │
            │   (Data Owner)    │
            └──────────────────┘
```

### 3.2 Viewer Contract

```rust
trait Viewer: Send + Sync {
    fn id(&self) -> ViewerId;
    fn metadata(&self) -> ViewerMetadata;
    fn supported_types(&self) -> Vec<DataType>;

    /// Установить данные для отображения — единственный способ Viewer "получить" данные.
    fn set_data(&mut self, data: Arc<DataSlice>) -> Result<(), ViewerError>;
    fn data(&self) -> Option<&Arc<DataSlice>>;

    fn render(&mut self, viewport: &Viewport, ctx: &RenderContext) -> Result<RenderResult, ViewerError>;
    fn handle_input(&mut self, event: &InputEvent, ctx: &InputContext) -> Result<InputResult, ViewerError>;

    fn get_selection(&self) -> Option<Selection>;
    fn set_selection(&mut self, selection: &Selection) -> Result<(), ViewerError>;
    fn get_cursor(&self) -> Option<CursorPosition>;
    fn set_cursor(&mut self, cursor: &CursorPosition) -> Result<(), ViewerError>;

    fn save_state(&self) -> ViewerState;
    fn restore_state(&mut self, state: &ViewerState) -> Result<(), ViewerError>;

    fn dispose(&mut self);

    // ПРИМЕЧАНИЕ: trait Viewer намеренно не содержит ни одного метода записи в DataSlice
    // (Architecture §15, VWR-INVARIANT-014) — это структурная, а не документальная гарантия.
}

struct ViewerMetadata {
    name: String,
    description: String,
    version: Version,
    icon: IconId,
    category: ViewerCategory,
    recommended_max_size: Option<usize>, // обязательное поле — Anti-Pattern #47
}
```

### 3.3 Viewer Manager

```rust
trait ViewerManager: Send + Sync {
    fn register_viewer_type(&mut self, factory: Box<dyn ViewerFactory>); // конфликт ID отклоняется, VWR-INVARIANT-041
    fn create_viewer(&self, viewer_type: &ViewerTypeId, data: Arc<DataSlice>) -> Result<ViewerHandle, ViewerError>;
    fn close_viewer(&self, handle: &ViewerHandle) -> Result<(), ViewerError>;
    fn active_viewers(&self) -> Vec<ViewerHandle>;
    fn find_viewer_for_type(&self, data_type: &DataType) -> Option<ViewerTypeId>;
    fn create_default_viewer(&self, data: Arc<DataSlice>) -> Result<ViewerHandle, ViewerError>;
}
```

---

## 4. Rendering Engine

### 4.1 Rendering Pipeline

```
Data Reference (Arc<DataSlice>)
    ↓
[1] Determine Visible Range (viewport + scroll position)
    ↓
[2] Request Tiles for visible range (приоритет видимой области — VWR-INVARIANT-018)
    ↓
[3] GPU Renders tiles asynchronously
    ↓
[4] Compose tiles into final frame
    ↓
[5] Apply Overlays (selection, annotations, cursor)
    ↓
[6] Present to screen (vsync)
```

### 4.2 Tile System

```rust
struct TileSystem {
    tile_size: Size, // default: 256x256
    tile_cache: LruCache<TileId, GpuTexture>,
    pending_tiles: VecDeque<TileId>,
    priority: TilePriority,
}

struct TileId { x: u32, y: u32, zoom_level: f32 }
```

### 4.3 Virtual Rendering

```rust
trait VirtualRenderer: Viewer {
    fn total_items(&self) -> u64;
    fn item_height(&self) -> f32;
    fn render_item(&self, index: u64, buffer: &mut RenderBuffer, ctx: &RenderContext);
    fn visible_range(&self, viewport: &Viewport) -> Range<u64>;
}
```

### 4.4 Performance Budget

| Operation | Budget | Notes |
|---|---|---|
| Render frame (total) | 16.6ms | Для 60 FPS |
| GPU draw calls | < 100 per frame | Батчинг |
| Tile render | < 2ms per tile | Асинхронно |
| Scrolling (virtual) | < 8ms | Остальное — на GPU |
| Zoom animation | < 16.6ms per frame | Smooth |
| Data reference update | < 1ms | Только смена указателя |
| Selection sync | < 1ms | Событие |

---

## 5. Synchronization System

### 5.1 Selection Manager

```rust
trait SelectionManager: Send + Sync {
    fn register_source(&self, viewer_id: &ViewerId);
    fn publish_selection(&self, source: &ViewerId, selection: &Selection); // асинхронно, VWR-INVARIANT-021
    fn subscribe(&self, viewer_id: &ViewerId) -> Box<dyn Stream<Item = SelectionEvent>>;
    fn current_selection(&self) -> Option<Selection>;
}

struct Selection {
    kind: SelectionKind,
    byte_range: Option<Range<u64>>, // канонические координаты — VWR-INVARIANT-023
    line_range: Option<Range<u64>>,
    node_paths: Option<Vec<String>>,
    time_range: Option<Range<Timestamp>>,
    source: ViewerId,
    timestamp: Timestamp,
}

enum SelectionKind { Bytes, Lines, Nodes, Time, Pixels, Custom(String) }
```

### 5.2 Sync Types

| Sync Type | Description | Example |
|---|---|---|
| Selection Sync | Выделение в одном Viewer → подсветка во всех | Hex selection → Text highlight |
| Scroll Sync | Скролл в одном Viewer → скролл в других (opt-in, VWR-INVARIANT-034) | Два Hex Viewer рядом |
| Cursor Sync | Курсор в одном → курсор в других | Hex address → Text line |
| Zoom Sync | Zoom in/out синхронизируется | Image + Hex |
| Annotation Sync | Аннотация видна во всех Viewer | Комментарий к байту |

---

## 6. Viewer Catalog

### 6.1 Core Viewers (Built-in — ровно 6, согласовано с Product Bible §7 и Architecture §15)

| # | Viewer | Data Types | Key Features |
|---|---|---|---|
| 1 | Hex Viewer | Binary | Адресная колонка, hex, ASCII, grammar-based coloring, entropy colors (Design System §13.2) |
| 2 | Text Viewer | Text, Code | Виртуализированные строки, syntax highlight, word wrap, encoding |
| 3 | Structured Data Viewer | JSON, XML, YAML | Виртуализированное дерево, collapse/expand, поиск по ключам — единый Viewer, многоформатный (не три отдельных регистрации, §6.4) |
| 4 | Image Viewer | PNG, JPEG, GIF, WebP, BMP | GPU-текстура, zoom/pan, EXIF, pixel inspection |
| 5 | Binary Diff Viewer | Binary + Binary | Попарное сравнение, подсветка различий, навигация |
| 6 | Network/Packet Viewer | PCAP, Network | Иерархия протоколов, поля, фильтрация |

### 6.2 Plugin Viewers (Examples)

| Viewer | Data Types | Notes |
|---|---|---|
| CSV/Table Viewer | CSV/TSV, Tabular | Виртуализированная таблица, сортировка, фильтрация |
| Entropy Histogram Viewer | Binary | Агрегатная гистограмма поверх файла (дополняет, не дублирует построчную окраску Hex Viewer) |
| Structure/Kaitai Viewer | Binary + Kaitai Struct | Пользовательские бинарные грамматики поверх структурного наложения Hex Viewer |
| Memory Dump Viewer | Memory Dump | Адресное пространство, регионы, strings |
| Tree Viewer (generic) | Hierarchical | Обобщённая версия для форматов вне JSON/XML/YAML |
| Timeline Viewer | Timestamped Events | Хронологическая шкала |
| 3D Model Viewer | STL, OBJ | — |
| Audio Spectrogram Viewer | WAV, MP3 | — |
| PDF Viewer | PDF | Встроенный рендерер |
| Markdown Viewer | Markdown | Рендеринг в HTML |
| SQLite Viewer | SQLite DB | Таблицы БД |
| Certificate Viewer | X.509 | Сетевой запрос проверки отзыва — через Capability-гейт, VWR-INVARIANT-044 |
| Regex Explainer | Regex | Визуализация паттерна |
| Network Graph Viewer | Graph data | Граф связей |

### 6.3 Disassembly Viewer — явно НЕ Core (согласование с Product Bible §3)

Дизассемблированный листинг исполняемых файлов (PE/ELF/Mach-O) отсутствует в каталоге Core Viewers. Product Bible §3 "DataForge IS NOT" прямо перечисляет "инструмент полного реверс-инжиниринга бинарников уровня дизассемблера или декомпилятора" как Non-Goal. Полноценный Disassembly Viewer реализуется исключительно как **Plugin Viewer**, типично оборачивающий External Tool (`com.capstone.library`/`com.unicorn.library`, уже перечисленные как reference-инструменты `09_EXTERNAL_TOOLS.md` §4.2) — DataForge предоставляет платформу для такого Viewer, не встраивает его как обязательную часть Core (VWR-INVARIANT-026).

### 6.4 Согласование состава каталога

Задание перечисляло 16 "Core" Viewer. Шесть, указанных в §6.1, соответствуют исчерпывающему списку `01_PRODUCT_BIBLE.md` §7 Feature Catalog и `02_ARCHITECTURE.md` §15 (Hex, Text, Structured, Image, Network, Binary Diff) — превышение этого числа противоречило бы Product Bible INVARIANT-003 ("Core остаётся минимальным — только то, что необходимо для JTBD уровня MVP"). Остальные десять из исходного списка (JSON/XML/YAML разделены как отдельные Viewer, CSV, Entropy, Structure/Kaitai, Disassembly, Memory Dump, Table, Tree, Timeline) перенесены в §6.2 как Plugin Viewers — функционально доступны, но не часть обязательного минимума Core, и не создают конкурирующего реестра (переиспользуют тот же `Viewer` контракт, VWR-LAW-010).

---

## 7. Editing Model

### 7.1 Read-Only vs Editable

```rust
enum ViewerMode {
    ReadOnly,
    Editable,
    Preview, // diff preview
}
```

### 7.2 Editing Contract (согласовано с Architecture §15 — см. §1)

```rust
trait EditableViewer: Viewer {
    fn set_editable(&mut self, editable: bool) -> Result<(), ViewerError>;

    /// Формирует Command (например, "Patch Bytes", UI/UX §11.1) и отправляет её через
    /// Core Command Bus. НЕ мутирует DataSlice напрямую — такого пути не существует.
    /// Возвращает идентификатор отправленной Command, не результат мутации.
    fn propose_edit(&mut self, edit: &Edit) -> Result<CommandId, ViewerError>;

    /// Есть ли несохранённые изменения? Вычисляется сравнением текущего Arc<DataSlice>
    /// с последним зафиксированным Snapshot Core Engine — не отдельный флаг Viewer
    /// (VWR-INVARIANT-016).
    fn is_dirty(&self) -> bool;

    /// Зафиксировать текущее состояние как Snapshot (через Core Command System).
    fn save(&mut self) -> Result<(), ViewerError>;

    // Undo/Redo НЕ являются методами EditableViewer: Undo/Redo существуют единственно
    // на уровне глобального Command Bus (Core Engine §7.3) — Ctrl+Z работает одинаково
    // независимо от того, какая панель в фокусе (UI/UX PRINCIPLE-007 Predictability).
    // Второй, Viewer-локальный стек Undo нарушил бы Vision Law 17 (One source of truth).
}

struct Edit {
    kind: EditKind,
    range: Range<u64>,
    new_data: Vec<u8>,
    old_data: Option<Vec<u8>>, // предоставляется Command Bus для построения обратной Command
}
```

---

## 8. Performance Model

### 8.1 Memory Model

```
[Core: DataSlice (Arc)]
    ↓ (zero-copy reference)
[Viewer 1: Hex] ──shared ref── [Viewer 2: Text] ──shared ref── [Viewer 3: Entropy]
    |                                |                                |
[GPU Tiles]                    [GPU Tiles]                    [GPU Texture]
```

Данные — 1 копия в Core. Viewer имеют `Arc`. Тайлы — GPU-кэш, LRU, ограниченный размер. UI-элементы — виртуализированы, только видимые.

### 8.2 Large File Handling

| File Size | Strategy |
|---|---|
| < 1 MB | Загрузить полностью |
| 1 MB – 100 MB | Memory-map, виртуализация |
| 100 MB – 1 GB | Memory-map + tile streaming |
| > 1 GB | Memory-map + lazy tile rendering + progress indicator |

---

## 9. Viewer SDK

### 9.1 Minimal Viewer Plugin

```rust
use dataforge_viewer_sdk::prelude::*;

#[derive(ViewerPlugin)]
#[viewer(id = "com.example.hex-viewer", name = "Custom Hex Viewer", version = "1.0.0", supported_types = ["Binary"])]
struct MyHexViewer {
    data: Option<Arc<DataSlice>>,
    state: ViewerState,
}

impl Viewer for MyHexViewer {
    fn set_data(&mut self, data: Arc<DataSlice>) -> Result<(), ViewerError> {
        self.data = Some(data);
        Ok(())
    }

    fn render(&mut self, viewport: &Viewport, ctx: &RenderContext) -> Result<RenderResult, ViewerError> {
        // GPU-ускоренный рендеринг — только через RenderContext, не внутренние поля TileSystem
        Ok(RenderResult::default())
    }

    // ... остальные методы Viewer
}
```

---

## 10. Accessibility

Screen Reader: все данные доступны как текст (бинарные — hex-представление). Keyboard Navigation: полная навигация без мыши. High Contrast: поддержка HC-тем, информация не только цветом. Zoom: текст масштабируется до 200% без обрезания. Reduced Motion: без анимаций скролла при `prefers-reduced-motion`. Focus Indicator: всегда видно, какой элемент в фокусе.

---

## 11. Viewer Invariants

VWR-INVARIANT-001: Viewer никогда не владеет данными — только `Arc<DataSlice>`. *Rationale: VWR-LAW-001.*
VWR-INVARIANT-002: Один `DataSlice` может отображаться N Viewer одновременно. *Rationale: VWR-LAW-003.*
VWR-INVARIANT-003: Все Viewer реализуют `trait Viewer`. *Rationale: VWR-LAW-004.*
VWR-INVARIANT-004: Любой Viewer может быть выгружен без нарушения Core. *Rationale: VWR-LAW-005.*
VWR-INVARIANT-005: Все Viewer поддерживают виртуализацию, если данных больше viewport. *Rationale: VWR-LAW-006.*
VWR-INVARIANT-006: Выделение синхронизируется через SelectionManager. *Rationale: VWR-LAW-007.*
VWR-INVARIANT-007: Viewer не изменяет данные без Editable mode. *Rationale: VWR-LAW-008.*
VWR-INVARIANT-008: Все Viewer работают в ReadOnly режиме. *Rationale: VWR-LAW-009.*
VWR-INVARIANT-009: Любой Viewer создаётся через SDK. *Rationale: VWR-LAW-010.*
VWR-INVARIANT-010: Рендеринг не блокирует UI-поток. *Rationale: VWR-LAW-026.*
VWR-INVARIANT-011: Сбой рендеринга изолирован. *Rationale: VWR-LAW-021.*
VWR-INVARIANT-012: Данные не копируются при передаче между Viewer. *Rationale: VWR-LAW-003.*
VWR-INVARIANT-013: Все состояния Viewer сериализуемы и восстанавливаемы. *Rationale: VWR-LAW-019.*
VWR-INVARIANT-014: Ни один метод `Viewer` не предоставляет прямой записи в `DataSlice`. *Rationale: Architecture §15, единственный путь — Command.*
VWR-INVARIANT-015: `undo()`/`redo()` не существуют как методы `EditableViewer` — только глобальный Command Bus. *Rationale: Vision Law 17.*
VWR-INVARIANT-016: `is_dirty()` вычисляется сравнением с последним Snapshot, не хранится отдельным флагом. *Rationale: §7.2.*
VWR-INVARIANT-017: Тайл инвалидируется при получении нового `Arc<DataSlice>`. *Rationale: устаревшее изображение не выдаётся как актуальное.*
VWR-INVARIANT-018: Приоритет рендеринга — видимая область раньше невидимой. *Rationale: §4.1.*
VWR-INVARIANT-019: Отменённый рендеринг тайла не тратит GPU-время сверх начатого кадра. *Rationale: VWR-LAW-023.*
VWR-INVARIANT-020: Ни один Viewer не хранит копию данных другого Viewer того же `Arc`. *Rationale: VWR-LAW-003.*
VWR-INVARIANT-021: `publish_selection` не блокирует поток-источник. *Rationale: §5.1.*
VWR-INVARIANT-022: Viewer, не подписанный на `SelectionKind`, тихо игнорирует его, не падает. *Rationale: изоляция Viewer друг от друга.*
VWR-INVARIANT-023: Координаты Annotation — байтовый диапазон Data Slice, не пиксели конкретного Viewer. *Rationale: корректность при смене представления.*
VWR-INVARIANT-024: Annotation — отдельная сущность Project System, не встроена в версию Data Slice. *Rationale: VWR-LAW-024.*
VWR-INVARIANT-025: Восстановление `ViewerState` на другой версии данных помечается как приблизительное. *Rationale: честность к пользователю.*
VWR-INVARIANT-026: Ни один Core Viewer не реализует функциональность, запрещённую Product Bible Non-Goals. *Rationale: §6.3.*
VWR-INVARIANT-027: GPU-текстура освобождается при `dispose()`. *Rationale: предотвращение утечки видеопамяти.*
VWR-INVARIANT-028: Ни один рендер-вызов не выполняется на UI Thread дольше 16.6ms. *Rationale: Architecture GOAL-001.*
VWR-INVARIANT-029: Поиск в данных Viewer использует тот же индекс/API, что Global Search. *Rationale: UI/UX §13.1, не дублирующая инфраструктура.*
VWR-INVARIANT-030: Viewer на Breakpoint Workflow работает строго ReadOnly. *Rationale: Workflow Engine WF-LAW-020.*
VWR-INVARIANT-031: Golden Image Test сравнивается с фиксированным эталоном при идентичных входных условиях. *Rationale: VWR-LAW-030.*
VWR-INVARIANT-032: Цветовые токены Viewer — исключительно ссылки на Design Token. *Rationale: DS-LAW-020.*
VWR-INVARIANT-033: Detached Viewer — та же Renderer Process семантика, что Multiple Windows. *Rationale: Architecture §11.*
VWR-INVARIANT-034: Split View синхронизирует Scroll только если явно включено. *Rationale: §5.2.*
VWR-INVARIANT-035: Export видимой области не включает данные за пределами Viewport без явного действия. *Rationale: VWR-LAW-036.*
VWR-INVARIANT-036: Pinned Viewer игнорирует смену активного выделения. *Rationale: VWR-LAW-037.*
VWR-INVARIANT-037: Индикатор прогресса потоковой загрузки отражает фактическую долю. *Rationale: честность, Architecture §23.*
VWR-INVARIANT-038: Viewer Plugin не обращается к внутренней структуре `TileSystem`/`RenderingEngine`. *Rationale: CORE-LAW-021 по аналогии.*
VWR-INVARIANT-039: Diff Viewer не изменяет ни один из сравниваемых `DataSlice`. *Rationale: Vision Law 1.*
VWR-INVARIANT-040: AI-контекст от Viewer ограничен фактическим выделением/viewport. *Rationale: AI System AI-LAW-008.*
VWR-INVARIANT-041: Каждый `ViewerTypeId` уникален; конфликт при регистрации отклоняется. *Rationale: Operation Engine OP-INVARIANT-012 по аналогии.*
VWR-INVARIANT-042: Смена активного Viewer не теряет выделение при совместимом `SelectionKind`. *Rationale: VWR-LAW-011.*
VWR-INVARIANT-043: CPU-fallback рендеринг покрыт тем же Golden Image Test, что GPU-путь. *Rationale: предсказуемость на разных машинах.*
VWR-INVARIANT-044: Ни один Viewer не отправляет данные в сеть без Capability-гейта. *Rationale: Plugin SDK §6.1.*
VWR-INVARIANT-045: Frame Budget — эвристика приоритизации, не гарантия; превышение логируется, не паникует. *Rationale: CORE-LAW-017 по аналогии.*

---

## 12. Anti-Patterns

1. **Полная загрузка файла в память для рендеринга** — OOM на больших файлах. Правильно: memory-map + virtual rendering.
2. **Блокировка UI во время рендеринга** — замораживает приложение. Правильно: async + GPU offload.
3. **Viewer владеет данными** — нельзя синхронизировать. Правильно: `Arc<DataSlice>`.
4. **Скрытое состояние Viewer** — невосстановимость. Правильно: сериализуемое состояние.
5. **Формато-специфичная логика в Core** — не расширяемо. Правильно: Viewer Plugin.
6. **Несинхронизированные Viewer** — расхождение данных. Правильно: SelectionManager.
7. **Блокирующие GPU-вызовы** — фризы UI. Правильно: async GPU.
8. **Избыточное копирование памяти** — низкая производительность. Правильно: zero-copy references.
9. **Глобальное состояние Viewer** — гонки состояний. Правильно: изолированное состояние.
10. **Хардкоженные лейауты** — не адаптивно. Правильно: Layout Manager.
11. **Невиртуализированные списки** — OOM на больших данных. Правильно: virtual scrolling.
12. **Неявные сайд-эффекты рендеринга** — непредсказуемость. Правильно: чистый рендеринг.
13. **Доступ плагинов к внутреннему рендереру** — security breach. Правильно: Viewer SDK contract.
14. **Тихое падение рендеринга** — потеря данных на экране. Правильно: error state + retry.
15. **Рендеринг без возможности отмены** — трата ресурсов. Правильно: CancellationToken.
16. **Прямая запись в `DataSlice` из `EditableViewer`** — обходит Command Bus. Правильно: `propose_edit` формирует Command.
17. **Локальный Undo/Redo стек внутри Viewer** — дублирование источника истины. Правильно: только Core Command Bus.
18. **Кэш тайла, не инвалидируемый при новой версии данных** — устаревшее изображение как актуальное. Правильно: инвалидация при смене `Arc`.
19. **Рендеринг невидимых тайлов раньше видимых** — трата GPU-времени, когда пользователь ждёт. Правильно: приоритет видимой области.
20. **Хранение полной копии данных внутри Viewer "для скорости"** — нарушает Zero-Copy. Правильно: только `Arc<DataSlice>`.
21. **Блокирующая публикация выделения** — источник подвисает в ожидании подписчиков. Правильно: асинхронная доставка.
22. **Падение Viewer при неизвестном `SelectionKind`** — нестабильность. Правильно: тихое игнорирование.
23. **Annotation в пиксельных координатах** — рассинхронизация при смене масштаба. Правильно: координаты в терминах Data Slice.
24. **Annotation, встроенная в версию Data Slice** — теряет смысл при новой версии. Правильно: отдельная сущность, привязанная к диапазону.
25. **Восстановление состояния на другой версии данных без индикации** — ложная точность. Правильно: явная пометка приблизительности.
26. **Полноценный дизассемблер как Core Viewer** — нарушает Product Bible Non-Goal. Правильно: Plugin Viewer, опционально через External Tool.
27. **GPU-текстура, не освобождаемая при закрытии** — утечка видеопамяти. Правильно: освобождение в `dispose()`.
28. **Тяжёлые вычисления на UI Thread "в этот раз"** — создаёт прецедент нарушения бюджета. Правильно: всегда Worker/GPU.
29. **Отдельный поисковый индекс Viewer, дублирующий Global Search** — расхождение результатов. Правильно: единый API поиска.
30. **Редактирование промежуточных данных Node на Breakpoint** — нарушает воспроизводимость. Правильно: строго ReadOnly.
31. **Golden Image Test без порога допустимого различия рендеринга шрифтов между ОС** — ложные срабатывания CI. Правильно: перцептивное сравнение с задокументированным порогом.
32. **Хардкоженный hex-цвет вместо Design Token** — ломается при смене темы. Правильно: только токены.
33. **Detached Viewer как отдельный неучтённый процесс** — обходит модель Multiple Windows. Правильно: та же Renderer Process семантика.
34. **Принудительная синхронизация Scroll без возможности отключить** — неожиданное поведение. Правильно: Scroll Sync — опция.
35. **Export, тихо захватывающий данные за пределами Viewport** — превышение ожиданий пользователя. Правильно: экспорт ограничен Viewport по умолчанию.
36. **Pinned Viewer, переключающийся на новые данные** — нарушает цель закрепления. Правильно: игнорирует смену активного выделения.
37. **Искусственно сглаженный индикатор прогресса** — вводит в заблуждение о скорости. Правильно: отражает фактическую долю.
38. **Viewer Plugin, обращающийся к внутренним полям TileSystem напрямую** — ломается при рефакторинге. Правильно: только публичный API.
39. **Diff Viewer, изменяющий один из входов** — нарушает Vision Law 1. Правильно: результат — отдельная структура.
40. **AI-контекст, включающий весь файл вместо выделенного** — избыточная передача, нарушает AI-LAW-008. Правильно: контекст ограничен выделением/viewport.
41. **Тихая перезапись `ViewerTypeId` при конфликте регистрации** — непредсказуемость. Правильно: конфликт явно отклоняется.
42. **Потеря выделения при смене Viewer для типа данных** — сброс контекста работы. Правильно: сохранение при совместимом `SelectionKind`.
43. **Существенное расхождение CPU-fallback и GPU визуального результата** — непредсказуемость между машинами. Правильно: оба пути покрыты Golden Image Test.
44. **Сетевой запрос Viewer без Capability-гейта** — обход модели безопасности. Правильно: тот же каталог, что любой Plugin.
45. **Паника Viewer при превышении Frame Budget на исключительном кадре** — нестабильность. Правильно: логирование, не паника.
46. **Смешение Core и Plugin Viewer без визуального различия происхождения** — непонятен уровень доверия. Правильно: визуальная маркировка Trust Level.
47. **Viewer без декларированного `recommended_max_size`** — пользователь открывает неподходящий файл без предупреждения. Правильно: обязательные метаданные.
48. **Разная реализация Zoom в разных Core Viewer** — нарушает консистентность. Правильно: единый переиспользуемый Zoom-контроллер.
49. **Собственный, не переиспользуемый компонент контекстного меню** — расхождение с Design System. Правильно: тот же компонент Context Menu.
50. **Viewer SDK без Mock/headless окружения для рендеринга** — тесты плагина невозможны без реального GPU в CI. Правильно: программный рендер-бэкенд для тестирования.

---

## 13. Future Evolution

### 13.1 Planned Extensions
3D Viewer (3D-модели, воксельные данные); VR Viewer; AR Viewer; Remote Rendering (рендеринг на сервере — потребует пересмотра Product Bible §14 Out of Scope Remote Execution); Collaborative Viewing (Reserved, согласовано с Workflow Engine §16 Collaboration Readiness — не активировано); Massive Dataset оптимизация; Quantum Data Visualization готовность.

### 13.2 Backward Compatibility
Viewer API v1 поддерживается всеми Engine v1.x. Плагин Viewer для SDK 1.0 работает на Engine 1.x.

---

# DIAGRAMS INDEX — дополнительные диаграммы

### Rendering Pipeline

```mermaid
flowchart LR
    A[Arc DataSlice] --> B[Determine Visible Range]
    B --> C[Request Tiles]
    C --> D[GPU renders tiles async]
    D --> E[Compose frame]
    E --> F[Apply Overlays: selection/annotation/cursor]
    F --> G[Present - vsync]
```

### Selection Synchronization Flow

```mermaid
sequenceDiagram
    participant HV as Hex Viewer
    participant SM as SelectionManager
    participant TV as Text Viewer
    participant EV as Entropy Viewer

    HV->>SM: publish_selection(byte_range)
    SM-->>TV: SelectionEvent (async)
    SM-->>EV: SelectionEvent (async)
    TV->>TV: set_selection - подсветка соответствующих строк
    EV->>EV: set_selection - игнорирует, если SelectionKind не поддерживается (VWR-INVARIANT-022)
```

### Viewer Lifecycle State Machine

```mermaid
stateDiagram-v2
    [*] --> Created: create_viewer(type, data)
    Created --> DataBound: set_data(Arc DataSlice)
    DataBound --> Rendering: render() вызывается каждый кадр
    Rendering --> Rendering: viewport/selection изменились
    Rendering --> Editable: set_editable(true), явное действие пользователя
    Editable --> Rendering: set_editable(false)
    Rendering --> Suspended: Viewer не виден (свёрнутая вкладка)
    Suspended --> Rendering: снова виден
    Rendering --> Disposed: close_viewer / dispose()
    Editable --> Disposed
    Disposed --> [*]
```

### Tile Rendering Sequence

```mermaid
sequenceDiagram
    participant VM as Viewer Manager
    participant RE as Rendering Engine
    participant TS as Tile System
    participant GPU as GPU Layer

    VM->>RE: render(viewport, ctx)
    RE->>TS: определить видимые Tile ID
    TS->>TS: проверить LRU cache
    alt Tile в кэше и валиден
        TS-->>RE: GpuTexture из кэша
    else Tile отсутствует или инвалидирован
        TS->>GPU: запланировать рендер тайла (приоритет: видимые первыми)
        GPU-->>TS: GpuTexture готова (< 2ms)
        TS->>TS: сохранить в LRU cache
        TS-->>RE: GpuTexture
    end
    RE->>RE: compose frame из тайлов + overlays
    RE-->>VM: RenderResult
```

---

# OUTPUT QUALITY GATES — Проверка

1. **Полнота законов:** 45 VWR-LAW сформулированы, трассированы к Architecture/Core Engine/Vision/Product Bible/UI-UX/Design System (раздел 2). ✅
2. **Полнота инвариантов:** 45 VWR-INVARIANT сформулированы (раздел 11). ✅
3. **Полнота антипаттернов:** 50 Anti-Patterns сформулированы (раздел 12). ✅
4. **Полнота Viewer Contract:** `trait Viewer`, `ViewerManager`, `SelectionManager` определены без методов прямой записи в данные (раздел 3). ✅
5. **Полнота Rendering Engine:** Tile system, virtual rendering, GPU pipeline, Performance Budget определены (раздел 4). ✅
6. **Полнота Viewer Catalog:** 6 Core Viewer (согласовано с Product Bible/Architecture) + 14 Plugin Viewer, включая явное обоснование исключения Disassembly Viewer из Core (раздел 6). ✅
7. **Трассируемость:** каждый VWR-LAW и ключевые инварианты ссылаются на ARCH-CONSTRAINT/CORE-LAW/UX-LAW/DS-LAW/Vision Law/Product Bible. ✅
8. **Непротиворечивость:** явное согласование Editing Model с Architecture §15 (Viewer не мутирует данные напрямую, единый Command Bus для Undo/Redo, раздел 7); Viewer Catalog сведён к установленным 6 Core Viewer с явным исключением функциональности, запрещённой Product Bible Non-Goals (раздел 6.3–6.4). ✅
9. **Реализуемость:** контракты `Viewer`, `ViewerManager`, `SelectionManager`, `EditableViewer`, `TileSystem` достаточны для реализации без дополнительных вопросов. ✅

Документ готов.
