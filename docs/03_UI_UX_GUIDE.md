# DataForge — UI/UX Guide

**Документ:** `docs/03_UI_UX_GUIDE.md`
**Статус:** Единственный авторитетный источник истины о внешнем виде и поведении интерфейса.
**Подчинение:** Полностью подчинён `docs/00_VISION.md`, `docs/01_PRODUCT_BIBLE.md`, `docs/02_ARCHITECTURE.md`. Не вводит ни одной функции без FR и ни одного взаимодействия без архитектурной возможности.
**Не описывает:** код, архитектуру, API.

---

## 0. UX Glossary

| Term | Definition | Example |
|---|---|---|
| Panel | Закрепляемая область интерфейса с определённой функцией | Inspector Panel, Bottom Panel |
| Flyout | Временная панель, появляющаяся по вызову и исчезающая после потери фокуса | Color Picker, шпаргалка Cheat Sheet |
| Dialog | Модальное окно, требующее действия перед возвратом к основному интерфейсу | Save Confirmation, Error Dialog |
| Sheet | Немодальная панель, выезжающая от края окна | Plugin Details, AI Panel в открепленном виде |
| Popover | Небольшое немодальное окно, привязанное к вызвавшему его элементу | подсказка формата Data Type у Port |
| Toolbar | Горизонтальная полоса часто используемых действий, зависящая от контекста | Toolbar Workflow Editor с кнопкой Run |
| Sidebar | Вертикальная панель навигации по Workspace/Project/Operations/Plugins | левая панель Workspace |
| Status Bar | Нижняя полоса состояния системы | индикатор Modified/Saved, позиция курсора |
| Command Palette | Универсальный инструмент поиска и выполнения команд | Ctrl+Shift+P |
| Breadcrumb | Хлебная крошка, показывающая путь текущего контекста | Project › Workflow › Sub-Workflow |
| Tab | Вкладка, переключающая содержимое области без потери состояния других вкладок | вкладки Workflow Editor и Hex Viewer в Main Area |
| Split View | Разделение Main Area на несколько одновременно видимых областей | Hex Viewer слева, Structured Viewer справа |
| Docking | Механизм закрепления Panel к краю окна | Inspector закреплён справа |
| Canvas | Бесконечная поверхность редактирования графа Workflow | холст Workflow Editor |
| Minimap | Уменьшенная обзорная проекция Canvas для навигации | правый нижний угол Workflow Editor |
| Viewport | Видимая в данный момент область Canvas или Viewer | текущая прокрутка Hex Viewer |
| Empty State | Состояние экрана при отсутствии данных для отображения | пустой Project без Workflow |
| Skeleton Screen | Заполнитель структуры экрана во время начальной загрузки | силуэты панелей при открытии Workspace |
| Toast / Notification | Временное всплывающее сообщение о произошедшем событии | "Plugin установлен" |
| Notification Center | Список всех уведомлений, накопленных за сессию | иконка колокольчика в Status Bar |
| Context Menu | Меню действий, вызываемое правым кликом в конкретном контексте | меню на Node в Canvas |
| Tooltip | Краткая подсказка, появляющаяся при наведении | подсказка горячей клавиши на кнопке Toolbar |
| Cheat Sheet | Встроенная шпаргалка по горячим клавишам | Ctrl+K Ctrl+S |
| Zen Mode | Режим минимального интерфейсного "хрома" для концентрации | скрыты все панели, кроме Canvas |
| Workspace Preset | Сохранённая раскладка панелей и окон | "Debugging Layout" |
| Drop Zone | Область, подсвечиваемая как валидная цель Drag & Drop | зона над Canvas при перетаскивании Operation |
| Lasso Selection | Выделение нескольких Node рамкой мыши | выделение группы Node на Canvas |
| Focus Ring | Визуальный индикатор элемента, находящегося в клавиатурном фокусе | рамка вокруг кнопки при Tab-навигации |
| High Contrast Theme | Тема с максимальным контрастом для слабовидящих пользователей | системная High Contrast Windows |
| Reduced Motion | Режим отключения неключевых анимаций | системная настройка prefers-reduced-motion |
| Inline Error | Ошибка, отображаемая рядом с конкретным элементом | несовместимый Port подсвечен красным |
| Banner Error | Ошибка, отображаемая в верхней части панели без блокировки остального интерфейса | "Плагин не отвечает" в верхней части Sidebar |

---

## 1. UX Philosophy

**Доверие.** Пользователь доверяет DataForge данные, с которыми часто связана его профессиональная репутация (Product Bible Persona: Digital Forensics Investigator, Security Researcher). Интерфейс обязан выглядеть и вести себя предсказуемо в каждой детали — непредсказуемость в мелочи подрывает доверие к системе в целом. Обоснование: Law 1 Data is immutable требует, чтобы пользователь видел эту неизменность, а не просто верил в неё на слово.

**Контроль.** Пользователь полностью контролирует данные и процесс работы; интерфейс не совершает ничего за спиной пользователя. Обоснование: Law 9 Zero hidden state и Law 12 (все изменения — явное действие).

**Скорость.** Профессионал думает быстрее интерфейса, если интерфейс медленный. DataForge не должен становиться узким местом мышления пользователя. Обоснование: GOAL-001 Architecture (16ms), Law 13 Performance is a feature.

**Прозрачность.** Пользователь всегда понимает, что произошло с данными, почему, и как это отменить. Обоснование: Law 10 Explainability over magic, RULE-002 Bible.

**Уважение.** Интерфейс уважает время, внимание и данные пользователя: без тёмных паттернов, без рекламы, без скрытых действий. Обоснование: Product Bible §16 Product Values.

**Глубина.** Интерфейс прост для новичка, но раскрывает неограниченную глубину для эксперта — Progressive Disclosure, не упрощение функциональности. Обоснование: Law 11 Context over complexity ("сложность не скрывается, а организуется").

---

## 2. UX Laws

UX-LAW-001: Пользователь всегда понимает, что происходит в системе в данный момент.
UX-LAW-002: Любое действие пользователя имеет визуальную обратную связь быстрее чем за 100ms.
UX-LAW-003: Состояние интерфейса воспроизводимо (deep-linkable) везде, где технически возможно — открытый Project, активный Viewer, выделение в Workflow Editor.
UX-LAW-004: Пользователь никогда не теряет данные. Если потеря возможна — система предотвращает её или предупреждает.
UX-LAW-005: Пользователь всегда может отменить последнее обратимое действие.
UX-LAW-006: Интерфейс не скрывает сложность, а организует её.
UX-LAW-007: Клавиатура — полноценный способ управления. Всё, что можно мышью, можно с клавиатуры.
UX-LAW-008: Никакая операция не блокирует интерфейс дольше 16ms; длительные операции показывают прогресс и допускают отмену.
UX-LAW-009: Исходные данные всегда доступны рядом с результатом преобразования.
UX-LAW-010: Раскладки и настройки интерфейса сохраняются и переносятся между сессиями.
UX-LAW-011: Каждая ошибка объясняет, что произошло, почему и что делать дальше.
UX-LAW-012: Никакое действие не происходит без явной команды пользователя или настроенной им автоматизации.
UX-LAW-013: Прогресс длительных операций видим и измерим.
UX-LAW-014: Контекст не теряется при навигации.
UX-LAW-015: Данные не изменяются молча. Любое изменение — результат явного действия, представленного как Command.
UX-LAW-016: Одинаковые элементы выглядят и ведут себя одинаково во всём приложении.
UX-LAW-017: Поиск доступен всегда и везде; Command Palette — главный инструмент навигации.
UX-LAW-018: Пользователь может настроить интерфейс под себя: раскладку, темы, шрифты, горячие клавиши.
UX-LAW-019: Интерфейс доступен для людей с ограниченными возможностями.
UX-LAW-020: Никакой информации не теряется при изменении размера окна или разрешения экрана в разумных пределах.
UX-LAW-021: AI-сгенерированный контент визуально отличим от контента, созданного пользователем или детерминированной Operation, в любой момент отображения.
UX-LAW-022: Каждый экран обязан иметь определённые Empty, Loading и Error состояния — отсутствие любого из трёх является дефектом дизайна.

**Требование:** все последующие секции выводятся из этих 22 законов; UX-решение, нарушающее любой закон, пересматривается, а не документируется как исключение.

---

## 3. UI Principles

**PRINCIPLE-001: Progressive Disclosure**
Statement: Показывается только то, что нужно сейчас; остальное — в один клик или хоткей.
Rationale: Реализует UX-LAW-006 и Глубину из §1 без перегрузки новичка.
Example: Hex Viewer по умолчанию не показывает энтропийную колонку — она включается через Inspector или Toolbar toggle.

**PRINCIPLE-002: Context First**
Statement: Панели и Toolbar меняются в зависимости от того, с чем работает пользователь.
Rationale: Соответствует Architecture §4 (UI Layer реагирует на состояние Application Layer через IPC-проекцию).
Example: Toolbar в Hex Viewer показывает "Patch Bytes", в Workflow Editor — "Run Workflow".

**PRINCIPLE-003: Keyboard First**
Statement: Каждая функция проектируется сначала для клавиатуры, затем для мыши.
Rationale: Прямая реализация UX-LAW-007 и Product Bible NFR-009.
Example: Добавление Node на Canvas доступно через Command Palette до появления drag-иконки в Operations Palette.

**PRINCIPLE-004: Minimal Clicks**
Statement: Частые действия — 0–1 клик; редкие — не более 2–3.
Rationale: Прямая реализация Скорости из §1.
Example: Run Workflow — одна кнопка Toolbar или один хоткей, без промежуточных диалогов.

**PRINCIPLE-005: Zero Hidden Information**
Statement: Вся информация о данных доступна; ничего не скрыто без возможности раскрыть.
Rationale: Реализует Law 9 Zero hidden state и RULE-002 Bible.
Example: Обрезанный в Viewer диапазон байт всегда сопровождается индикатором "показано N из M байт".

**PRINCIPLE-006: Information Density**
Statement: Профессиональный инструмент показывает много информации, но организованно.
Rationale: Персоны Reverse Engineer и Security Researcher (Product Bible §4) работают быстрее при высокой плотности данных на экране.
Example: Hex Viewer одновременно показывает адрес, hex, ASCII и структурное наложение без переключения режимов.

**PRINCIPLE-007: Predictability**
Statement: Одинаковые действия в одинаковом контексте дают одинаковый результат.
Rationale: Прямая реализация GOAL-005 Architecture (детерминизм) на уровне восприятия пользователя.
Example: Ctrl+Z всегда отменяет последнюю Command независимо от того, какая панель в фокусе.

**PRINCIPLE-008: Consistency**
Statement: Одинаковые элементы выглядят и ведут себя одинаково.
Rationale: Прямая реализация UX-LAW-016.
Example: Один и тот же компонент Dropdown используется в Settings, Inspector и Toolbar.

**PRINCIPLE-009: Forgiveness**
Statement: Любое обратимое действие можно отменить; деструктивные действия имеют дополнительное подтверждение.
Rationale: Прямая реализация UX-LAW-004/005 и RULE-001 Bible.
Example: Удаление Project требует подтверждения с явным перечислением последствий, удаление Node — нет (Undo достаточно).

**PRINCIPLE-010: Direct Manipulation**
Statement: Пользователь взаимодействует с данными напрямую, а не через абстрактные контролы.
Rationale: Реализация Law 10 Explainability over magic.
Example: Выделение диапазона байт мышью в Hex Viewer, а не ввод чисел offset в форму.

**PRINCIPLE-011: Immediate Feedback**
Statement: Каждое действие имеет немедленную обратную связь.
Rationale: Прямая реализация UX-LAW-002.
Example: При наведении на Port подсвечиваются все совместимые Port на Canvas.

