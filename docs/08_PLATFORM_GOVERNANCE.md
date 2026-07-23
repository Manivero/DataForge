# DataForge — Platform Governance & Cross-Document Contracts

**Документ:** `docs/08_PLATFORM_GOVERNANCE.md`  
**Статус:** Нормативный. Базовый контракт для реализации и изменения документации.  
**Подчинение:** `00_VISION.md` → `01_PRODUCT_BIBLE.md` → `02_ARCHITECTURE.md`.  
**Назначение:** устраняет неоднозначность между предметными спецификациями, не дублируя их реализацию.

---

## 1. Authority, terminology and change control

### 1.1 Order of authority

При расхождении требований применяется следующий порядок:

1. `00_VISION.md` — неизменяемые принципы и Product Laws.
2. `01_PRODUCT_BIBLE.md` — продуктовые границы, требования и приоритеты.
3. `02_ARCHITECTURE.md` — слои, владение, процессы, границы безопасности и хранения.
4. Этот документ — общие междокументные контракты.
5. Доменные спецификации (`03`–`07` и последующие) — детали в своей области.
6. ADR/RFC и код — реализация; они не могут ослаблять документы уровнем выше.

Нижестоящий документ обязан исправляться, а не получать постоянное «исключение», если конфликтует с вышестоящим. Нормативные слова **обязан**, **запрещено**, **не должен** имеют обязательную силу; **может** обозначает разрешённый, но не обязательный вариант.

### 1.2 Canonical ownership vocabulary

- **Architecture Core Layer** — только Data Model, content-addressed persistence, Snapshot/History primitives и публичные Core contracts. Он не владеет UI, Plugin, Workflow, Operation или Execution runtime.
- **Engine** — владелец поведения своей предметной области согласно `02_ARCHITECTURE.md`.
- **Infrastructure** — Event Bus, Command Bus, Settings, Logging и Diagnostics; она не является скрытым владельцем доменного состояния.
- **Draft** — единственное изменяемое рабочее представление до Commit. `DataSlice`, Snapshot, Document и committed Workflow всегда неизменяемы.
- **Operation** — только детерминированное, side-effect-free преобразование. Недетерминированный AI-вывод — Suggestion, а не Operation и не результат Workflow.

### 1.3 Controlled evolution

Изменение публичного формата, SDK, семантики Operation или междокументного контракта требует RFC с: проблемой, трассировкой к Vision/FR, альтернативами, threat model, миграцией, обратимостью, performance profile, планом тестирования и документационным diff. Решение фиксируется ADR; release не допускается без обновления всех затронутых источников истины и автоматической проверки ссылок/ID.

Критическое исправление безопасности может временно отключить опасную возможность или Plugin, но не может молча менять пользовательские данные. После такого изменения обязателен ADR и migration/incident note.

---

## 2. Canonical data, identity and reproducibility contract

### 2.1 Immutable data identity

Каждый `DataSlice` имеет:

- instance ID (UUID v7) для локальной адресации;
- `content_digest`: BLAKE3 от точных канонических байтов;
- byte length, Data Type, encoding/MIME и provenance;
- для производного Slice — `DerivationRecord`.

Равенство содержимого определяется `content_digest` **и** length; instance ID не является хешем и не используется для доказательства целостности. Исходный файл никогда не перезаписывается. Любое изменение создаёт новый Slice и новую запись происхождения.

### 2.2 Derivation record and execution capsule

`DerivationRecord` обязан хранить входные digest, `OperationId`, точную версию и digest артефакта реализации Operation, каноническую сериализацию параметров, выходной digest, timestamp и ссылку на `ExecutionCapsule`.

`ExecutionCapsule` фиксирует всё, что влияет на результат: версии Core/Workflow/Operation/Plugin SDK, schema version, declared Data Type, locale/timezone/clock policy, seed (если допустимая детерминированная операция его принимает), resource policy и идентификатор supported platform profile. Секреты в capsule не хранятся: допускаются только стабильные ссылки на Secret Provider. Внешнее окружение, случайность, wall-clock, доступная RAM и незафиксированная версия Plugin не могут быть неявными входами.