**PRINCIPLE-012: Persistence**
Statement: Состояние интерфейса сохраняется между сессиями.
Rationale: Реализация FR-005 (восстановление Session) и UX-LAW-010.
Example: Открытые вкладки, ширина панелей и активный Workflow восстанавливаются при переоткрытии Workspace.

---

## 4. Information Architecture

Приложение имеет один постоянный экран верхнего уровня — **Workspace** — и набор модальных/немодальных экранов, вызываемых из него. Welcome Screen — единственный экран, существующий вне открытого Workspace.

```mermaid
graph TD
    Welcome[Welcome Screen] -->|открыть/создать Workspace| WS[Workspace]

    WS --> Sidebar
    WS --> MainArea[Main Area]
    WS --> Inspector
    WS --> BottomPanel[Bottom Panel]

    Sidebar -->|Explorer| ProjectTree[Project / Workspace Tree]
    Sidebar -->|Operations| OpsPalette[Operations Palette]
    Sidebar -->|Plugins| PluginsList[Plugins List]

    MainArea -->|открыть Workflow| WFE[Workflow Editor]
    MainArea -->|открыть Data Slice| Viewers[Hex / Text / Structured / Image / Diff / Network Viewer]

    WFE -->|Run| Execution[Execution Visualization]
    WFE -->|дважды клик Sub-Workflow Node| WFE

    BottomPanel --> Logs
    BottomPanel --> SearchResults[Search Results]
    BottomPanel --> Problems[Diagnostics / Problems]
    BottomPanel --> History
    BottomPanel --> AIPanel[AI Assistant]

    WS -->|Command Palette| Marketplace[Plugin Marketplace]
    Marketplace --> PluginDetails[Plugin Details]
    WS -->|Command Palette| AppSettings[Application Settings]
    WS -->|Sidebar / Command Palette| WSSettings[Workspace Settings]
    WS -->|Project context menu| ProjectProps[Project Properties]
    WS -->|Help menu| About

    Inspector -.контекст из.-> Viewers
    Inspector -.контекст из.-> WFE
```

**Иерархия панелей внутри Workspace:** Menu Bar → Toolbar → (Sidebar | Main Area | Inspector) → Bottom Panel → Status Bar (раздел 5). Main Area — единственная область, содержимое которой определяет, что показывает Inspector (Context First, PRINCIPLE-002).

**Контекстные переходы:** двойной клик на Sub-Workflow Node открывает вложенный Workflow в том же Tab с добавлением уровня в Breadcrumb (раздел 8); клик на Plugin в Marketplace открывает Plugin Details как Sheet, не заменяя Main Area.

---

## 5. Workspace Layout

### 5.1 Global Structure

```
+------------------------------------------------------------------+
| Menu Bar                                                          |
+------------------------------------------------------------------+
| Toolbar (Contextual)                                              |
+--------+-----------------------------+---------------------------+
| Sidebar| Main Area                   | Right Panel               |
|        | (Workflow Editor / Viewer)  | (Inspector)               |
|        |                             |                            |
|        |                             |                            |
+--------+-----------------------------+---------------------------+
| Bottom Panel (Tabs: Logs, Search, Problems, History, AI)          |
+------------------------------------------------------------------+
| Status Bar                                                        |
+------------------------------------------------------------------+
```

### 5.2 Menu Bar
Пункты: File, Edit, View, Workflow, Operations, Plugins, AI, Window, Help. Каждый пункт меню обязан иметь горячую клавишу, если она определена в разделе 19, и обязан быть доступен через Command Palette (UX-LAW-017) — Menu Bar и Command Palette используют один и тот же реестр команд, ссылающийся на Command Bus (Architecture §10).

### 5.3 Toolbar
Контекстно-зависим (PRINCIPLE-002); показывает основные действия текущего контекста (например, Run/Pause/Stop для Workflow Editor, Patch/Search для Hex Viewer). Кастомизируется пользователем (порядок, видимые кнопки) — настройка хранится в Settings System, Workspace scope (FR-027). Может быть скрыт целиком (Zen Mode, раздел 9).

### 5.4 Sidebar
Три вкладки: **Explorer** (дерево Workspace/Project, отражает Project System, FR-006), **Operations Palette** (каталог Operation, отражает Operations Library, FR-013/FR-014), **Plugins List** (установленные Plugin, отражает Plugin Engine, FR-021). Переключение вкладок — клик или хоткей (раздел 19). Sidebar можно скрыть (Ctrl+B), изменить ширину перетаскиванием границы, переместить на правую сторону через Workspace Preset (раздел 9).

### 5.5 Main Area
Основной режим — Workflow Editor (раздел 10) или Viewer (раздел 11). Поддерживает Split View (раздел 9) и Tab для переключения между одновременно открытыми Workflow и Viewer без потери состояния каждого (UX-LAW-014).

### 5.6 Right Panel (Inspector)
Свойства выделенного объекта — Node, Edge, Port, Data Slice, Plugin (раздел 12). Контекстно-зависимо: содержимое определяется текущим выделением в Main Area. Скрывается (раздел 19), ширина изменяется перетаскиванием.

### 5.7 Bottom Panel
Вкладки: Logs (Architecture §23), Search Results (раздел 13), Problems (Architecture §24 Diagnostics + Workflow валидация, Architecture §12), History (FR-003), AI Assistant (раздел 14). Высота изменяется, панель скрывается целиком (Ctrl+J).

### 5.8 Status Bar
Слева направо: индикатор состояния Execution (Idle/Running/Paused), индикатор Modified/Saved текущего Project (FR-008), размер текущего Data Slice, позиция курсора и offset (в Hex/Text Viewer), текущая Encoding, иконка Notification Center (раздел 16), быстрые действия (переключение темы, Zen Mode). Status Bar никогда не скрывается — обязательный минимум ситуационной осведомлённости (UX-LAW-001).

---

## 6. Command Palette

Вызов: `Ctrl+Shift+P` / `Cmd+Shift+P` — глобальная горячая клавиша, работает из любого контекста приложения (кроме модального Dialog, где фокус захвачен).

Command Palette ищет по единому индексу: все пункты Menu Bar, все зарегистрированные Operation (Operation Engine, FR-014), все установленные и доступные к установке Plugin, все Settings-ключи (FR-026/027), все открытые Project/Workflow/Viewer (Quick Open — пересечение с `Ctrl+P`).

Поиск — нечёткий (fuzzy match по подстроке и аббревиатуре); результаты группируются по категории (Commands, Operations, Plugins, Settings, Open Files) с заголовком категории между группами. Рядом с каждой командой отображается её горячая клавиша, если назначена (UX-LAW-007 — Command Palette обучает клавиатурным сокращениям).

История последних использованных команд отображается первой при пустом поисковом запросе — сама история ранжируется по частоте, а не только по недавности, чтобы часто используемая команда не терялась после одного случайного вызова другой.

Каждая команда, найденная и выбранная в Command Palette, исполняется полностью с клавиатуры (Enter) — мышь не требуется ни на одном шаге (PRINCIPLE-003).

Превью результата: для команд, изменяющих видимое состояние (переключение темы, применение Recipe), Command Palette показывает live-превью до подтверждения Enter, если это не требует выполнения необратимой Operation (Forgiveness, PRINCIPLE-009) — превью Recipe с необратимой Operation (например, хеширование) показывает только описание эффекта, не выполняет Operation до явного Enter.

---

## 7. Screen Catalog

**Screen:** Welcome Screen
Purpose: Точка входа до открытия Workspace.
When Shown: Первый запуск приложения; закрытие последнего открытого Workspace.
Key Elements: список недавних Workspace, кнопка "New Workspace", кнопка "Open Workspace", ссылка на Documentation.
Interactions: клик по недавнему Workspace открывает его напрямую; Drag & Drop директории на экран инициирует "Open Workspace" с этим путём.
Keyboard Shortcuts: `Ctrl+N` — New Workspace, стрелки — навигация по списку недавних, `Enter` — открыть выделенный.
States: Normal (есть недавние Workspace), Empty (раздел 26), Loading (см. раздел 25, Skeleton при чтении списка недавних Workspace).
Errors: недоступный путь недавнего Workspace показывается Inline Error рядом с записью ("директория не найдена") без блокировки остального списка.
Empty State: см. раздел 26.
Loading State: см. раздел 25.
Transitions: → Workspace (единственный переход).

**Screen:** Workspace
Purpose: Основной рабочий экран — раздел 5.
When Shown: После открытия/создания Workspace, восстанавливается автоматически при перезапуске (FR-005).
Key Elements: Menu Bar, Toolbar, Sidebar, Main Area, Inspector, Bottom Panel, Status Bar.
Interactions: см. разделы 8–20.
Keyboard Shortcuts: глобальный набор раздела 19.
States: Normal, Empty (нет открытых Project), Restoring Session (Loading), Crash-Recovered (раздел 39 Architecture — сводка восстановления перед продолжением).
Errors: Banner Error в Sidebar при ошибке Storage Layer; Dialog только для IntegrityError, требующей решения пользователя (Architecture §33).
Empty State: см. раздел 26.
Loading State: см. раздел 25.
Transitions: → все остальные экраны, вызываемые из Workspace.

**Screen:** Workflow Editor
Purpose: Визуальное построение и отладка Workflow — раздел 10.
When Shown: Открытие существующего Workflow из Explorer или создание нового (`Ctrl+N`, FR-009).
Key Elements: Canvas, Toolbar (Run/Pause/Stop), Minimap, Breadcrumb для вложенности Sub-Workflow.
Interactions: раздел 10.
Keyboard Shortcuts: `Ctrl+N` New Workflow, `F5`/`Ctrl+Enter` Run, `F9` Toggle Breakpoint, `Ctrl+Shift+L` Auto-layout.
States: Draft, Committed, Executing, Paused (Breakpoint), Error (раздел 12 Architecture State Machine).
Errors: Inline Error на несовместимом Port; Banner Error при ошибке Execution (Architecture §33).
Empty State: см. раздел 26.
Loading State: не применимо — открытие Workflow из локального Storage происходит быстрее порога, требующего индикатора (NFR-001).
Transitions: → Hex/Structured Viewer (инспекция Data Slice на Node), → Templates (сохранение как Template).

**Screen:** Hex Viewer
Purpose: Байтовое представление Data Slice — раздел 11.1.
When Shown: Открытие Data Slice, совместимого по типу с любым бинарным содержимым (FR-016).
Key Elements: адресная колонка, hex-колонка, ASCII-колонка, структурное наложение, панель поиска.
Interactions: раздел 11.1, 20.
Keyboard Shortcuts: `Ctrl+G` Go to Offset, `Ctrl+F` Find, `Ctrl+H` Patch (создать Command изменения байт).
States: Normal, Selection Active, Search Active, Patch Pending (несохранённое предложение правки до подтверждения Command).
Errors: Banner Error при ошибке чтения Data Slice (Architecture StorageError).
Empty State: см. раздел 26.
Loading State: Streaming — видимый viewport заполняется первым (раздел 25), остальное подгружается лениво (GOAL-008 Architecture).
Transitions: → Structured Viewer (если применена Parsing Operation), → Inspector (детали выделенного диапазона).

**Screen:** Text Viewer
Purpose: Текстовое представление Data Slice — раздел 11.2.
When Shown: Data Slice с текстовым Data Type/Encoding.
Key Elements: нумерация строк, панель поиска/замены, индикатор Encoding.
Interactions: раздел 11.2.
Keyboard Shortcuts: `Ctrl+F` Find, `Ctrl+H` Find & Replace (Command), `Ctrl+G` Go to Line.
States: Normal, Search Active, Replace Pending.
Errors: Inline Error при некорректной Encoding (символы, не декодируемые выбранной кодировкой, подсвечиваются).
Empty State: см. раздел 26.
Loading State: Streaming, аналогично Hex Viewer.
Transitions: → Hex Viewer (переключение представления одного Data Slice).

**Screen:** JSON/Structured Viewer
Purpose: Древовидное представление структурированных данных — раздел 11.3.
When Shown: Data Slice, распарсенный в Structured Object (FR-017).
Key Elements: дерево узлов, панель поиска по ключам/значениям, кнопки Expand All/Collapse All.
Interactions: раздел 11.3.
Keyboard Shortcuts: стрелки — навигация по дереву, `Space`/`Enter` — раскрыть/свернуть узел, `Ctrl+F` — поиск.
States: Normal, Search Active, Editing Value Pending.
Errors: Inline Error при нарушении схемы (если Data Type декларирует валидацию).
Empty State: см. раздел 26.
Loading State: ленивое разворачивание узлов дерева (раздел 25, Lazy Loading).
Transitions: → Hex Viewer (просмотр исходных байт под структурой).

**Screen:** Image Viewer
Purpose: Отображение изображений — раздел 11.4.
When Shown: Data Slice с MIME Type изображения.
Key Elements: холст изображения, панель информации (размеры, глубина цвета, метаданные), инструмент Pixel Diff.
Interactions: раздел 11.4.
Keyboard Shortcuts: `Ctrl+scroll` Zoom, `Space+drag` Pan.
States: Normal, Zoomed, Diff Mode.
Errors: Banner Error при неподдерживаемом или повреждённом формате изображения.
Empty State: см. раздел 26.
Loading State: Progressive rendering по мере декодирования (раздел 25).
Transitions: → Hex Viewer (просмотр сырых байт, включая скрытые данные — LSB, EXIF).

**Screen:** Binary Diff Viewer
Purpose: Сравнение двух версий Data Slice — раздел 11.5, FR-018.
When Shown: Пользователь явно выбирает две версии/два Data Slice для сравнения.
Key Elements: две синхронизированные колонки, подсветка различий, панель навигации по различиям.
Interactions: раздел 11.5.
Keyboard Shortcuts: `F7`/`Shift+F7` — следующее/предыдущее различие.
States: Normal, No Differences Found (частный случай Empty State).
Errors: Banner Error при несопоставимых по природе Data Slice (явно объясняется, почему сравнение невозможно, UX-LAW-011).
Empty State: см. раздел 26.
Loading State: Progress Bar для больших Data Slice (детерминированная операция сравнения, раздел 25).
Transitions: → Hex Viewer одной из версий.

**Screen:** Network Packet Viewer
Purpose: Структурированное представление сетевого захвата — раздел 11.6, FR-019.
When Shown: Data Slice, распознанный как захват сетевого трафика.
Key Elements: иерархический список пакетов, дерево уровней протокола, панель фильтра.
Interactions: раздел 11.6.
Keyboard Shortcuts: `Ctrl+F` — фильтр по протоколу/полю.
States: Normal, Filtered, No Matches (Empty).
Errors: Inline Error при нераспознанном протоколе внутри сессии (сегмент помечается "Unknown", не блокирует остальное дерево).
Empty State: см. раздел 26.
Loading State: Streaming по мере разбора пакетов (раздел 25).
Transitions: → Hex Viewer конкретного пакета.

**Screen:** Project Properties ("Project Settings")
Purpose: Метаданные и свойства текущего Project — не конфигурация (см. примечание ниже).
When Shown: Explorer context menu → Properties, или Command Palette.
Key Elements: имя, путь Bundle, дата создания, список Snapshot, статус целостности (Architecture §19 Integrity check).
Interactions: переименование Project (Command), просмотр цепочки Snapshot, экспорт (FR-007).
Keyboard Shortcuts: `Alt+Enter` на выделенном Project в Explorer.
States: Normal, Integrity Warning (Architecture §19).
Errors: Banner Error при обнаруженном несоответствии Manifest фактическому содержимому Bundle.
Empty State: не применимо (экран всегда показывает хотя бы метаданные существующего Project).
Loading State: Skeleton при чтении цепочки Snapshot для больших History.
Transitions: → History (полная цепочка), → Export dialog.
**Примечание о трассируемости:** это не третья область видимости Settings System — Architecture §22 определяет ровно две области (Global, Workspace); данный экран отображает свойства сущности Project (FR-006, FR-008), а не конфигурацию.

**Screen:** Workspace Settings
Purpose: Конфигурация уровня Workspace, переопределяющая Global (FR-027).
When Shown: Command Palette → "Workspace Settings", или Sidebar → иконка настроек.
Key Elements: список категорий (Editor, Viewers, Plugins, Keyboard, Appearance), поле поиска настроек.
Interactions: изменение значения применяется немедленно (opt-in Live Preview, PRINCIPLE-009 Forgiveness через возможность вернуть Default).
Keyboard Shortcuts: `Ctrl+,` (с модификатором Workspace) либо через Command Palette.
States: Normal, Search Active, Modified (индикатор рядом с переопределённым относительно Global значением).
Errors: Inline Error при невалидном значении (Architecture §22, откат к Default с предупреждением, не молчаливо).
Empty State: не применимо — всегда показывает хотя бы Default-значения.
Loading State: не применимо (локальное чтение, быстрее порога индикации).
Transitions: → Application Settings (ссылка "изменить глобально").

**Screen:** Application Settings
Purpose: Глобальная конфигурация, применяемая ко всем Workspace (FR-026).
When Shown: Command Palette → "Application Settings", Menu Bar → соответствующий пункт.
Key Elements: идентичен Workspace Settings по структуре категорий (Consistency, PRINCIPLE-008), дополнительно — раздел Telemetry (Architecture §40, строго opt-in) и раздел Editions (Product Bible §15).
Interactions: аналогично Workspace Settings.
Keyboard Shortcuts: аналогично.
States: Normal, Search Active, Modified.
Errors: аналогично Workspace Settings.
Empty State: не применимо.
Loading State: не применимо.
Transitions: → About (версия, Edition).

**Screen:** Plugin Marketplace
Purpose: Поиск, просмотр и установка Plugin (FR-024).
When Shown: Sidebar → Plugins → "Browse Marketplace", или Command Palette.
Key Elements: сетка карточек Plugin, фильтры (категория, рейтинг, дата обновления, уровень доверия автора), поле поиска.
Interactions: раздел 15, 13.5.
Keyboard Shortcuts: `Ctrl+F` — фильтр в пределах Marketplace.
States: Normal, Search Active, No Results (Empty), Offline (Marketplace требует сети — Constraint-003 Bible, состояние отображается явно, не как ошибка).
Errors: Banner Error при недоступности сетевого соединения — формулировка отличает "нет сети" от "ошибка сервера" (UX-LAW-011).
Empty State: см. раздел 26.
Loading State: Skeleton-карточки при первой загрузке каталога (раздел 25).
Transitions: → Plugin Details.

**Screen:** Plugin Details
Purpose: Полная информация о конкретном Plugin перед установкой или после (FR-020, FR-021, FR-025).
When Shown: Клик по карточке в Marketplace, или клик по установленному Plugin в Sidebar → Plugins List.
Key Elements: описание, автор, версия, список запрашиваемых Permission с обоснованием, статус аудита (FR-025), кнопка Install/Uninstall/Enable/Disable.
Interactions: установка требует явного подтверждения списка Permission (раздел 15) — не однокликовая для первой установки, однокликовая для последующего Enable/Disable.
Keyboard Shortcuts: `Enter` на фокусе кнопки действия.
States: Not Installed, Installed-Disabled, Installed-Enabled, Faulted (Architecture §16, Plugin Host Process сбой), Update Available.
Errors: Banner Error "Plugin не отвечает" при состоянии Faulted, с действием Restart/Uninstall.
Empty State: не применимо (экран всегда привязан к конкретному существующему Plugin).
Loading State: Skeleton при загрузке деталей из Marketplace.
Transitions: → Marketplace (назад), → Permission review Popover.

**Screen:** AI Assistant (Sheet/Panel)
Purpose: Взаимодействие с AI Engine — раздел 14, FR-022/023.
When Shown: Bottom Panel вкладка "AI" по умолчанию; открепляется в Sheet по запросу пользователя (раздел 9).
Key Elements: поле ввода запроса, история диалога текущей сессии, карточки AI Suggestion с кнопками Accept/Reject, индикатор активного провайдера (Local/Remote).
Interactions: раздел 14.
Keyboard Shortcuts: `Ctrl+Shift+A` — фокус на AI Panel.
States: Idle, Awaiting Provider Response (Loading), Suggestion Ready (требует подтверждения), Provider Unavailable (Error).
Errors: Banner Error "AI-провайдер недоступен" с указанием, локальный это провайдер или удалённый.
Empty State: см. раздел 26.
Loading State: Streaming ответа провайдера по мере генерации (раздел 25).
Transitions: → Workflow Editor (применение подтверждённого AI Suggestion как Command).