Replay считается успешным только при совпадении output digest либо при явно документированном comparator для типов с допуском. Отсутствующая точная зависимость переводит запуск в `NotReproducible`; система не должна выдавать его за replay.

### 2.3 Canonical serialization

Для подписей, digest и cache key используется каноническая сериализация: порядок ключей определён, Unicode нормализован, числа и отсутствующие поля имеют единственное представление, а незначимые пробелы не учитываются. Читаемый JSON/YAML — экспортная форма; он не является основанием для текстового diff, подписи или cache key.

Ключ кэша включает input digest, `OperationId`, точную версию/implementation digest, canonical parameters и все результатообразующие поля `ExecutionCapsule`. Cancellation token, viewport, UI state и diagnostics в ключ не входят. Кэш — оптимизация; он никогда не меняет результат, provenance или порядок наблюдаемых ошибок.

---

## 3. Portability and dependency closure

### 3.1 Project portability classes

Project Bundle обязан явно указывать один из классов:

| Class | Contents | Guarantee |
|---|---|---|
| `reference` | Workflow, metadata, relative URI и digest внешних данных | Открывается только после успешного разрешения и проверки внешних зависимостей. |
| `self-contained` | Все обязательные DataSlice, Workflow, Snapshot и dependency lockfile | Передаётся и проверяется офлайн без внешних файлов. |
| `redacted` | Полная структура и воспроизводимые placeholders без чувствительных байтов | Пригоден для review/шаблона, но не заявляется как воспроизводимый результат. |

Слова «portable» и «самодостаточный» разрешены только для `self-contained`. `reference` Bundle обязан до запуска показать отсутствующие или несовпадающие зависимости и их digest; обход проверки запрещён.

### 3.2 Workflow dependency lock

`.dfworkflow` и Project Bundle содержат lockfile с точными версиями и implementation digest всех Operation/Plugin, типами входов, required permissions и schema versions. Абсолютные пути, secrets, machine-local variables и opaque UI state запрещены. Импорт проверяет lockfile до выполнения; несовместимость даёт объясняемую ошибку либо режим просмотра без выполнения.

### 3.3 Secrets and egress

`Secret<T>` хранится исключительно в platform secret provider или в явном пользовательском vault reference. Его значение не попадает в Project, Workflow, logs, telemetry, diagnostics, history, exports или cache key. Сетевой запрос — это отдельная Command с preview точного egress payload, целевого host, цели и retention policy; для AI и Plugin согласие не наследуется от другой функции или другого host.

---

## 4. Durability, recovery and integrity

### 4.1 Commit protocol

Storage Layer применяет write-ahead protocol: validate → write temporary immutable Document → flush file data → atomically publish/rename → durably append commit record → acknowledge Command. На платформах, где это требуется для обещания durability, синхронизируется содержащая директория. Запись с checksum/digest или schema error никогда не публикуется как valid.

Command Log содержит intent, precondition (ожидаемый Snapshot/digest), result reference и committed marker. На recovery применяются только полностью committed записи; prepared, но не committed записи откатываются или переигрываются строго по их idempotent protocol, никогда «на глаз». Пользователь получает отчёт о восстановлении до продолжения работы.

### 4.2 Migration and backup

Каждая migration объявляет source/target schema, является идемпотентной, тестируется на golden fixtures и оставляет исходный Document нетронутым до успешной валидации нового. До необратимой migration продукт создаёт проверяемую резервную копию или предлагает export; rollback запрещается только с ясной причиной и путём восстановления данных.

Integrity failure переводит сущность в режим безопасного чтения. Автоматическое «исправление» без нового immutable Document и audit record запрещено.

---

## 5. Security, supply chain and privacy gates

### 5.1 Trust model

Пользовательские файлы, импортированные Workflow, Plugin Bundle, Marketplace metadata, IPC payload и ответы удалённых провайдеров считаются untrusted input. Core/Engine валидируют размер, schema, type, depth, resource budget и canonical digest на границе доверия. Просмотр данных не должен исполнять код из данных.

Plugin имеет минимальные capability-scoped разрешения: read/write только по user-approved handles или путям, network только по конкретным host/port/protocol, bounded memory/CPU/time и отсутствие доступа к другим Plugin, Renderer или произвольному IPC. Разрешение имеет grant ID, срок/область и может быть немедленно отозвано; disable, revocation или signature failure прекращают новые вызовы и отменяют активные по безопасной кооперативной процедуре.

### 5.2 Supply chain and updates

Core и Plugin update проверяются до установки по pinned trusted root/threshold signatures, версии, digest и anti-rollback policy. Доверие аудита относится к конкретному immutable Plugin artifact, а не к имени Publisher или прежней версии. Локальная установка не становится `Verified` без той же проверки происхождения; пользователь явно видит уровень доверия и запрошенные capabilities.

Release gate включает SBOM, vulnerability review, signed provenance, reproducible-build verification для release artifacts, conformance/security tests SDK и rollback/migration test. Уязвимый или отозванный Plugin перестаёт исполняться, а уже созданные Workflow сохраняют возможность просмотра и объяснимую диагностику отсутствующей зависимости.

### 5.3 Privacy and AI

Telemetry строго opt-in, locally inspectable и минимальна по данным. Support bundle по умолчанию redacted и предварительно просматривается пользователем. AI request классифицируется как local или remote; для remote обязателен egress preview, provider identity, host, data minimization, пользовательское согласие и объяснение retention. AI output всегда маркируется по происхождению, не изменяет Graph/DataSlice сам и превращается в обычную Command только после отдельного Accept.

---

## 6. Performance, accessibility and release readiness

### 6.1 Workload profiles

Ни один абсолютный latency budget не применяется к Operation без workload profile: input type/size/distribution, hardware class, operating system, cache state, concurrency и measurement method. UI response остаётся отдельным бюджетом: accepted input feedback <100 ms и UI thread/frame не блокируется тяжёлой работой. Long-running work обязан быть cancellable, observable и scheduled off UI thread.

Performance regression оценивается относительно зафиксированного profile и статистически устойчивого baseline; допустимый порог, шум и exception фиксируются в RFC/benchmark metadata, а не неявным числом в коде.

### 6.2 Accessibility and UX acceptance

Для каждой пользовательской поверхности release gate проверяет: keyboard-only completion критического сценария, visible focus, semantic name/role/state, contrast/token validation во всех темах, no-color-only meaning, 200% zoom/reflow и reduced-motion equivalent. Canvas/large-data surfaces обязаны иметь эквивалентную доступную навигацию и текстовую/структурную инспекцию состояния.

### 6.3 Definition of release ready

Функция готова к Stable только когда выполнены: requirements traceability; threat model; privacy/egress review; deterministic and recovery tests; migration/rollback decision; architecture boundary test; accessibility acceptance; workload benchmark; documentation/SDK change note; monitoring without user-content leakage. Неизвестное или не пройденное условие означает Experimental, а не Stable.

---

## 7. Governance invariants

GOV-INVARIANT-001: Один факт имеет одного нормативного владельца; копии содержат ссылку, а не альтернативную семантику.

GOV-INVARIANT-002: Выполнение, признанное воспроизводимым, содержит dependency closure и ExecutionCapsule.

GOV-INVARIANT-003: Проект не называется portable, если его обязательные данные или зависимости не включены и не проверены.

GOV-INVARIANT-004: Никакие секреты или пользовательские байты не покидают устройство, журнал или экспорт без явного, конкретного согласия.

GOV-INVARIANT-005: Применённая Command либо durably committed и recoverable, либо не видна как завершённая.

GOV-INVARIANT-006: Security trust не наследуется между версиями Plugin/Update artifact.

GOV-INVARIANT-007: Production quality gate измерим и имеет владельца; декларация «готово» без доказательства невалидна.