**Screen:** Search Results
Purpose: Результаты Global Search — раздел 13.1.
When Shown: `Ctrl+Shift+F`, отображается в Bottom Panel вкладке "Search".
Key Elements: список результатов с контекстом (Project › Workflow › Node, или Project › Annotation), фильтры (тип, дата).
Interactions: клик по результату переходит к нему в Main Area с сохранением поискового запроса (Anti-Pattern #30 запрещает сброс).
Keyboard Shortcuts: стрелки — навигация по результатам, `Enter` — перейти.
States: Normal, No Results (Empty), Searching (Loading).
Errors: не применимо (поиск по локальным метаданным не подвержен сетевым ошибкам).
Empty State: см. раздел 26.
Loading State: Streaming — результаты появляются по мере обнаружения (раздел 25).
Transitions: → Workflow Editor/Viewer/Project Properties, в зависимости от типа результата.

**Screen:** Logs
Purpose: Просмотр структурированного лога (Architecture §23) для диагностики.
When Shown: Bottom Panel вкладка "Logs".
Key Elements: список записей с уровнем (trace/debug/info/warn/error), фильтр по уровню, поиск по тексту.
Interactions: клик по записи разворачивает структурированные поля.
Keyboard Shortcuts: `Ctrl+F` — фильтр в пределах Logs.
States: Normal, Filtered, Empty.
Errors: не применимо (сам экран не может завершиться ошибкой независимо от Core).
Empty State: см. раздел 26.
Loading State: Streaming по мере поступления новых записей (append-only, Architecture §23).
Transitions: → Diagnostics/Problems (переход по связанному инциденту, если запись — часть health-check).

**Screen:** History
Purpose: Просмотр цепочки Command Log и Execution текущего Project — FR-003.
When Shown: Bottom Panel вкладка "History".
Key Elements: хронологический список Command и Execution, индикатор Reversible/Not Reversible, кнопка перехода к соответствующему Snapshot.
Interactions: клик по записи Command показывает её эффект в Inspector; Undo доступен прямо из списка для Reversible-записей в пределах текущей сессии Undo-стека.
Keyboard Shortcuts: стрелки — навигация, `Ctrl+Z` работает независимо от фокуса на History.
States: Normal, Empty.
Errors: не применимо.
Empty State: см. раздел 26.
Loading State: постраничная подгрузка для длинной History (раздел 25 Lazy Loading).
Transitions: → Binary Diff Viewer (сравнение состояния до/после Command).

**Screen:** Diagnostics / Problems
Purpose: Health-check компонентов и ошибки валидации Workflow — Architecture §24, §12.
When Shown: Bottom Panel вкладка "Problems"; автоматически получает фокус-индикатор (не фокус) при появлении новой критической записи.
Key Elements: список проблем с уровнем серьёзности, ссылка на источник (Node с несовместимым Port, Plugin в Faulted).
Interactions: клик по проблеме переходит к её источнику в соответствующем экране.
Keyboard Shortcuts: `F8`/`Shift+F8` — следующая/предыдущая проблема.
States: Normal, Empty (No Problems — позитивное сообщение, не просто пусто).
Errors: сам экран отображает ошибки других частей системы; собственных ошибок не имеет.
Empty State: см. раздел 26.
Loading State: не применимо (обновляется реактивно через Event Bus, Architecture §9).
Transitions: → Workflow Editor, → Plugin Details.

**Screen:** About
Purpose: Информация о версии, Edition, лицензии.
When Shown: Menu Bar → Help → About.
Key Elements: версия Core, установленная Edition (Community/Professional, Product Bible §15), список открытых лицензий третьих сторон.
Interactions: копирование версии в буфер обмена для отчёта об ошибке.
Keyboard Shortcuts: `Escape` — закрыть.
States: Normal.
Errors: не применимо.
Empty State: не применимо.
Loading State: не применимо.
Transitions: → закрытие (Popover/Dialog, не отдельная вкладка Main Area).

---

## 8. Navigation System

**Хлебные крошки:** применяются при вложенности Sub-Workflow (Project › Workflow › Sub-Workflow уровня N) и при просмотре History (Project › Snapshot); Breadcrumb кликабелен на каждом уровне.

**Навигация назад/вперёд:** `Alt+Left`/`Alt+Right` перемещают по истории посещённых вкладок/выделений в пределах текущего окна, аналогично браузеру — это навигационная история просмотра, не Command Log (UX-LAW-003, отдельно от Undo/Redo раздела 19).

**Навигация между панелями (клавиатурная):** `Ctrl+1`…`Ctrl+5` — фокус на Sidebar/Main Area/Inspector/Bottom Panel/Status Bar соответственно (нумерация фиксирована и не зависит от текущей раскладки).

**Навигация между вкладками:** `Ctrl+Tab`/`Ctrl+Shift+Tab` — следующая/предыдущая вкладка Main Area; список открытых вкладок доступен также через Command Palette (Quick Open).

**Навигация между Project:** переключение открытого Project — через Explorer в Sidebar или Command Palette; несколько Project могут быть открыты одновременно в разных вкладках одного Workspace (FR-006 не ограничивает число одновременно открытых Project).

**Фокус-менеджмент:** после закрытия Dialog фокус возвращается на элемент, вызвавший Dialog; после выполнения команды из Command Palette фокус возвращается в Main Area, если команда не открыла новую панель; после Undo/Redo фокус остаётся на текущей активной панели, не переkey к изменённому объекту (чтобы не терять контекст пользователя, UX-LAW-014).

**Горячие клавиши навигации:** см. сводную таблицу раздела 19.

---

## 9. Window Management

**Docking:** каждая Panel может быть закреплена к любому краю Main Area (кроме Status Bar — фиксирован снизу) перетаскиванием за заголовок; допустимые зоны докинга подсвечиваются во время перетаскивания (Anti-Pattern #21 запрещает Drag & Drop без индикации).

**Floating Panels:** любая Panel может быть откреплена в отдельное плавающее окно того же Renderer Process (не отдельный OS-процесс — Architecture §11 определяет Renderer Process на открытое окно UI Layer, что включает плавающие панели как часть той же логической сессии UI).

**Split View:** Main Area делится горизонтально или вертикально неограниченное число раз; каждая часть — независимая вкладочная область.

**Tabs:** и в Main Area, и в отдельных Panel (например, несколько результатов поиска); порядок вкладок пользователь может менять перетаскиванием, порядок сохраняется (Persistence, PRINCIPLE-012).

**Multiple Windows:** поддерживаются несколько полноценных окон приложения (несколько Renderer Process — Architecture §11), каждое — независимый Workspace или независимый вид (Viewer/Workflow Editor) того же Workspace; данные синхронизируются через общий Main Process, не дублируются.

**Workspace Presets:** пользователь сохраняет текущую раскладку панелей под именем (Settings System, Workspace scope, FR-027); переключение пресета — мгновенное, без перезапуска.

**Window State Persistence:** позиция, размер, докинг всех панелей и окон сохраняются в Session (Workspace State, Architecture §20) и восстанавливаются при следующем открытии Workspace (FR-005).

**Full Screen Mode:** `F11` — скрывает системный хром ОС, сохраняет Menu Bar/Toolbar/Panel DataForge.

**Zen Mode:** отдельная, более агрессивная степень — скрывает все Panel кроме активного Main Area (Canvas или Viewer) и минимальный Status Bar; выход — `Escape` или повторный хоткей.

---

## 10. Workflow Editor UX

**Canvas.** Бесконечный холст без жёстких границ; панорамирование — зажатое колесо мыши или `Space+drag`; зум — `Ctrl+scroll` или жест pinch на трекпаде (раздел 21). Уровень зума отображается в Status Bar Toolbar Workflow Editor.

**Nodes.** Визуальные состояния: **default** (не выделен, не выполняется), **selected** (обводка акцентным цветом), **running** (пульсирующая индикация во время Execution конкретной Node), **success** (кратковременная индикация после успешного завершения, затухает до default), **error** (стойкая индикация до устранения причины), **disabled** (затемнён, исключён из текущего плана выполнения пользователем явно). Состояния взаимоисключающие, кроме selected, которое комбинируется с любым остальным.

```mermaid
stateDiagram-v2
    [*] --> Default
    Default --> Selected: клик пользователя
    Selected --> Default: клик вне Node
    Default --> Running: Execution Engine начал Node
    Selected --> Running: Execution начат при выделенной Node
    Running --> Success: Node завершена успешно
    Running --> Error: Operation вернула ошибку
    Success --> Default: индикация затухла
    Error --> Default: пользователь устранил причину
    Default --> Disabled: пользователь исключил Node
    Disabled --> Default: пользователь включил обратно
```

**Ports.** Входные порты — слева Node, выходные — справа (Consistency, PRINCIPLE-008). Совместимые Port подсвечиваются при наведении на выходной Port другой Node (Immediate Feedback, PRINCIPLE-011); несовместимый по Data Type Port при попытке соединения отклоняется визуально (красная пунктирная линия, не создающая Edge) — Architecture §12 Validation происходит на этом же шаге, до Commit.

**Edges.** Соединение — сплошная линия; во время Execution — анимированный поток вдоль линии в направлении передачи данных, останавливающийся на Breakpoint (раздел 14 Architecture). Анимация подчиняется разделу 23 (отключается при prefers-reduced-motion, заменяется статичной индикацией направления стрелкой).

**Groups.** Отдельной персистентной сущности "Group" не существует (Architecture §42 не содержит такой сущности). Визуальная группировка — интерактивный этап создания Sub-Workflow Node (FR-010): пользователь выделяет несколько Node лассо, вызывает "Collapse to Sub-Workflow" из Context Menu — операция немедленно создаёт настоящий Sub-Workflow Node через Command Bus, не временное визуальное состояние.

**Comments.** Реализованы как Annotation, привязанная к Node или к произвольной точке Canvas (Product Bible/Architecture, сущность Annotation уже поддерживает привязку к Node). Не участвуют в выполнении Workflow (Product Bible Glossary Annotation).

**Minimap.** Уменьшенная проекция всего Graph в углу Canvas; клик по Minimap мгновенно перемещает Viewport; область текущего Viewport подсвечена рамкой на Minimap.

**Search.** Поиск Operation для добавления — открывается `/` на пустом месте Canvas или через Operations Palette Sidebar; результаты — те же, что в Command Palette для категории Operations (единый индекс, FR-014), выбор вставляет Node в точку последнего клика на Canvas.

**Drag & Drop.** Перетаскивание Operation из Operations Palette на Canvas создаёт Node в точке отпускания; во время перетаскивания Canvas подсвечивает валидную зону (не за пределами холста).

**Selection.** Клик — одиночное выделение; Shift+клик — диапазон вдоль порядка создания; Ctrl+клик — добавление/исключение отдельного Node; лассо (зажатая ЛКМ на пустом месте Canvas) — множественное выделение по области.

**Copy/Paste.** `Ctrl+C`/`Ctrl+V` копирует выделенные Node и Edge между ними; вставка в другой открытый Workflow создаёт новые Node с новыми идентификаторами через Command Bus (не общие ссылки на исходные Node) — реализация FR-009 без введения новой персистентной сущности.

**Undo/Redo.** `Ctrl+Z`/`Ctrl+Shift+Z` работают на уровне Command Bus (Architecture §10); история Undo в Workflow Editor не отличается от общей истории Command Log — специального "локального" undo-стека редактора не существует (One source of truth per fact, Vision Law 17).

**Zoom.** Колесо мыши с `Ctrl`, жест pinch, кнопки `+`/`-` в Toolbar, хоткей `Ctrl+0` — сброс к 100%, `Ctrl+Shift+0` — Fit to Screen.

**Auto-layout.** `Ctrl+Shift+L` — автоматическое выравнивание Graph по топологическому порядку слева направо; действие обратимо (`Ctrl+Z`) как обычная Command перемещения Node — не изменяет сам Graph, только визуальные координаты (реализационная деталь FR-009, не новая функциональность, координаты Node — атрибут представления, не часть Graph-модели Architecture §12).

**Validation.** Несовместимость Port — см. Ports выше. Цикл в Graph — Architecture §12 Graph по определению ацикличен для Node/Edge; попытка создать Edge, порождающую цикл, отклоняется на том же шаге, что и несовместимость типов, с отдельным сообщением "создаст цикл" (UX-LAW-011).

**Execution.** Во время Execution: активная Node — состояние running; завершённые — success/error; Toolbar показывает общий прогресс (доля завершённых Node от общего плана, Architecture §14 ExecutionProgress); каждый Port по завершении Node показывает миниатюрное превью Data Slice при наведении.

**Breakpoints.** Клик по левому краю входного Port Node устанавливает Breakpoint (красная точка); `F9` — toggle на выделенной Node. При достижении Breakpoint Execution переходит в Paused (раздел 14 Architecture), Node подсвечивается отдельным состоянием "paused", Inspector автоматически показывает Data Slice на этом Port, Toolbar предлагает Continue/Step/Stop.

**Templates.** Context Menu на выделении → "Save as Template" — сохраняет выделенный поддграф с объявлением параметров (Architecture §12 Template); Template доступен для инстанцирования из Operations Palette наравне с Operation.

**Sub-Workflow.** Двойной клик на Sub-Workflow Node открывает вложенный Workflow в том же Tab с добавлением уровня Breadcrumb (раздел 8); выход — клик по родительскому уровню Breadcrumb или `Escape`.

---

## 11. Viewer UX

**Viewer:** Hex Viewer
Data Types: любой Byte Array / бинарный Data Slice.
Key Features: адресная колонка, hex-колонка, ASCII/UTF-8 колонка, структурное наложение по разобранным полям (FR-016), цветовое кодирование по энтропии/классу байта (переключаемо, PRINCIPLE-001).
Interactions: выделение диапазона перетаскиванием, поиск (hex/text/regex/pattern), редактирование байт как явная Command "Patch Bytes", создающая новую версию Data Slice (Law 1 — исходные байты остаются в History, не перезаписываются).
Keyboard Shortcuts: `Ctrl+G` Go to Offset, `Ctrl+F` Find, `Ctrl+H` Patch.
States: Normal, Selection Active, Search Active, Patch Pending.
Large Data Handling: Viewport запрашивает у Core Engine только видимый диапазон плюс буфер прокрутки (GOAL-008 Architecture); полный размер Data Slice всегда виден в Status Bar независимо от объёма загруженного в память.

**Viewer:** Text Viewer
Data Types: Data Slice с текстовым Encoding.
Key Features: моноширинный шрифт, подсветка синтаксиса при распознанном формате, нумерация строк, отображение невидимых символов (toggle).
Interactions: Find & Replace как явная Command (та же гарантия immutability, что у Hex Viewer Patch); переключение word wrap.
Keyboard Shortcuts: `Ctrl+F`, `Ctrl+H`, `Ctrl+G`.
States: Normal, Search Active, Replace Pending.
Large Data Handling: построчная виртуализация — рендерятся только видимые строки Viewport.

**Viewer:** Structured Data Viewer
Data Types: Structured Object (результат Parsing Operation, FR-017).
Key Features: дерево, сворачивание/разворачивание, поиск по ключам и значениям, редактирование значения как Command.
Interactions: клавиатурная навигация по дереву, drag для изменения порядка элементов Array (если Data Type допускает, создаёт Command).
Keyboard Shortcuts: стрелки, `Space`/`Enter`, `Ctrl+F`.
States: Normal, Search Active, Editing Pending.
Large Data Handling: узлы дерева разворачиваются лениво — дочерние элементы не запрашиваются у Core Engine до явного разворачивания родителя.

**Viewer:** Image Viewer
Data Types: Data Slice с MIME Type изображения (PNG, JPEG, GIF, BMP, WebP).
Key Features: панель информации (размеры, глубина цвета, метаданные EXIF), Pixel Diff между двумя изображениями, отображение скрытых данных (LSB-визуализация как отдельный режим наложения).
Interactions: зум, панорамирование, переключение режима наложения LSB/EXIF.
Keyboard Shortcuts: `Ctrl+scroll` Zoom, `Space+drag` Pan.
States: Normal, Zoomed, Diff Mode, Overlay Active.
Large Data Handling: прогрессивная отрисовка по мере декодирования; для очень больших изображений — рендер по видимой области с mip-уровнями (аналог виртуализации GOAL-008).

**Viewer:** Binary Diff Viewer
Data Types: две версии одного Data Slice либо два независимых Data Slice, выбранных пользователем.
Key Features: синхронная прокрутка двух колонок, подсветка добавленного/удалённого/изменённого, навигация по различиям, экспорт патча (FR-007 в применении к производному Artifact).
Interactions: `F7`/`Shift+F7` навигация по различиям; клик по различию открывает соответствующий диапазон в Hex Viewer каждой версии.
Keyboard Shortcuts: `F7`, `Shift+F7`.
States: Normal, No Differences (частный Empty State), Comparing (Loading для больших объёмов).
Large Data Handling: сравнение выполняется потоково; прогресс отображается детерминированным Progress Bar (раздел 25), поскольку объём известен заранее.

**Viewer:** Network Packet Viewer
Data Types: Data Slice, распознанный как сетевой захват.
Key Features: иерархическое дерево пакетов/протоколов/полей, фильтрация по протоколу или значению поля, подсветка выбранного поля синхронно с Hex Viewer байт этого пакета.
Interactions: сворачивание/разворачивание уровней протокола, ввод фильтра.
Keyboard Shortcuts: `Ctrl+F` — фокус на поле фильтра.
States: Normal, Filtered, No Matches.
Large Data Handling: список пакетов виртуализирован построчно; разбор нового пакета выполняется по требованию прокрутки (Streaming, раздел 25).

---

## 12. Inspector UX

Inspector — единственная панель, содержимое которой определяется исключительно текущим выделением в Main Area (Context First, PRINCIPLE-002): выделение Node показывает свойства Node и Port; выделение диапазона в Viewer показывает метаданные Data Slice этого диапазона (Encoding, Data Type, Provenance); выделение Plugin в Sidebar показывает его Permission и статус.

**Секции свойств:** General (имя, тип, идентификатор), Specific (свойства, зависящие от типа объекта — параметры Operation для Node, Data Type для Port), Metadata (Provenance/History — ссылка на полную цепочку в разделе History).

**Редактируемые свойства** визуально отличаются от нередактируемых (иконка карандаша или явная граница поля ввода, Consistency PRINCIPLE-008); попытка редактирования нередактируемого свойства невозможна на уровне интерфейса, а не блокируется постфактум сообщением об ошибке.

**Валидация вводимых значений:** инлайн, до подтверждения (Enter/потеря фокуса); невалидное значение подсвечивается Inline Error с объяснением ожидаемого формата, значение не применяется как Command до исправления.

**Связь с выделением:** Inspector обновляется реактивно, без задержки сверх UX-LAW-002 (100ms), при изменении выделения в любом источнике (Viewer, Workflow Editor, Sidebar).

**Горячие клавиши:** `Ctrl+I` — фокус на Inspector с сохранением текущего выделения.

**История изменений выделенного объекта:** отдельная вкладка внутри Inspector "History" показывает подмножество общей History (раздел 7, Screen: History), отфильтрованное по текущему выделенному объекту — переиспользование данных, не дублирование логики фильтрации (Vision Law 17).

---

## 13. Search UX

### 13.1 Global Search (Ctrl+Shift+F)
Область поиска: имена Project, Workflow, Node, Annotation, Recipe, Template в пределах открытого Workspace — метаданные, индексируемые Core Engine и Project System. Полнотекстовый поиск по содержимому произвольного Data Slice не входит в объём (не обосновано ни одним FR Product Bible — во избежание введения незаявленной индексирующей возможности). Фильтры: тип сущности, Project, дата последнего изменения. Результаты показывают контекст (путь Project › Workflow › Node). Навигация — раздел 8. Сохранение поисковых запросов — как именованный Recipe поиска в Settings System, Workspace scope.

### 13.2 Project Search
Тот же механизм, что 13.1, с предустановленным фильтром по текущему открытому Project — не отдельная реализация (переиспользование, Vision Law 17).

### 13.3 Workflow Search
Поиск в пределах текущего открытого Workflow — по названиям Node, содержимому Comments/Annotation, привязанным к Node; вызывается `/` на Canvas (раздел 10) или отдельным полем поиска в Toolbar Workflow Editor.

### 13.4 Command Search (Ctrl+Shift+P)
См. раздел 6 Command Palette.

### 13.5 Plugin Search
Поиск в пределах Marketplace (FR-024) — фильтры по категории, рейтингу, дате обновления, уровню доверия автора (раздел 15). Отдельно от Global Search, поскольку Marketplace — сетевой источник данных (Constraint-003 Bible), а не локальный индекс.

---

## 14. AI UX

**AI Panel:** по умолчанию — вкладка Bottom Panel; открепляется в Sheet у правого края окна по явному действию пользователя (докинг, раздел 9).

**Контекст:** AI Engine получает только тот Data Slice/Workflow, на который пользователь явно указал текущим выделением при формировании запроса — не весь Project (Architecture §17 Privacy). Панель отображает "Контекст запроса: [имя выделенного объекта]" перед отправкой.

**Возможности** (UI-обёртки над FR-022/FR-023): "Объясни эти данные", "Предложи операцию", "Найди аномалию", "Сгенерируй Workflow по описанию" — каждая представлена кнопкой быстрого действия над полем ввода, дополнительно доступна как обычный текстовый запрос.

**Подтверждение:** AI Suggestion отображается как отдельная карточка с кнопками Accept/Reject; Accept формирует обычную Command через Command Bus (та же гарантия Undo, что у любой Reversible Command) — AI Engine не имеет иного пути повлиять на данные (Architecture CONSTRAINT-018).

**Прозрачность:** каждая карточка AI Suggestion и каждая Annotation, созданная по результату "Найди аномалию", помечена лейблом "AI" с отличным визуальным стилем (заливка/иконка), не совпадающим ни с одним стилем пользовательского или детерминированного контента (UX-LAW-021).

**Индикатор провайдера:** панель показывает текущий активный класс провайдера — "Локально" или "Удалённо ([имя хоста])" — согласно двум классам провайдеров Architecture §17; переключение провайдера — в Application Settings.

**Privacy:** при использовании удалённого провайдера панель показывает Popover с точным содержимым, которое будет отправлено, до отправки запроса (Architecture §17 Privacy) — запрос не отправляется до явного подтверждения в этом Popover при первом использовании удалённого провайдера в сессии.

---

## 15. Plugin UX

**Marketplace:** раздел 7 (Screen: Plugin Marketplace), 13.5.

**Установка:** первая установка — явное подтверждение списка Permission (Plugin Details, раздел 7); прогресс — Progress Bar с возможностью отмены (раздел 25); по завершении — Notification "Plugin установлен" с действием "Enable".

**Обновление:** доступность обновления показывается бейджем на Plugin в Sidebar и в Plugin Details; обновление — ручное действие пользователя по умолчанию (не автоматическое — Anti-Pattern #28 запрещает автообновление с ломающими изменениями); Settings позволяет включить автообновление только для Plugin, не запрашивающих новые Permission относительно установленной версии.

**Управление:** toggle Enable/Disable в Sidebar Plugins List и в Plugin Details — мгновенный эффект, не требует перезапуска приложения (Architecture §16, Plugin Host Process активируется/деактивируется динамически).

**Permissions:** каждый запрошенный Permission в Plugin Details сопровождается человекочитаемым обоснованием, извлечённым из Manifest Plugin (Architecture §16); список группируется по категории (Файловая система, Сеть, Категории Data Type).

**Безопасность:** Plugin, не прошедший ручной аудит для чувствительных категорий Permission (Product Bible FR-025), явно помечен статусом "Community — не аудирован" отдельно от "Verified"; предупреждение показывается перед первой установкой такого Plugin как отдельный шаг подтверждения.

**Удаление:** Uninstall в Plugin Details удаляет Plugin Bundle целиком; если Plugin регистрировал Operation, использованные в существующих Workflow, System показывает предупреждение со списком затронутых Workflow до подтверждения удаления (Forgiveness, PRINCIPLE-009 — предотвращение неожиданной поломки).

**Ошибки плагинов:** переход в состояние Faulted (Architecture §16, §24) отображается Banner Error в Sidebar рядом с конкретным Plugin, не как общая ошибка приложения — изоляция ошибки визуально соответствует изоляции Sandbox архитектурно (Architecture §34).

**Trust:** три визуальных уровня — Verified (прошёл ручной аудит), Automated-Only (прошёл только автоматический аудит), Local (установлен вручную из файла, не через Marketplace, FR-021) — каждый со своей иконкой в Sidebar и Marketplace.

---

## 16. Notifications System

**Типы:** Info, Success, Warning, Error — визуально различимы цветом и иконкой (не только цветом, Accessibility раздел 22).

**Позиция:** правый верхний угол Workspace, стек новых уведомлений сверху вниз.

**Продолжительность:** Info/Success — автоскрытие через 5 секунд или по клику; Warning/Error — не скрываются автоматически, требуют явного закрытия (UX-LAW-004 применительно к потенциально важной информации).

**Действия:** уведомление может содержать до двух кнопок действия (например, Retry, Undo, Details) — не более, чтобы не превращать Notification в Dialog (Anti-Pattern #1).

**Центр уведомлений:** иконка в Status Bar (раздел 5.8) с счётчиком непрочитанных; клик открывает хронологический список всех уведомлений текущей сессии.

**Do Not Disturb:** переключатель в Status Bar приостанавливает появление новых Toast (кроме Error), уведомления по-прежнему накапливаются в Notification Center.

**Приоритеты:** критические уведомления (потеря соединения с Plugin Host Process, IntegrityError) не подавляются даже в Do Not Disturb.

**Источник данных:** Notification — UI-проекция `DomainEvent`/`DiagnosticEvent` Event Bus (Architecture §9), отфильтрованная по релевантности для текущего пользователя — не собственный независимый источник состояния (One source of truth, Vision Law 17).

---

## 17. Dialog System

**Modal Dialogs:** используются исключительно для решений, требующих обязательного выбора перед продолжением работы — подтверждение необратимого действия (удаление Project), выбор при обнаруженном конфликте (IntegrityError). Модальный Dialog обязан устанавливать фокус на первый интерактивный элемент немедленно при открытии (Anti-Pattern #12).

**Sheets:** используются для контента, требующего внимания, но не блокирующего остальную работу — Plugin Details, открепленный AI Panel. Приоритет над Modal Dialog везде, где это технически укладывается в задачу (Правило раздела 17 задания).

**Popovers:** используются для быстрого точечного выбора рядом с вызвавшим элементом — выбор Data Type для Custom Port, Privacy-превью AI-запроса.

**Confirmation Dialogs:** только для деструктивных, необратимых или труднообратимых действий; текст обязан называть конкретные последствия ("Project 'X' и 3 связанных Workflow будут удалены безвозвратно"), не обобщённое "Вы уверены?" (Anti-Pattern #6).

**Error Dialogs:** только для ошибок, требующих решения перед продолжением (Architecture IntegrityError); содержат Retry/Ignore/Report Details, где применимо технически.

**Save Dialogs:** при попытке закрыть Project/Workflow с несохранёнными изменениями (Modified в Status Bar) — три опции: Save, Don't Save, Cancel.

**Правило:** Modal Dialog — крайний случай, не первый инструмент; по умолчанию рассматриваются Sheet и Popover (соответствует Правилу задания и UX-LAW-014, минимизации потери контекста).

---

## 18. Context Menus

**Workflow Editor — Canvas:** Paste, Add Operation (открывает Search раздела 10), Auto-layout, Add Comment.
**Workflow Editor — Node:** Cut/Copy/Delete, Disable/Enable, Toggle Breakpoint (`F9`), Collapse to Sub-Workflow, Save as Template, Add Comment.
**Workflow Editor — Edge:** Delete, Add Breakpoint on target Port.
**Workflow Editor — Selection (несколько Node):** Collapse to Sub-Workflow, Align, Group Disable/Enable.

**Viewer — Hex:** Copy (hex/text), Patch Bytes, Go to Offset, Add Annotation, Find Selection.
**Viewer — Text:** Copy, Find & Replace Selection, Add Annotation.
**Viewer — JSON/Structured:** Copy Value, Copy Path, Expand/Collapse All, Add Annotation.
**Viewer — Image:** Copy, Save As, Toggle Overlay.
**Viewer — Diff:** Copy Difference, Export Patch, Jump to Same Offset in Other Version.

**Sidebar — Project:** Open, Properties, Export, Delete, New Workflow.
**Sidebar — Folder (внутри Explorer):** New Workflow, New Folder, Rename, Delete.
**Sidebar — File/Data Slice:** Open in [совместимый Viewer список], Rename, Delete, Show Provenance.

**Inspector:** Copy Value, Reset to Default (для редактируемых свойств Settings-происхождения).

**Tabs:** Close, Close Others, Close All, Close to the Right, Move to New Window (создаёт Multiple Window, раздел 9).

**Status Bar:** переключение видимых индикаторов (например, скрыть индикатор Encoding), доступ к Notification Center.

---

## 19. Keyboard UX

**Command Palette:** `Ctrl+Shift+P` / `Cmd+Shift+P`.
**Quick Open:** `Ctrl+P` / `Cmd+P` — открыть Project/Workflow/Data Slice по имени.
**Глобальные горячие клавиши:** активны из любого контекста, кроме модального Dialog с захваченным фокусом.
**Контекстные горячие клавиши:** активны только при фокусе на конкретной панели (см. Keyboard Shortcuts в карточках раздела 7, 10, 11).
**Навигация без мыши:** `Tab`/`Shift+Tab` — по интерактивным элементам в порядке, соответствующем визуальному потоку (Accessibility раздел 22); `Ctrl+1`…`Ctrl+5` — фокус на основные панели (раздел 8).
**Customizable:** любая горячая клавиша переопределяется через Application Settings → Keyboard (хранится Settings System, Global или Workspace scope, FR-026/027).
**Cheat Sheet:** `Ctrl+K Ctrl+S` — открывает Flyout со списком всех активных в текущем контексте горячих клавиш, включая переопределённые пользователем.
**Конфликты:** при назначении горячей клавиши, уже занятой другой командой в том же контексте, Settings показывает Inline Error с именем конфликтующей команды и предлагает переназначить обе.

**Обязательные глобальные горячие клавиши:**

| Shortcut | Action |
|---|---|
| Ctrl+Shift+P | Command Palette |
| Ctrl+P | Quick Open |
| Ctrl+S | Save |
| Ctrl+Z | Undo |
| Ctrl+Shift+Z | Redo |
| Ctrl+F | Find |
| Ctrl+Shift+F | Global Search |
| Ctrl+N | New Workflow |
| Ctrl+W | Close Tab |
| Ctrl+Tab | Next Tab |
| Ctrl+Shift+Tab | Previous Tab |
| Ctrl+B | Toggle Sidebar |
| Ctrl+J | Toggle Bottom Panel |
| Ctrl+I | Focus Inspector |
| Ctrl+Shift+A | Focus AI Panel |
| Ctrl+K Ctrl+S | Keyboard Cheat Sheet |
| F11 | Full Screen |
| Escape | Close Panel / Cancel |

Примечание: пункт "Ctrl+\`" (Toggle Terminal) из шаблона задания не включён — DataForge не содержит встроенного терминала общего назначения (Product Bible §3 "DataForge IS NOT: язык программирования общего назначения и не среда его исполнения"); функциональный эквивалент горячей клавиши для DataForge — `Ctrl+J` (Bottom Panel, включая Logs).

---

## 20. Mouse UX

**Drag & Drop:** Operation из Operations Palette на Canvas (раздел 10); файл из ОС на Explorer или Canvas — инициирует импорт как новый Data Slice (Source Node); Panel за заголовок — Docking (раздел 9).
**Resize:** перетаскивание границы Panel изменяет её ширину/высоту с сохранением (Persistence, PRINCIPLE-012); перетаскивание границы колонки в табличных Viewer (Network Packet Viewer) изменяет её ширину.
**Selection:** клик — одиночное; Shift+клик — диапазон; Ctrl+клик — добавить/убрать из множественного выделения; лассо — область (раздел 10 для Canvas, аналогично в списках Sidebar).
**Hover:** тултип с задержкой ~500ms для элементов без постоянной подписи (Anti-Pattern #9); превью Data Slice на Port во время Execution (раздел 10).
**Scroll:** вертикальный — колесо; горизонтальный — Shift+колесо; в Canvas — панорамирование (раздел 10).
**Zoom:** `Ctrl+scroll` — единый жест для Canvas, Image Viewer, Hex Viewer (масштаб текста).
**Middle Click:** на вкладке — закрытие вкладки; на ссылке (например, путь Provenance) — открытие в новой вкладке.
**Right Click:** контекстное меню — раздел 18.
**Double Click:** на Node — раскрытие Sub-Workflow (раздел 10) или переход к редактированию параметра; на слове в Text Viewer — выделение слова; на файле в Explorer — открытие в Viewer по умолчанию для его Data Type.
**Triple Click:** выделение строки в Text Viewer; выделение всего значения узла в Structured Viewer.

---

## 21. Touch & Gestures

DataForge — desktop-first платформа (Product Bible Assumption 2); тач-интерфейс и мобильные форм-факторы явно исключены из объёма продукта (Product Bible §14 Out of Scope, "Mobile Client"). Специализированная поддержка сенсорных экранов не проектируется в этой версии документа.

Ограниченная поддержка жестов трекпада включена, поскольку не требует новой архитектурной возможности — это альтернативный ввод для уже определённых desktop-взаимодействий:
- **Pinch** на трекпаде — эквивалент `Ctrl+scroll` (Zoom) в Canvas, Image Viewer, Hex Viewer.
- **Двухпальцевый свайп** — эквивалент горизонтальной/вертикальной прокрутки.
- **Long Press** (там, где ОС предоставляет его как стандартный жест трекпада/планшета-ввода) — эквивалент Right Click, открывает Context Menu.

Полноценные тач-жесты для мобильных форм-факторов не описываются — это предмет пересмотра Product Bible §14 Out of Scope, а не данного документа.

---

## 22. Accessibility

**Screen Reader Support:** каждый интерактивный элемент имеет доступное имя и роль; порядок озвучивания соответствует логическому порядку Tab-навигации (раздел 19); изменение состояния Node (running/success/error) объявляется screen reader через ARIA live region без необходимости повторного фокуса.

**High Contrast Mode:** DataForge поддерживает системную высококонтрастную тему как отдельную тему (раздел 27) — не имитацию через фильтр поверх обычной темы, чтобы избежать искажения информации, передаваемой цветом.

**Zoom:** интерфейс сохраняет функциональность и не обрезает контент при системном увеличении до 200% (UX-LAW-020); текст перетекает, панели не выходят за границы окна фиксированной шириной.

**Keyboard Only:** полная навигация без мыши гарантируется PRINCIPLE-003 Keyboard First и разделом 19 — каждое действие, описанное в разделах 10–18, обязано иметь клавиатурный путь.

**Color Blind Support:** ни одно состояние (running/success/error в разделе 10, Trust-уровни Plugin в разделе 15, типы Notification в разделе 16) не передаётся исключительно цветом — обязательно сопровождается иконкой, формой индикатора или текстовой подписью.

**Reduced Motion:** при активной системной настройке `prefers-reduced-motion` анимации раздела 23, помеченные необязательными, отключаются; анимации, несущие информацию (прогресс Execution), заменяются статичным эквивалентом с той же информацией без движения.

**Focus Indicators:** Focus Ring виден на каждом интерактивном элементе при клавиатурной навигации, не появляется при взаимодействии мышью (чтобы не создавать визуальный шум для мышиных пользователей) — стандартное различение `:focus-visible`.

**Minimum Target Size:** ни один интерактивный элемент не меньше 24×24px, включая элементы высокой плотности Hex Viewer (сама ячейка байта может быть меньше визуально, но её интерактивная область дополняется до минимума).

Traces to: Product Bible NFR-009 (Accessibility, P2), UX-LAW-019.

---

## 23. Animation Guidelines

**Когда использовать:** переход между экранами; открытие/закрытие Panel; изменение состояния элемента (hover/active/selected); прогресс выполнения; поток данных вдоль Edge (раздел 10); появление/исчезновение Notification.

**Когда запрещено:** при первом запуске (Welcome Screen не задерживает пользователя декоративной анимацией); при активном `prefers-reduced-motion` (раздел 22); для Error/критических Notification (появляются мгновенно, без анимации нарастания); при операциях, где скорость важнее эстетики (Patch Bytes в Hex Viewer применяется мгновенно, без анимации перехода значения).

**Продолжительность:** микровзаимодействия — 100–200ms; переходы между экранами — 200–300ms; открытие панелей — 150–250ms; прогресс — непрерывный, плавный, синхронизированный с реальным значением из Architecture ExecutionProgress, не искусственно сглаженный сверх фактического прогресса (не вводить пользователя в заблуждение относительно скорости, соответствует Доверию из §1).

**Принципы:** анимация служит цели объяснения происходящего (UX-LAW-001), не задерживает пользователя (Скорость из §1) и консистентна во всём приложении (Consistency, PRINCIPLE-008) — единый набор easing-кривых и длительностей для всех эквивалентных переходов.

---

## 24. Error UX

**Inline Errors:** рядом с конкретным элементом — несовместимый Port (раздел 10), невалидное значение Inspector/Settings (разделы 12, 7).

**Banner Errors:** в верхней части конкретной панели, не блокируют остальной интерфейс — ошибка Plugin (раздел 15), ошибка чтения Data Slice в конкретном Viewer (раздел 11), недоступность Marketplace (раздел 7).

**Dialog Errors:** только для критических ошибок, требующих решения перед продолжением — IntegrityError (Architecture §33), конфликт при откате обновления (Architecture §38).

**Notification Errors:** некритические ошибки, не блокирующие текущий контекст работы — сбой фонового Health Check (Architecture §24), не требующий немедленной реакции.

**Структура сообщения:** каждое сообщение об ошибке в любой форме обязано отвечать на три вопроса в этом порядке — Что произошло → Почему → Что делать дальше (UX-LAW-011); отдельно — Error Code для поиска в документации/отчёте (Architecture §33 — типизированные `CoreError`/`EngineError`/`IoError`/`PluginReportedError` предоставляют естественный источник кода).

**Recovery Actions:** Retry (транзиентная `IoError`), Undo (если ошибка возникла как побочный эффект применённой Command), Ignore (для некритических предупреждений валидации), Details (разворачивает технический контекст для отчёта), Report (формирует Diagnostics-пакет, раздел 24 Architecture, без содержимого Data Slice — Privacy).

**Error Codes:** формируются из типа ошибки Architecture §33 и слоя её возникновения, стабильны между версиями для одной и той же причины (позволяет искать решение по коду).

**Логирование:** каждая отображённая пользователю ошибка одновременно попадает в Logging System (Architecture §23) — интерфейс никогда не показывает ошибку, не оставляющую следа для диагностики.

**Правило "Белой смерти":** пустой экран без интерфейса не допускается ни при какой ошибке — минимум Menu Bar и Status Bar с индикацией проблемы остаются доступны всегда (Architecture Crash Recovery, раздел 39, обеспечивает это на уровне восстановления состояния).

---

## 25. Loading UX

**Skeleton Screens:** для первоначальной загрузки экрана с известной структурой — Welcome Screen список недавних, Marketplace карточки.

**Progress Bars:** для операций с известным объёмом работы — Binary Diff Viewer сравнение, установка Plugin, Execution Workflow (детерминированная доля завершённых Node, Architecture §14).

**Indeterminate Spinners:** только при действительно неизвестной длительности (например, ожидание ответа удалённого AI-провайдера до первого токена) — минимизируются везде, где возможна оценка прогресса.

**Streaming:** Hex/Text/Network Viewer — данные отображаются по мере доступности видимого диапазона (раздел 11), не после полной загрузки.

**Background:** длительная Execution не блокирует остальной интерфейс — пользователь продолжает работать в другом Tab, Toolbar показывает статус фоново выполняющегося Workflow.

**Inline Loading:** индикатор внутри конкретного элемента — например, кнопка Toolbar Run временно заменяется на Pause/Stop с миниатюрным индикатором вместо блокировки всей Toolbar.

**Lazy Loading:** узлы Structured Viewer, строки History, страницы Search Results — подгружаются по мере прокрутки/раскрытия (раздел 11, 7).

**Правило:** каждая отображаемая загрузка сопровождается видимой возможностью отмены, если операция может быть отменена архитектурно (Architecture §27 Cancellation) — если операция технически неотменяема, кнопка отмены не показывается вовсе, а не показывается неработающей (Anti-Pattern #18).

---

## 26. Empty States

**Workspace (нет открытых Project):** иллюстрация + текст "Начните с создания или открытия Project" + кнопки "New Project"/"Open Project" — направляет к следующему действию, не просто сообщает об отсутствии данных (Правило раздела 26 задания).

**Project (пустой проект):** "В этом Project ещё нет Workflow" + кнопка "New Workflow" + ссылка на быстрый JTBD-ориентированный шаблон (Recipe/Template из Marketplace или встроенных).

**Workflow Editor (новый Workflow):** пустой Canvas с полупрозрачной подсказкой "Перетащите Operation из панели слева или нажмите `/` для поиска".

**Viewer (нет данных):** "Нет данных для отображения" + предложение открыть Data Slice через Explorer или Quick Open.

**Search Results (ничего не найдено):** "Ничего не найдено по запросу «…»" + предложение проверить фильтры или расширить область поиска (Project → Workspace).

**Marketplace (нет плагинов по запросу):** "Плагины не найдены" + предложение изменить фильтры + ссылка "Создать свой Plugin" (Plugin SDK, Architecture §37).

**History (нет истории):** "История появится здесь после первого действия" — не показывается как ошибка, поскольку это ожидаемое состояние нового Project.

**Logs (нет логов):** "Логов пока нет" — нейтральная формулировка, отличная от Diagnostics/Problems Empty State ("No Problems" — позитивная формулировка, раздел 7), поскольку отсутствие логов не является позитивным сигналом само по себе.

---

## 27. Dark Mode & Themes

**Light Theme, Dark Theme:** обе поставляются в комплекте; **Dark Theme — тема по умолчанию** для профессионального инструмента (снижение утомляемости при долгих сессиях работы с плотной визуальной информацией, Персоны Reverse Engineer/Security Researcher).

**High Contrast Theme:** отдельная тема, не производная фильтрация (раздел 22).

**Custom Themes:** пользователь создаёт тему из палитры базовых токенов цвета через Application Settings; хранится в Settings System, Global scope (FR-026).

**Системная тема:** опция "Follow System" — автоматическое переключение Light/Dark по настройке ОС.

**Переключение тем без перезагрузки:** мгновенное применение — тема является чистым представлением поверх неизменной модели данных (Architecture PRINCIPLE-004 Immutable by Default распространяется и на то, что смена темы не может изменить ни один Data Slice или Workflow).

---

## 28. Responsive Behaviour

**1080p (1920×1080)** — минимальное поддерживаемое разрешение: Sidebar и Inspector автоматически сворачиваются в узкие иконочные полосы при недостатке места, а не обрезаются (Правило раздела 28 задания — сворачивание, не скрытие).

**1440p (2560×1440)** — рекомендуемое разрешение, полная раскладка по умолчанию без компромиссов.

**4K (3840×2160)** — поддержка High DPI: векторные иконки и типографика масштабируются без потери чёткости; плотность информации (PRINCIPLE-006) использует дополнительное пространство для увеличения видимой области Hex/Structured Viewer, не для увеличения отступов.

**Ultrawide (3440×1440, 5120×1440)** — Main Area по умолчанию использует Split View из двух областей (например, Workflow Editor + связанный Viewer) вместо растягивания одной области сверх читаемой ширины колонок.

**Несколько мониторов** — Panel и Multiple Windows (раздел 9) распределяются по мониторам по явному действию пользователя (перетаскивание окна); раскладка per-монитор сохраняется в Window State Persistence (раздел 9).

**Правило:** ни одна информация не теряется при изменении размера окна — при недостатке места происходит сворачивание панели в компактный режим (иконки без подписи, с тултипом) или включение горизонтальной прокрутки в табличных представлениях, но не обрезание содержимого без индикации.

---

## 29. User Flows

**1. Первый запуск и создание Workspace.** Welcome Screen (пусто, раздел 26) → "New Workspace" → выбор директории (системный диалог ОС, не DataForge UI) → Workspace открывается пустым (раздел 26) → Onboarding Empty State предлагает "New Project".

**2. Создание нового проекта.** Workspace → Sidebar Explorer → Context Menu "New Project" (или Command Palette) → ввод имени → Project создан и открыт, показывает Empty State Project (раздел 26).

**3. Импорт файла в проект.** Explorer Context Menu "Import" или Drag & Drop файла из ОС на Explorer/Canvas → Project System создаёт Source Node/Data Slice (Architecture §28 Data Ingestion) → Notification "Импортировано" → файл появляется в Explorer.

**4. Открытие файла в Hex Viewer.** Explorer → двойной клик на Data Slice → открывается Viewer по умолчанию для его Data Type (обычно Hex Viewer для нераспознанного бинарного формата) → раздел 11.1.

**5. Создание Workflow с нуля.** `Ctrl+N` → пустой Workflow Editor (раздел 26) → Drag & Drop Source Node или выбор существующего Data Slice → раздел 10.

**6. Добавление операций в Workflow.** `/` на Canvas или Drag & Drop из Operations Palette → выбор Operation → Node создан → соединение Port существующего Node с новым (раздел 10 Ports).

**7. Запуск Workflow и просмотр результатов.** Toolbar "Run" (`F5`) → Execution визуализация (раздел 10) → по завершении Sink Node создаёт Artifact → двойной клик на Artifact открывает соответствующий Viewer.

**8. Отладка Workflow с брейкпоинтами.** Клик на входной Port Node → Breakpoint установлен → "Run" → выполнение останавливается на Breakpoint → Inspector показывает Data Slice → Toolbar "Continue"/"Step" → раздел 10.

**9. Сохранение и экспорт результатов.** `Ctrl+S` фиксирует Snapshot (FR-008) → Explorer Context Menu на Artifact/Project "Export" → диалог выбора формата и пути (FR-007) → Notification по завершении.

**10. Установка плагина из Marketplace.** Sidebar Plugins → "Browse Marketplace" → поиск/фильтр (13.5) → клик по карточке → Plugin Details → "Install" → подтверждение Permission → Progress → "Enable".

**11. Использование AI для анализа данных.** Выделение Data Slice в Viewer → `Ctrl+Shift+A` фокус AI Panel → кнопка "Объясни эти данные" или свободный запрос → ответ/предложение → Accept создаёт Command, Reject отбрасывает без следа кроме записи отклонения (раздел 14).

**12. Сравнение двух файлов в Diff Viewer.** Мультивыделение двух Data Slice в Explorer (Ctrl+клик) → Context Menu "Compare" → Binary Diff Viewer открывается (раздел 11.5).

**13. Поиск данных в проекте.** `Ctrl+Shift+F` → ввод запроса → результаты в Bottom Panel (13.1) → клик по результату переходит к нему.

**14. Создание шаблона Workflow.** Выделение поддграфа в Workflow Editor → Context Menu "Save as Template" → объявление параметров → Template доступен в Operations Palette (раздел 10 Templates).

**15. Кастомизация раскладки и сохранение пресета.** Перетаскивание/докинг панелей (раздел 9) → Command Palette "Save Workspace Preset" → ввод имени → пресет доступен для быстрого переключения.

```mermaid
sequenceDiagram
    actor User
    participant WE as Workflow Editor
    participant CB as Command Bus
    participant EE as Execution Engine
    participant Viewer

    User->>WE: Ctrl+N (New Workflow)
    WE-->>User: пустой Canvas (Empty State)
    User->>WE: "/" поиск Operation
    WE-->>User: список результатов
    User->>WE: выбор Operation → создать Node
    WE->>CB: Command "Add Node"
    User->>WE: соединить Port двух Node
    WE->>CB: Command "Add Edge"
    User->>WE: F5 (Run)
    WE->>EE: execute(workflow)
    EE-->>WE: ExecutionProgress (по Node)
    WE-->>User: визуализация running/success
    EE-->>WE: ExecutionCompleted, Artifact создан
    User->>Viewer: двойной клик на Artifact
    Viewer-->>User: отображение результата
```

```mermaid
flowchart TD
    A[Запуск приложения] --> B{Есть недавние Workspace?}
    B -- Нет --> C[Welcome Screen: Empty State]
    B -- Да --> D[Welcome Screen: список недавних]
    C --> E["New Workspace"]
    D --> F{Выбор действия}
    F -- New Workspace --> E
    F -- Открыть недавний --> G[Открытие Workspace]
    E --> H[Выбор директории - системный диалог]
    H --> I[Workspace создан, пуст]
    G --> J{Session восстановлена?}
    J -- Да --> K[Workspace как при закрытии]
    J -- Нет/повреждена --> L[Crash-Recovered сводка]
    I --> M[Empty State: New Project]
    K --> N[Обычная работа]
    L --> N
```

---

## 30. UX Anti-Patterns

1. **Модальное окно для некритической информации** — прерывает поток работы. Правильно: Sheet, Notification или Inline. (← UX-LAW-014)
2. **Скрытые действия (mystery meat navigation)** — функциональность ненаходима. Правильно: видимые контролы или Command Palette. (← UX-LAW-017)
3. **Необратимая операция без подтверждения** — потеря данных. Правильно: Undo или диалог подтверждения для деструктивных действий. (← UX-LAW-004/005)
4. **Блокировка интерфейса без индикатора прогресса** — ощущение зависания. Правильно: Progress Bar + возможность отмены. (← UX-LAW-008/013)
5. **Потеря контекста при навигации** — дезориентация. Правильно: Breadcrumb, сохранение состояния. (← UX-LAW-014)
6. **Неинформативное сообщение об ошибке** ("Something went wrong") — тупик для пользователя. Правильно: что произошло, почему, что делать, код ошибки. (← UX-LAW-011)
7. **Неявное изменение данных** — потеря доверия. Правильно: явное действие → результат, исходные данные всегда видны. (← UX-LAW-015)
8. **Автовоспроизведение анимации/видео** — отвлекает, расходует ресурсы. Правильно: статичное состояние, запуск по требованию. (← §23)
9. **Скрытие важной информации за иконкой без подписи** — неоднозначность. Правильно: иконка + подпись или тултип. (← PRINCIPLE-005)
10. **Разное поведение одинаковых элементов** — нарушение консистентности. Правильно: единая Design System. (← UX-LAW-016)
11. **Белый экран при загрузке** — ощущение зависания. Правильно: Skeleton Screen или Progress Indicator. (← §25)
12. **Отсутствие фокуса при открытии диалога** — нарушение accessibility. Правильно: фокус на первом элементе Dialog. (← §22)
13. **Изменение порядка элементов списка без причины** — потеря ориентации. Правильно: стабильный порядок или явная сортировка. (← PRINCIPLE-007)
14. **Скрытие горячих клавиш** — power user не ускоряется. Правильно: тултипы, меню, Cheat Sheet. (← UX-LAW-007)
15. **Подтверждение каждого действия** — замедляет, раздражает. Правильно: Undo вместо подтверждения. (← PRINCIPLE-009)
16. **Неконсистентная терминология** — путаница. Правильно: единый глоссарий (раздел 0), одинаковые термины везде. (← UX-LAW-016)
17. **Скрытие системных требований плагина** — необъяснимый отказ. Правильно: явные требования и несовместимости в Plugin Details. (← §15)
18. **Кнопка "Cancel" без эффекта** — ложное обещание. Правильно: реальная отмена с откатом (Architecture §27 Cancellation). (← UX-LAW-012)
19. **Изменение размера окна без сохранения** — повторная настройка каждый раз. Правильно: Persistence всех размеров и позиций (§9). (← UX-LAW-010)
20. **Скрытие пути к файлу** — пользователь не знает, где его данные. Правильно: путь всегда виден (Project Properties, §7). (← Доверие §1)
21. **Drag & Drop без визуальной индикации** — непонятно, куда бросать. Правильно: подсветка Drop Zone. (← PRINCIPLE-011)
22. **Бесконечная прокрутка без возврата к началу** — потеря навигации. Правильно: кнопка "К началу" или пагинация. (← UX-LAW-014)
23. **Тултип, перекрывающий целевой элемент** — не виден сам объект. Правильно: умное позиционирование. (← PRINCIPLE-011)
24. **Отсутствие индикатора сохранения** — неизвестность состояния данных. Правильно: индикатор Modified/Saved в Status Bar (§5.8). (← UX-LAW-004)
25. **Кнопка "Delete" без возможности восстановить** — потеря данных. Правильно: Undo (Command Bus, Architecture §10). (← UX-LAW-005)
26. **Сложный пароль без возможности показать его** — ошибки ввода. Правильно: Show/Hide toggle. (← PRINCIPLE-011)
27. **Изменение настроек без Preview** — эффект не виден до применения. Правильно: live preview (§7 Settings). (← PRINCIPLE-011)
28. **Автоматическое обновление плагинов с ломающими изменениями** — Workflow ломаются незаметно. Правильно: явное обновление, changelog, откат (§15). (← UX-LAW-012)
29. **Отсутствие индикации, что данные обрезаны** — неполнота незаметна. Правильно: индикатор "показано N из M" (PRINCIPLE-005). (← UX-LAW-009)
30. **Сброс фильтров/поиска при переключении вкладок** — потеря контекста. Правильно: сохранение состояния фильтров (§13). (← UX-LAW-014)
31. **Горячая клавиша, работающая только в одной раскладке клавиатуры** — неработоспособность для части пользователей. Правильно: клавиши по физическому коду, не по символу раскладки. (← UX-LAW-007)
32. **AI-вывод без маркировки "Сгенерировано AI"** — можно принять за реальные данные. Правильно: явная маркировка (§14). (← UX-LAW-021)

---

## 31. UX Traceability Matrix

| UX Decision | UX-LAW | FR / Architecture Reference | Persona |
|---|---|---|---|
| Hex Viewer со структурным наложением и цветовым кодированием | UX-LAW-006, UX-LAW-009 | FR-016 | Reverse Engineer |
| Patch Bytes как Command, не in-place правка | UX-LAW-015 | Constraint-004 (Architecture), Law 1 | Digital Forensics Investigator |
| Structured Data Viewer с редактированием через Command | UX-LAW-015 | FR-017 | Data Journalist |
| Image Viewer с LSB/EXIF наложением | UX-LAW-009 | Architecture §15 Viewer Engine | Reverse Engineer |
| Binary Diff Viewer навигация по различиям | UX-LAW-006 | FR-018 | Digital Forensics Investigator |
| Network Packet Viewer иерархия протоколов | UX-LAW-006 | FR-019 | Security Researcher |
| Workflow Editor: визуальный граф, Node/Port/Edge | UX-LAW-006, UX-LAW-001 | FR-009 | Backend / Platform Architect |
| Sub-Workflow через "Collapse to Sub-Workflow" | UX-LAW-006 | FR-010 | Backend / Platform Architect |
| Breakpoints и пошаговая отладка | UX-LAW-001, UX-LAW-013 | FR-011 | Reverse Engineer |
| Экспорт Workflow как читаемый документ | UX-LAW-009 | FR-012 | Data Journalist |
| Command Palette как единый индекс Operation | UX-LAW-017 | FR-014 | Security Researcher |
| Plugin SDK точка "Save as Template" | UX-LAW-010 | Architecture §12/§37 | Backend / Platform Architect |
| Plugin Details с прозрачным списком Permission | UX-LAW-011, UX-LAW-001 | FR-020 | Security Researcher |
| Enable/Disable Plugin мгновенно | UX-LAW-002 | FR-021 | Data / Automation Engineer |
| AI Suggestion с обязательным Accept/Reject | UX-LAW-012, UX-LAW-021 | FR-022, GOAL-009 (Architecture) | Security Researcher |
| AI Annotation с меткой "AI" | UX-LAW-021 | FR-023 | Security Researcher |
| Marketplace публикация/поиск | UX-LAW-017 | FR-024 | Backend / Platform Architect |
| Индикатор Trust-уровня Plugin (Verified/Automated/Local) | UX-LAW-001 | FR-025 | Digital Forensics Investigator |
| Application/Workspace Settings разделение областей | UX-LAW-010, UX-LAW-018 | FR-026, FR-027 | Data / Automation Engineer |
| Undo/Redo через единый Command Bus | UX-LAW-005 | Architecture §10 | Backend / Platform Architect |
| Notification как проекция Event Bus | UX-LAW-002, UX-LAW-013 | Architecture §9 | все персоны |
| Project Properties вместо "Project Settings" | UX-LAW-001 | FR-006, FR-008 | Data Journalist |
| History-вкладка Inspector фильтрует общую History | UX-LAW-009 | FR-003 | Digital Forensics Investigator |
| Global Search ограничен метаданными, не содержимым | UX-LAW-006 | Product Bible §13 (Product Boundaries) | все персоны |
| Multiple Windows через несколько Renderer Process | UX-LAW-010 | Architecture §11 | Backend / Platform Architect |
| Keyboard Cheat Sheet Ctrl+K Ctrl+S | UX-LAW-007 | NFR-009 (Bible) | все персоны |
| Accessibility: Focus Ring, Color Blind Support | UX-LAW-019 | NFR-009 (Bible) | все персоны |

---

# OUTPUT QUALITY GATES — Проверка

1. **Полнота законов:** 22 UX-LAW сформулированы (раздел 2), минимум 20 выполнен. ✅
2. **Полнота антипаттернов:** 32 UX Anti-Pattern сформулированы с объяснением (раздел 30), минимум 30 выполнен. ✅
3. **Полнота экранов:** все 20 обязательных экранов описаны по полному шаблону (раздел 7). ✅
4. **Полнота Viewers:** все 6 обязательных Viewer описаны с горячими клавишами и Large Data Handling (раздел 11). ✅
5. **Полнота сценариев:** все 15 User Flow описаны пошагово, ключевые снабжены диаграммами (раздел 29). ✅
6. **Полнота горячих клавиш:** глобальный набор определён (раздел 19), с явным обоснованием единственного отклонения от шаблона (Terminal). ✅
7. **Полнота состояний:** каждый экран раздела 7 содержит States/Errors/Empty State/Loading State. ✅
8. **Трассируемость:** каждое значимое UX-решение ссылается на FR, NFR, GOAL, CONSTRAINT Architecture или UX-LAW (раздел 31 сводит ключевые). ✅
9. **Непротиворечивость Vision:** ни одно решение не нарушает Law 1–18 Vision (в частности, immutability соблюдена во всех Viewer с "редактированием"). ✅
10. **Непротиворечивость Product Bible:** Project Properties явно не вводит третью область Settings; Global Search явно не вводит полнотекстовую индексацию данных, не заявленную FR. ✅
11. **Непротиворечивость Architecture:** AI-индикатор провайдера соответствует двум классам провайдеров §17; Multiple Windows соответствует модели Renderer Process §11; Undo/Redo — единый Command Bus §10, не отдельный UI-стек. ✅
12. **Дизайн-готовность:** каждый экран, Viewer и взаимодействие описаны достаточно детально для построения макетов без уточняющих вопросов. ✅
13. **Frontend-готовность:** состояния (раздел 10 Node State Diagram, разделы 7/11 States) формализованы как конечные автоматы, пригодные для реализации.✅
14. **QA-готовность:** каждый экран и Anti-Pattern формулируют проверяемое условие (наличие/отсутствие конкретного поведения). ✅
15. **Нет неоднозначных трактовок:** формулировки используют "обязан"/"не должен"; единственное исключение из шаблона (Terminal) явно обосновано, не оставлено как недосказанность. ✅

Документ готов.
