# DataForge — Product Bible

**Документ:** `docs/01_PRODUCT_BIBLE.md`
**Статус:** Единственный авторитетный источник истины о продукте.
**Подчинение:** Полностью подчинён `docs/00_VISION.md`. При любом конфликте побеждает Vision.
**Не описывает:** реализацию, визуальный дизайн, код. Описывает только то, чем продукт является.

---

## 0. Glossary

Каждый термин, использованный в этом документе, определён здесь. Термин, отсутствующий в этой таблице, не должен использоваться в тексте.

| Term | Definition | Scope | Related Terms |
|---|---|---|---|
| Workspace | Корневой контейнер рабочего окружения пользователя, привязанный к директории на файловой системе; хранит настройки уровня окружения и список открытых Project. | Product | Project, Session, Workspace State |
| Project | Самодостаточный контейнер, объединяющий Workflow, ссылки на данные, Annotation и Snapshot для одной задачи анализа. | Product | Workspace, Workflow, Snapshot |
| Workflow | Направленный граф Node и Edge, описывающий детерминированное преобразование данных; центральная сущность продукта. | Product | Node, Edge, Operation, Pipeline |
| Node | Единица графа Workflow, инкапсулирующая одну Operation, источник, приёмник данных или вложенный под-Workflow. | Product | Workflow, Operation, Port |
| Edge | Направленная связь между Port двух Node, определяющая путь потока данных. | Product | Node, Port, Graph |
| Port | Типизированная точка входа или выхода Node, определяющая допустимый Data Type. | Product | Node, Edge, Data Type |
| Operation | Детерминированная, атомарная функция преобразования данных с объявленным входом, выходом и обратимостью. | Product | Node, Operations Library |
| Pipeline | Линейный частный случай Workflow без ветвления; используется как упрощённое представление для простых сценариев. | Product | Workflow, Node |
| Recipe | Сохранённая, именованная конфигурация конкретной Operation или короткой Pipeline для повторного использования без сохранения как полноценный Template. | Product | Operation, Template, Macro |
| Artifact | Результат выполнения Workflow — производные данные, сохранённые как отдельная неизменяемая сущность внутри Project. | Product | Project, Snapshot |
| Viewer | Компонент представления, отображающий Data Slice в одной из форм (Hex, Text, Structured, Network, Binary Diff) без хранения собственного состояния данных. | Product | Inspector, Data Slice |
| Inspector | Панель, отображающая метаданные и свойства выбранного Node, Port или Data Slice. | Product | Viewer, Data Slice |
| Plugin | Изолированный, декларирующий свои права модуль, расширяющий Operations Library, Viewer System или Core через публичный Plugin SDK. | Product | Plugin System, Marketplace, Sandbox |
| Graph | Формальная структура данных, лежащая в основе Workflow: множество Node и Edge без циклов. | Product | Workflow, Node, Edge |
| Session | Текущее состояние взаимодействия пользователя с Workspace между открытием и закрытием приложения. | Product | Workspace State, Execution Context |
| History | Полная, неизменяемая последовательность операций, применённых к данным с момента их появления в Project. | Product | Snapshot, Data Slice |
| Snapshot | Неизменяемая точка состояния Project или Workflow, зафиксированная в определённый момент времени. | Product | History, Project, Workflow |
| Template | Сохранённый, параметризуемый Workflow, предназначенный для повторного применения к новым Data Slice. | Product | Workflow, Recipe |
| Macro | Записанная пользователем последовательность действий в интерфейсе, воспроизводимая как единое действие. | Product | Template, Recipe |
| Workspace State | Совокупность данных о текущем состоянии Workspace: открытые Project, расположение панелей, активные Viewer. | Product | Workspace, Session |
| Execution Context | Совокупность параметров, при которых выполняется Workflow: версия Core Engine, доступные Plugin, ограничения ресурсов. | Product | Workflow, Core Engine |
| Data Slice | Именованная, неизменяемая единица данных, над которой выполняются Operation; исходный источник для одного или нескольких Node. | Product | Data Type, History |
| Annotation | Пользовательская пометка, привязанная к Data Slice, Node или диапазону байт, не влияющая на выполнение Workflow. | Product | Project, Data Slice |
| Marketplace | Каталог публикации, обнаружения и установки Plugin, прошедших Security Vision аудит. | Product | Plugin, Plugin System |
| Core Engine | Модуль, исполняющий Workflow детерминированно и владеющий моделью неизменяемых данных. | Module | Workflow, Data Slice |
| Workspace Manager | Модуль, управляющий жизненным циклом Workspace и Workspace State. | Module | Workspace, Session |
| Project System | Модуль, управляющий жизненным циклом Project, включая хранение, версионирование и экспорт. | Module | Project, Snapshot |
| Workflow Editor | Модуль визуального построения, редактирования и отладки Workflow. | Module | Workflow, Node, Edge |
| Operations Library | Модуль, владеющий каталогом всех доступных Operation, встроенных и предоставленных Plugin. | Module | Operation, Plugin |
| Viewer System | Модуль, предоставляющий все Viewer и Inspector как проекции Data Slice. | Module | Viewer, Inspector |
| Plugin System | Модуль, обеспечивающий изолированное выполнение Plugin и управление их правами. | Module | Plugin, Sandbox |
| AI Assistant | Модуль, предлагающий преобразования и наблюдения на основе анализа Data Slice и Workflow, без права молчаливого изменения данных. | Module | AI Suggestion, Workflow |
| Settings & Configuration | Модуль, хранящий конфигурацию уровня Workspace и глобального уровня, локально по умолчанию. | Module | Workspace, Local-first |
| Sandbox | Изолированная среда выполнения Plugin, ограничивающая доступ к файловой системе, сети и памяти рамками объявленных прав. | Product | Plugin, Permission |
| Permission | Явно объявленное и предоставленное пользователем право Plugin на доступ к определённому ресурсу или возможности. | Product | Plugin, Sandbox |
| Sub-Workflow | Workflow, вложенный как единый Node внутрь другого Workflow. | Product | Workflow, Node |
| Breakpoint | Точка в Workflow, останавливающая выполнение перед указанным Node для инспекции данных на его Port. | Product | Workflow Editor, Data Slice |
| Data Type | Формальная классификация данных (примитивная, составная или специализированная), определяющая допустимые Operation и Viewer. | Product | Port, Data Slice |
| MIME Type | Метаданные, описывающие исходный формат Data Slice в терминах общепринятого стандарта интернет-медиатипов. | Product | Data Slice, Data Type |
| Encoding | Метаданные, описывающие способ представления байтов Data Slice в виде текста или другой формы (например Base64, UTF-8). | Product | Data Slice, Data Type |
| Compression | Метаданные, описывающие алгоритм сжатия, применённый к исходным байтам Data Slice до их появления в Project. | Product | Data Slice |
| Provenance | Полная, неизменяемая цепочка происхождения Data Slice от исходного источника до текущего состояния. | Product | History, Data Slice |
| Manifest | Декларативный файл внутри Project или Plugin, описывающий его содержимое, версию и объявленные Permission. | Product | Project, Plugin |
| Bundle | Формат хранения Project или Plugin на диске — структурированный набор файлов, включая Manifest. | Product | Project, Plugin |
| AI Suggestion | Предложение AI Assistant, визуально помеченное как таковое, требующее явного подтверждения перед применением. | Product | AI Assistant, Provenance |
| Golden-Output Test | Автоматизированный тест, сверяющий результат Operation или Workflow с заранее зафиксированным эталонным результатом для проверки детерминизма. | Documentation | Operation, Non-Functional Requirement |
| Community Edition | Издание продукта, включающее полный локальный функционал без ограничений объёма данных или сложности Workflow. | Product | Editions |
| Professional Edition | Издание продукта, добавляющее приоритетный доступ к аудиту Marketplace и официальную поддержку поверх Community Edition. | Product | Editions |
| Enterprise Edition | Издание продукта для организационного развёртывания; на текущем горизонте не планируется. | Product | Editions |
| Persona | Обобщённый профиль типа пользователя, используемый для проверки полноты покрытия продуктовых решений. | Documentation | JTBD, Functional Requirement |
| JTBD | Job To Be Done — формализованная задача пользователя, независимая от конкретной реализации решения. | Documentation | Persona, Functional Requirement |
| Functional Requirement (FR) | Конкретное, проверяемое требование к поведению продукта, обязанное иметь происхождение из JTBD, Module и Vision. | Documentation | JTBD, Module, Traceability Matrix |
| Non-Functional Requirement (NFR) | Требование к качественному свойству системы (производительность, безопасность и др.), выраженное в измеримой метрике. | Documentation | Functional Requirement |
| MoSCoW | Метод приоритизации требований по категориям Must/Should/Could/Won't Have. | Documentation | Functional Requirement, Priority |
| Lifecycle Stage | Стадия зрелости модуля или функции: Draft, Experimental, Stable, Deprecated, Removed. | Documentation | Module, Feature Catalog |
| Risk Register | Реестр продуктовых рисков с оценкой вероятности, влияния и стратегией снижения. | Documentation | Module |
| Constraint | Жёсткое, не подлежащее нарушению ограничение продукта, выведенное из Vision. | Documentation | Vision Principle |
| Rule | Правило поведения продукта, применимое к одному или нескольким Module. | Documentation | Module |
| Invariant | Неизменяемое утверждение, которому обязано соответствовать содержимое этого документа при любом будущем пересмотре. | Documentation | Document Invariants |
| Vision Principle | Ссылка на конкретный раздел или закон `00_VISION.md`, обосновывающий продуктовое решение. | Documentation | Functional Requirement |
| Traceability Matrix | Сводная таблица, связывающая каждый FR с его JTBD, Module, Persona и Vision Principle. | Documentation | Functional Requirement |
| Quality Gate | Объективный критерий полноты и непротиворечивости, которому обязан соответствовать этот документ. | Documentation | Document Invariants |

---

## 1. Assumptions

1. Пользователь работает локально по умолчанию. Обоснование: соответствует Vision Law 5 (Offline-first); продукт не может требовать сетевого соединения для базовой работы.
2. DataForge является desktop-first приложением. Обоснование: профессиональные сценарии инспекции больших объёмов данных требуют полного доступа к файловой системе и локальным вычислительным ресурсам.
3. Все данные принадлежат пользователю. Обоснование: Vision Law 8 (User always owns data) требует экспортируемости и отсутствия vendor lock-in.
4. Все Operation являются детерминированными. Обоснование: Vision Law 2 (Every transformation is reproducible) делает недетерминированную Operation архитектурным дефектом, а не приемлемым исключением.
5. Plugin выполняются в изолированной среде выполнения. Обоснование: Vision Law 14 (Security by default) и запрет Plugin Privilege Escalation.
6. Core не зависит ни от одного стороннего Plugin. Обоснование: Vision §18 Platform Vision — ядро остаётся стабильным и малым независимо от состояния экосистемы расширений.
7. Работа с данными происходит по модели неразрушающего редактирования. Обоснование: Vision Law 1 (Data is immutable) — исходные байты Data Slice не перезаписываются никогда.
8. Пользователь имеет право экспортировать все свои данные в открытых форматах. Обоснование: Vision Law 8 и запрет анти-паттерна Vendor Lock-in of User Data.
9. Наличие сети — опциональное дополнение, не предпосылка. Обоснование: Vision Law 5; сетевые возможности (Marketplace, AI-провайдеры) относятся к дополняющим, а не базовым сценариям.
10. Любой человек может создать Plugin без модификации Core. Обоснование: Vision Law 6 (Plugin-first) и Vision §20 Plugin Vision.

Если предположение окажется ложным, пересмотр начинается с этой секции, затем каскадно проверяются секции 6, 8, 13, 21 и 25.

---

## 2. Product Definition

DataForge — локальная профессиональная платформа для инспекции, преобразования, визуализации и автоматизации работы с данными в любой форме: бинарные потоки, текст, структурированные форматы, сетевой трафик. Она предназначена для специалистов, чья работа требует понимания структуры и происхождения данных: инженеров по безопасности, реверс-инженеров, исследователей форматов, разработчиков и аналитиков данных. DataForge решает проблему фрагментации инструментов анализа данных, объединяя разрозненные однопрофильные утилиты в единую среду с общей моделью данных, единой историей преобразований и единым механизмом расширения. В отличие от специализированных инструментов-предшественников, DataForge не копирует их архитектуру, а выводит собственную из принципов неразрушающего редактирования, детерминизма и локальной работы с данными. Продукт остаётся платформой расширений, а не набором встроенных фич под каждую нишу.

---

## 3. Product Identity

### DataForge IS:

1. Локальная профессиональная платформа анализа и преобразования данных.
2. Workflow-first среда — граф преобразований является первоклассным документом, а не журналом действий.
3. Desktop-first приложение с полным офлайн-функционалом.
4. Детерминированная система: одинаковый вход всегда даёт одинаковый выход.
5. Неразрушающая по умолчанию: исходные данные никогда не перезаписываются.
6. Расширяемая через открытый Plugin SDK без модификации Core.
7. Безопасная по умолчанию: изоляция Plugin, минимизация привилегий.
8. Объяснимая: любой автоматизированный вывод, включая AI, сопровождается обоснованием.
9. Кросс-доменная: применима в информационной безопасности, форензике, журналистике данных, бэкенд-инженерии.
10. Средой с полной историей: каждое преобразование данных фиксируется и инспектируемо.
11. Платформой, а не приложением: ядро предоставляет примитивы, сценарии собираются пользователем и Plugin.
12. Средой с единым источником данных: все Viewer — проекции одной модели, а не независимые копии.
13. Средой, в которой пользователь безусловно владеет своими данными и может их экспортировать в открытом формате.
14. Инструментом с паритетом автоматизации: всё, что доступно в интерфейсе, доступно и программно.
15. Продуктом с ограниченным, стабильным ядром, растущим преимущественно через экосистему Plugin.

### DataForge IS NOT:

1. Не универсальная IDE для разработки программного обеспечения.
2. Не отдельный самостоятельный Hex-редактор как узкоспециализированный продукт.
3. Не форензик-инструмент с юридической сертификацией для судебной экспертизы.
4. Не инструмент полного реверс-инжиниринга бинарников уровня дизассемблера или декомпилятора.
5. Не облачный SaaS с обязательной привязкой к серверу поставщика.
6. Не текстовый редактор или редактор исходного кода общего назначения.
7. Не язык программирования общего назначения и не среда его исполнения.
8. Не система контроля версий кода, заменяющая существующие инструменты этого класса.
9. Не система хранения данных или база данных.
10. Не платформа реального времени для многопользовательского совместного редактирования.
11. Не SIEM-система и не система мониторинга инфраструктуры в реальном времени.
12. Не файловый менеджер операционной системы.
13. Не среда обучения или хостинга собственных моделей машинного обучения.
14. Не low-code конструктор произвольных приложений, не связанных с анализом данных.
15. Не инструмент, требующий сетевого соединения для выполнения базовых сценариев анализа.

---

## 4. User Personas

**Name:** The Reverse Engineer
**Role:** Специалист по анализу вредоносного ПО и недокументированных бинарных форматов
**Context:** Работает с неизвестными исполняемыми файлами и структурами данных, часто в изолированной, офлайн-среде
**Primary Pain:** Разрозненность hex-редактора, парсера структур и инструментов декодирования требует ручного переноса данных между программами
**Secondary Pain:** Отсутствие истории того, какие именно преобразования были применены к образцу
**Mental Model:** «Я держу в голове состояние пяти открытых программ одновременно»
**DataForge Mental Model:** «Я строю один граф преобразований и вижу все представления данных синхронно»
**Success Metric:** Время от получения образца до первой содержательной гипотезы о его структуре сокращается вдвое

**Name:** The Security Researcher
**Role:** SOC-аналитик и исследователь угроз
**Context:** Анализирует сетевой трафик, логи и артефакты инцидентов под давлением времени
**Primary Pain:** Повторяющиеся ручные шаги декодирования индикаторов компрометации не автоматизированы
**Secondary Pain:** Недоверие к облачным инструментам анализа при работе с чувствительными данными инцидента
**Mental Model:** «Я пишу одноразовый скрипт для каждого нового индикатора»
**DataForge Mental Model:** «Я сохраняю Workflow один раз и применяю его ко всем будущим индикаторам этого типа»
**Success Metric:** Количество одноразовых скриптов, написанных за квартал, стремится к нулю

**Name:** The Digital Forensics Investigator
**Role:** Специалист цифровой форензики
**Context:** Работает с доказательствами, для которых критична неизменность исходных данных и полная прослеживаемость шагов
**Primary Pain:** Действующие инструменты не гарантируют архитектурно неизменность исходных байтов при анализе
**Secondary Pain:** Сравнение двух версий данных (до/после) требует отдельного специализированного инструмента
**Mental Model:** «Я обязан вручную документировать каждый шаг для отчёта»
**DataForge Mental Model:** «История — это свойство данных, а не отдельная задача, которую я могу забыть выполнить»
**Success Metric:** Отчёт о происхождении данных формируется автоматически без ручного восстановления шагов

**Name:** The Data Journalist
**Role:** Журналист, работающий с утечками данных и государственными датасетами
**Context:** Извлекает и проверяет факты из больших неструктурированных или частично структурированных наборов данных
**Primary Pain:** Инструменты анализа данных избыточно технические и не предназначены для документирования источника при подготовке публикации
**Secondary Pain:** Сложность объяснить редактору или соавтору, как именно получен конкретный вывод из сырых данных
**Mental Model:** «Я делаю скриншоты промежуточных шагов на память»
**DataForge Mental Model:** «Я передаю Project целиком, и любой может увидеть путь от сырых данных до вывода»
**Success Metric:** Время подготовки методологического приложения к публикации сокращается

**Name:** The Backend / Platform Architect
**Role:** Инженер, проектирующий системы обработки и обмена данными
**Context:** Прототипирует и верифицирует форматы сообщений, протоколы и цепочки трансформации до их реализации в продакшн-коде
**Primary Pain:** Прототипирование цепочки преобразований требует написания одноразового кода, который выбрасывается после проверки гипотезы
**Secondary Pain:** Нет способа зафиксировать проверенную цепочку как документацию для команды реализации
**Mental Model:** «Я пишу Python-скрипт, чтобы проверить гипотезу о формате»
**DataForge Mental Model:** «Я строю Workflow, экспортирую его как читаемую спецификацию для команды реализации»
**Success Metric:** Экспортированный Workflow принимается командой реализации как достаточная спецификация без дополнительных уточнений

**Name:** The Data / Automation Engineer
**Role:** Инженер, поддерживающий повторяющиеся процессы очистки и трансформации данных
**Context:** Обслуживает множество похожих, но не идентичных источников данных, требующих схожей, но не одинаковой обработки
**Primary Pain:** Каждый новый источник данных требует написания и поддержки отдельного скрипта преобразования
**Secondary Pain:** Изменение общей логики требует правки во множестве отдельных скриптов одновременно
**Mental Model:** «У меня есть папка с двадцатью похожими скриптами, и я боюсь их трогать»
**DataForge Mental Model:** «У меня есть один параметризуемый Template, применяемый к любому новому источнику»
**Success Metric:** Количество независимо поддерживаемых скриптов преобразования сокращается за счёт консолидации в Template

---

## 5. Jobs To Be Done (JTBD)

**JTBD-001: Инспекция и анализ неизвестных данных**
When я получаю файл или поток данных неизвестного формата или происхождения
I want to увидеть его структуру одновременно на нескольких уровнях представления
So I can принять решение о дальнейшем анализе без риска исказить оригинал
Current Solution: комбинация hex-редактора, отдельного парсера и специализированного форензик-инструмента
Pain Points: потеря контекста между инструментами; риск случайной модификации оригинала
DataForge Solution: единый Viewer System с синхронизированными представлениями поверх одного неизменяемого Data Slice

**JTBD-002: Преобразование между форматами**
When у меня есть данные в одном формате или кодировке, а нужны в другой
I want to применить цепочку детерминированных Operation и видеть промежуточный результат каждого шага
So I can получить корректный результат и быть уверенным в его воспроизводимости
Current Solution: набор разрозненных CLI-утилит или онлайн-конвертеров
Pain Points: отсутствие истории шагов; невозможность изменить один шаг без повторения всей цепочки
DataForge Solution: Workflow как граф Operation с полной историей и точечным редактированием любого Node

**JTBD-003: Автоматизация повторяющихся задач**
When я выполняю одну и ту же последовательность действий над разными наборами данных
I want to сохранить последовательность как переиспользуемый артефакт
So I can применять её к новым данным без ручного повторения и исключить ошибки повторения
Current Solution: скрипты, написанные и поддерживаемые вручную вне основного инструмента анализа
Pain Points: скрипты живут отдельно от контекста анализа; недоступны нетехническим коллегам
DataForge Solution: Workflow, сохранённый как Template, применимый к новому Data Slice без написания кода

**JTBD-004: Документирование процесса анализа**
When я завершаю анализ и должен объяснить, как получен результат
I want to иметь автоматически сохранённую историю всех шагов с параметрами
So I can передать процесс коллеге без дополнительной ручной работы по документированию
Current Solution: ручные заметки или скриншоты параллельно с работой в других инструментах
Pain Points: документация расходится с реальным процессом; часто пропускается под давлением сроков
DataForge Solution: History как встроенное свойство данных; Workflow экспортируется как читаемый артефакт

**JTBD-005: Коллаборация над сложными цепочками обработки**
When я работаю над сложным Workflow вместе с коллегой или передаю его другому специалисту
I want to передать полный контекст — данные, шаги, аннотации — одним артефактом
So I can избежать потери контекста и повторного объяснения процесса с нуля
Current Solution: пересылка файлов и скриптов по отдельности с сопроводительным объяснением
Pain Points: части процесса теряются при пересылке; получатель восстанавливает окружение вручную
DataForge Solution: Project как самодостаточный, переносимый Bundle с полным сохранением поведения

**JTBD-006: Создание переиспользуемых инструментов**
When существующих Operation недостаточно для специфической задачи
I want to создать собственную Operation или Viewer и переиспользовать её в будущих Workflow
So I can расширить возможности инструмента без ожидания обновления от команды платформы
Current Solution: форк открытого инструмента или отдельная изолированная утилита
Pain Points: форк требует поддержки всей кодовой базы; утилита не интегрируется в общий процесс анализа
DataForge Solution: Plugin через публичный Plugin SDK, устанавливаемый без модификации Core

**JTBD-007: Проверка целостности и происхождения данных**
When мне нужно подтвердить, что данные не были изменены в процессе анализа
I want to видеть неизменную цепочку происхождения от исходного файла до текущего представления
So I can подтвердить целостность данных перед третьей стороной
Current Solution: ручное хеширование файлов до и после анализа вне основного инструмента
Pain Points: разрыв между инструментом анализа и инструментом проверки целостности
DataForge Solution: Snapshot и History как встроенное свойство Core Engine, проверяемое без выхода из продукта

**JTBD-008: Отладка и верификация выполнения Workflow**
When Workflow даёт неожиданный результат
I want to остановить выполнение на конкретном Node и увидеть данные на каждом Port
So I can найти точную причину без переписывания всего Workflow
Current Solution: временные отладочные выводы в скрипте и повторный полный запуск
Pain Points: повторный запуск всей цепочки ради проверки одного шага
DataForge Solution: Breakpoint и пошаговое выполнение в Workflow Editor с инспекцией Data Slice на любом Edge

---

## 6. Core Product Modules

**Module:** Core Engine
**Purpose:** Детерминированно исполнять Workflow поверх неизменяемой модели данных.
**Responsibility:** Владеет моделью Data Slice, History, Snapshot и Execution Context.
**Key Entities:** Data Slice, History, Snapshot, Execution Context.
**Boundaries:** Не взаимодействует с файловой системой напрямую вне явно предоставленных Data Slice; не содержит UI-логики.
**Lifecycle Stage:** Stable
**Required by Vision:** §4 Core Philosophy, §6 Engineering Principles, Law 1, Law 2.
**Dependencies:** None.
**Dependents:** Workspace Manager, Operations Library, Viewer System, Plugin System, AI Assistant.

**Module:** Workspace Manager
**Purpose:** Управлять жизненным циклом Workspace и Workspace State.
**Responsibility:** Владеет списком открытых Project внутри Workspace и состоянием Session.
**Key Entities:** Workspace, Workspace State, Session.
**Boundaries:** Взаимодействует с файловой системой для разрешения корневой директории; не управляет содержимым Project напрямую.
**Lifecycle Stage:** Stable
**Required by Vision:** Law 5 Offline-first, §18 Platform Vision.
**Dependencies:** Core Engine, Settings & Configuration.
**Dependents:** Project System.

**Module:** Project System
**Purpose:** Управлять жизненным циклом Project как самодостаточного контейнера.
**Responsibility:** Владеет хранением, версионированием и экспортом Project.
**Key Entities:** Project, Snapshot, Artifact, Annotation, Manifest, Bundle.
**Boundaries:** Не исполняет Workflow самостоятельно; делегирует выполнение Core Engine через Workflow Editor.
**Lifecycle Stage:** Stable
**Required by Vision:** Law 8 User owns data, §21 Workflow Vision.
**Dependencies:** Workspace Manager.
**Dependents:** Workflow Editor.

**Module:** Workflow Editor
**Purpose:** Предоставлять визуальное построение, редактирование и отладку Workflow.
**Responsibility:** Владеет представлением Graph, Node, Edge, Port, Breakpoint, Sub-Workflow.
**Key Entities:** Workflow, Node, Edge, Port, Breakpoint, Sub-Workflow, Template.
**Boundaries:** Не реализует сами Operation; вызывает их из Operations Library. Не рендерит содержимое Data Slice напрямую; делегирует Viewer System.
**Lifecycle Stage:** Stable
**Required by Vision:** §11 Workflow Vision (Vision doc §21), §7 Design Philosophy.
**Dependencies:** Project System, Operations Library, Viewer System.
**Dependents:** AI Assistant.

**Module:** Operations Library
**Purpose:** Владеть полным каталогом доступных Operation.
**Responsibility:** Регистрация, поиск и предоставление встроенных и предоставленных Plugin Operation.
**Key Entities:** Operation, Recipe.
**Boundaries:** Не хранит и не отображает Data Slice; получает и возвращает данные через Core Engine.
**Lifecycle Stage:** Stable
**Required by Vision:** §2 Mission, Law 6 Plugin-first.
**Dependencies:** Core Engine, Plugin System.
**Dependents:** Workflow Editor.

**Module:** Viewer System
**Purpose:** Предоставлять все Viewer и Inspector как проекции Data Slice.
**Responsibility:** Владеет представлениями Hex, Text, Image, Structured, Network, Binary Diff.
**Key Entities:** Viewer, Inspector.
**Boundaries:** Не изменяет Data Slice; чисто читающая проекция без собственного состояния данных.
**Lifecycle Stage:** Stable
**Required by Vision:** §2 Mission, §7 Design Philosophy (UI как проекция).
**Dependencies:** Core Engine, Plugin System.
**Dependents:** Workflow Editor, AI Assistant.

**Module:** Plugin System
**Purpose:** Обеспечивать изолированное выполнение Plugin и управление их правами.
**Responsibility:** Владеет Sandbox, моделью Permission, жизненным циклом установки и выполнения Plugin.
**Key Entities:** Plugin, Sandbox, Permission, Manifest.
**Boundaries:** Не определяет содержимое конкретного Plugin; управляет только средой его выполнения и правами.
**Lifecycle Stage:** Experimental
**Required by Vision:** Law 6 Plugin-first, Law 14 Security by default, §20 Plugin Vision.
**Dependencies:** Core Engine.
**Dependents:** Operations Library, Viewer System, Marketplace, AI Assistant.

**Module:** AI Assistant
**Purpose:** Предлагать преобразования и наблюдения на основе анализа Data Slice и Workflow.
**Responsibility:** Владеет генерацией AI Suggestion и их пометкой как AI-происхождения.
**Key Entities:** AI Suggestion.
**Boundaries:** Не изменяет Data Slice и Workflow напрямую; каждое предложение проходит через явное подтверждение пользователя в Workflow Editor.
**Lifecycle Stage:** Experimental
**Required by Vision:** Law 7 AI never changes data silently, §19 AI Vision.
**Dependencies:** Core Engine, Workflow Editor, Viewer System, Plugin System.
**Dependents:** None.

**Module:** Marketplace
**Purpose:** Обеспечивать публикацию, обнаружение и установку Plugin, прошедших аудит.
**Responsibility:** Владеет процессом Security Vision аудита и каталогом опубликованных Plugin.
**Key Entities:** Marketplace listing, Manifest.
**Boundaries:** Не исполняет Plugin; передаёт установленный Plugin в Plugin System.
**Lifecycle Stage:** Experimental
**Required by Vision:** §20 Plugin Vision, §23 Security Vision.
**Dependencies:** Plugin System.
**Dependents:** None.

**Module:** Settings & Configuration
**Purpose:** Хранить конфигурацию Workspace и глобального уровня.
**Responsibility:** Владеет локальным хранилищем настроек по умолчанию.
**Key Entities:** Workspace State (частично).
**Boundaries:** Не хранит данные пользовательских Project; только конфигурацию окружения.
**Lifecycle Stage:** Stable
**Required by Vision:** Law 5 Offline-first, §17 Technical Vision.
**Dependencies:** None.
**Dependents:** Workspace Manager.

---

## 7. Feature Catalog

**Category:** Encoding & Decoding
Feature: Base64 Encode/Decode | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: Byte Array | Output: Byte Array | Reversible: Yes | Deterministic: Yes | JTBD Reference: JTBD-002 | Vision Reference: §2 Mission

Feature: Hex Encode/Decode | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: Byte Array | Output: String | Reversible: Yes | Deterministic: Yes | JTBD Reference: JTBD-002 | Vision Reference: §2 Mission

Feature: URL Encode/Decode | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: String | Output: String | Reversible: Yes | Deterministic: Yes | JTBD Reference: JTBD-002 | Vision Reference: §2 Mission

Feature: Custom Codec Operation | Type: Plugin | Priority: P2 | MoSCoW: Could Have | Input: Byte Array | Output: Byte Array | Reversible: Depends on implementation | Deterministic: Yes | JTBD Reference: JTBD-006 | Vision Reference: Law 6 Plugin-first

**Category:** Hashing & Integrity
Feature: Standard Hash Functions (SHA-family, MD5) | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: Byte Array | Output: HexString | Reversible: No | Deterministic: Yes | JTBD Reference: JTBD-007 | Vision Reference: Law 2

Feature: Provenance Chain Verification | Type: Core | Priority: P1 | MoSCoW: Must Have | Input: Data Slice | Output: Provenance report | Reversible: N/A | Deterministic: Yes | JTBD Reference: JTBD-007 | Vision Reference: Law 1, Law 2

**Category:** Parsing & Structure
Feature: Structured Format Parser (JSON, XML, CSV) | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: Byte Array | Output: Structured Object | Reversible: Yes | Deterministic: Yes | JTBD Reference: JTBD-001 | Vision Reference: §2 Mission

Feature: Custom Binary Structure Definition | Type: Plugin | Priority: P1 | MoSCoW: Should Have | Input: Byte Array | Output: Structured Object | Reversible: Yes | Deterministic: Yes | JTBD Reference: JTBD-006 | Vision Reference: Law 6

**Category:** Viewing & Visualization
Feature: Hex Viewer | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: Data Slice | Output: Visual representation | Reversible: N/A | Deterministic: Yes | JTBD Reference: JTBD-001 | Vision Reference: §2 Mission

Feature: Structured/Tree Viewer | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: Structured Object | Output: Visual representation | Reversible: N/A | Deterministic: Yes | JTBD Reference: JTBD-001 | Vision Reference: §2 Mission

Feature: Binary Diff Viewer | Type: Core | Priority: P1 | MoSCoW: Should Have | Input: Two Data Slice | Output: Visual diff | Reversible: N/A | Deterministic: Yes | JTBD Reference: JTBD-007 | Vision Reference: Law 1

Feature: Network/Packet Viewer | Type: Core | Priority: P1 | MoSCoW: Should Have | Input: Data Slice (capture) | Output: Structured session view | Reversible: N/A | Deterministic: Yes | JTBD Reference: JTBD-001 | Vision Reference: §9 Target Audience

**Category:** Workflow
Feature: Visual Graph Editing | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: N/A | Output: Workflow | Reversible: Yes | Deterministic: Yes | JTBD Reference: JTBD-003 | Vision Reference: §21 Workflow Vision

Feature: Sub-Workflow Nesting | Type: Core | Priority: P1 | MoSCoW: Should Have | Input: Workflow | Output: Node | Reversible: Yes | Deterministic: Yes | JTBD Reference: JTBD-006 | Vision Reference: §24 Extensibility Vision

Feature: Step-by-Step Debugging with Breakpoints | Type: Core | Priority: P1 | MoSCoW: Should Have | Input: Workflow | Output: Data Slice at Port | Reversible: N/A | Deterministic: Yes | JTBD Reference: JTBD-008 | Vision Reference: §7 Design Philosophy

Feature: Workflow Export as Readable Script | Type: Core | Priority: P2 | MoSCoW: Should Have | Input: Workflow | Output: Text document | Reversible: N/A | Deterministic: Yes | JTBD Reference: JTBD-004 | Vision Reference: §21 Workflow Vision

**Category:** Extensibility
Feature: Plugin Sandboxed Execution | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: N/A | Output: N/A | Reversible: N/A | Deterministic: Yes | JTBD Reference: JTBD-006 | Vision Reference: Law 14 Security by default

Feature: Plugin Local Install | Type: Core | Priority: P0 | MoSCoW: Must Have | Input: Plugin Bundle | Output: Registered Plugin | Reversible: Yes | Deterministic: Yes | JTBD Reference: JTBD-006 | Vision Reference: §20 Plugin Vision

Feature: Marketplace Publish & Discover | Type: Core | Priority: P2 | MoSCoW: Should Have | Input: Plugin Bundle | Output: Marketplace Listing | Reversible: Yes | Deterministic: N/A | JTBD Reference: JTBD-006 | Vision Reference: §20 Plugin Vision

**Category:** AI
Feature: AI Suggestion with Explanation | Type: Core | Priority: P2 | MoSCoW: Should Have | Input: Data Slice, Workflow | Output: AI Suggestion | Reversible: N/A | Deterministic: No (marked explicitly) | JTBD Reference: JTBD-003 | Vision Reference: Law 7, §19 AI Vision

Feature: AI Anomaly/Pattern Annotation | Type: Core | Priority: P2 | MoSCoW: Could Have | Input: Data Slice | Output: Annotation (AI-origin) | Reversible: Yes | Deterministic: No (marked explicitly) | JTBD Reference: JTBD-001 | Vision Reference: §19 AI Vision

**Требование выполнено:** каждая Feature помечена Core или Plugin; приоритеты соответствуют секции 15 Definition of MVP.

---

## 8. Dependency Map

Ниже — иерархия сущностей (containment), отдельная от графа зависимостей Module (см. карточки в разделе 6).

```
Workspace
├── Settings & Configuration (cross-cutting, без вложенности)
├── Project
│   ├── Workflow
│   │   ├── Node
│   │   │   └── Operation
│   │   ├── Edge
│   │   └── Sub-Workflow (вложенный Workflow как Node)
│   ├── Artifact
│   ├── Annotation
│   └── Snapshot
├── Viewer
│   └── Inspector
├── Plugin
│   └── Marketplace (каталог поверх множества Plugin)
└── AI Assistant (потребляет Workflow и Viewer, не содержится в Project)
```

Module-уровневый граф зависимостей (см. раздел 6, поле Dependencies/Dependents) образует направленный ациклический граф с корнем Core Engine. Циклических зависимостей нет: Plugin System зависит только от Core Engine; Operations Library и Viewer System зависят от Core Engine и Plugin System, но ни один из этих модулей не является зависимостью Plugin System. Любая потребность в обратной связи (например, Plugin System должен уведомлять Operations Library об установке нового Plugin) реализуется через события, а не через прямой вызов вверх по графу.

---

## 9. Workspace Model

Пользователь может иметь несколько Workspace одновременно; каждый Workspace — независимый корневой контейнер, привязанный к отдельной директории на файловой системе, и не разделяет состояние с другими Workspace, кроме глобальных настроек уровня приложения.

Workspace связан с файловой системой отношением один-к-одному с корневой директорией; всё содержимое Workspace (открытые Project, Workspace State) хранится внутри или рядом с этой директорией.

При открытии Workspace Workspace Manager восстанавливает Workspace State: список ранее открытых Project, расположение панелей, активные Viewer. При закрытии Workspace текущее Workspace State сохраняется атомарно перед завершением.

Настройки уровня Workspace не синхронизируются автоматически между разными Workspace; настройки глобального уровня (управляемые Settings & Configuration) применяются одинаково ко всем Workspace и переопределяются на уровне отдельного Workspace при явном действии пользователя.

Workspace может быть пустым: создание нового Workspace без единого Project — валидное начальное состояние.

---

## 10. Project Model

Project включает Workflow, ссылки на Data Slice (внешние или встроенные), Annotation, Artifact и цепочку Snapshot. Project не включает Workspace-уровневые настройки интерфейса.

Project хранится на диске как Bundle — структурированная директория, содержащая Manifest и сериализованные сущности по отдельности, а не единый непрозрачный файл. Это гарантирует читаемость и совместимость с системами контроля версий кода на уровне отдельных файлов.

Project может ссылаться на внешние файлы по пути и хешу без обязательного встраивания их содержимого внутрь Bundle — это необходимо для работы с данными, объём которых делает встраивание непрактичным.

Project версионируется через цепочку Snapshot: каждый явно зафиксированный Snapshot неизменяем; текущее рабочее состояние — черновик поверх последнего Snapshot до следующей фиксации.

Project можно передать другому пользователю как единый переносимый Bundle; получатель открывает его в любом экземпляре DataForge с полным сохранением поведения Workflow и целостности Provenance.

---

## 11. Workflow Model

Workflow состоит из Node, Edge, Port и, опционально, Annotation, прикреплённых к конкретным Node или диапазонам Edge.

Существуют следующие типы Node:
- **Source Node** — вводит Data Slice в Workflow из Project или внешней ссылки.
- **Transform Node** — инкапсулирует ровно одну Operation с определёнными входными и выходными Port.
- **Branch Node** — направляет поток данных по одному из нескольких Edge на основе детерминированного условия.
- **Merge Node** — объединяет несколько входных потоков в один выходной Port по детерминированному правилу.
- **Sink Node** — фиксирует результат как Artifact внутри Project.
- **Sub-Workflow Node** — инкапсулирует вложенный Workflow как единый Node с собственными внешними Port.

Данные проходят через Workflow по pull-модели: выполнение Sink Node инициирует запрос данных у предшествующих Node, каждый из которых лениво вычисляет и кэширует результат по требованию. Эта модель гарантирует, что вычисляются только фактически необходимые части графа, при этом сохраняя полный детерминизм результата независимо от порядка запроса.

Workflow может содержать Sub-Workflow произвольной глубины вложенности; ограничение по глубине — эксплуатационное, а не архитектурное.

Отладка Workflow выполняется через Breakpoint, устанавливаемый на входном Port любого Node; при достижении Breakpoint выполнение приостанавливается, и пользователь инспектирует Data Slice на этом Port через Viewer System до продолжения выполнения. Пошаговое выполнение продвигает граф на один Node за раз в топологическом порядке, определяемом Graph.

Workflow экспортируется как читаемый, недвусмысленный текстовый документ, описывающий последовательность Node, Operation и их параметров — этот экспорт служит документацией и спецификацией, а не заменяет исполняемое представление Graph внутри Project.

Workflow версионируется как часть Project через цепочку Snapshot; каждое сохранённое изменение Graph создаёт новую неизменяемую версию, доступную для сравнения с предыдущими через Binary Diff Viewer применительно к сериализованному представлению Workflow.

---

## 12. Data Model

**Примитивные типы:** Byte, Integer, Float, String, Boolean, Null.

**Составные типы:** Array (упорядоченная последовательность значений одного Data Type), Object (именованная коллекция пар ключ-значение), Map (коллекция пар произвольный ключ-значение), Set (неупорядоченная коллекция уникальных значений).

**Специализированные типы:** HexString, Base64String, Timestamp, UUID, IPAddress, CIDR, Regex. Каждый специализированный тип — это String или Byte Array с дополнительным ограничением формата, проверяемым при присвоении Data Type конкретному Data Slice.

**Метаданные Data Slice:** Encoding, Compression, MIME Type, Source (путь или Provenance-ссылка на происхождение), History (полная цепочка примененных Operation).

Типы конвертируются друг в друга исключительно через явную Operation с объявленным входным и выходным Data Type; неявная, автоматическая конвертация типов запрещена, поскольку нарушает Law 10 (Explainability over magic).

При несовместимости типов на границе Port Workflow Editor обязан отклонить соединение Edge на этапе построения графа, а не во время выполнения — ошибка типов обнаруживается до запуска, а не после.

Пользователь может определить собственный специализированный Data Type исключительно через Plugin, декларирующий формат валидации и связанные Operation конвертации; ядро не позволяет определение нового Data Type без Plugin.

---

## 13. Product Boundaries

### Inside DataForge:

1. Core Engine и модель неизменяемых Data Slice.
2. Исполнение Workflow как графа Operation.
3. Viewer System (Hex, Text, Structured, Network, Binary Diff) и Inspector.
4. Plugin System — среда исполнения и модель прав Plugin.
5. Project и Workspace модель, включая локальное хранение и версионирование.
6. Settings & Configuration — локальная конфигурация.
7. Клиент Marketplace — обнаружение и установка Plugin.
8. Интеграционная точка AI Assistant — интерфейс предложения и подтверждения, без владения самой AI-моделью.

### Outside DataForge:

1. Управление файлами операционной системы — DataForge не заменяет файловый менеджер. Vision: §18 Platform Vision (ядро остаётся минимальным).
2. Редактирование исходного кода общего назначения — DataForge не является IDE. Vision: Non-Goal (не IDE).
3. Обучение или хостинг собственных базовых AI-моделей — DataForge интегрирует внешних/подключаемых провайдеров, не создаёт их. Vision: §19 AI Vision.
4. Облачная инфраструктура и обязательный серверный бэкенд — Vision: Law 5 Offline-first, Non-Goal (не облачный SaaS).
5. Юридическая сертификация форензик-процесса — DataForge не претендует на статус сертифицированного форензик-инструмента. Vision: Non-Goal (не Forensics Toolkit).
6. Полный дизассемблер или декомпилятор бинарного кода — Vision: Non-Goal (не Reverse Engineering Tool уровня Ghidra/Binary Ninja).
7. Среда разработки программного обеспечения общего назначения — Vision: Non-Goal (не IDE).

---

## 14. Out of Scope

| Item | Reason for Exclusion | Conditions for Inclusion | Related Vision Principle |
|---|---|---|---|
| Cloud Collaboration (real-time) | Desktop-first философия; риск скрытой передачи данных | Появление спроса при сохранении локального-first хранения как источника истины | Law 5 Offline-first |
| Enterprise SSO | Фокус на индивидуальных специалистах, не на организационном развёртывании | Выход в организационный сегмент без нарушения Law 5 и Law 8 | §9 Target Audience |
| Remote Execution Workflow | Риск нарушения детерминизма и верифицируемости результата | Появление криптографически верифицируемой модели удалённого выполнения | §23 Security Vision, Law 2 |
| Telemetry (обязательная) | Нарушает Law 8 и privacy-first подход | Исключительно opt-in, полностью анонимная, с локальным просмотром отправляемых данных | Law 8 User owns data |
| Mobile Client | Desktop-first фокус на профессиональных сценариях с большими объёмами данных | Появление мобильных сценариев инспекции, не требующих полной функциональности Workflow Editor | §17 Technical Vision |
| Общий язык программирования внутри Workflow | Нарушает Law 12 Context over complexity и границы Non-Goal (не IDE) | Не рассматривается; противоречит явному Non-Goal Vision | Non-Goal: не IDE |
| Юридически сертифицированный Forensics-режим | Прямо исключён Non-Goal Vision | Не рассматривается без пересмотра самого Vision | Non-Goal: не Forensics Toolkit |
| Enterprise Edition | Vision не определяет организации как целевую аудиторию | Пересмотр Vision §9 Target Audience | §9 Target Audience |

---

## 15. Definition of MVP

**MVP (Minimal Viable Product):**
Core Engine, Workspace Manager, Project System, Workflow Editor (визуальный граф без Sub-Workflow и без Breakpoint), Operations Library (основной каталог Encoding/Hashing/Parsing), Viewer System (Hex Viewer и Structured/Tree Viewer), Plugin System (Sandbox и локальная установка без Marketplace), Settings & Configuration (локальное хранение).

Критерий готовности: пользователь может открыть Workspace, создать Project, построить Workflow минимум из 20 базовых Operation категорий Encoding, Hashing и Parsing, просмотреть вход и выход в Hex и Structured Viewer, сохранить и заново открыть Project с полным сохранением поведения, установить один сторонний Plugin из локального пакета с принудительно применёнными объявленными правами.

Target: The Reverse Engineer, The Data / Automation Engineer; JTBD-001, JTBD-002, JTBD-003.

**Beta:**
Добавляется: Network Viewer, Binary Diff Viewer, Sub-Workflow, Breakpoint и пошаговая отладка, Marketplace (обзор и установка удалённых Plugin, черновой процесс аудита), первая версия AI Assistant (только предложения, opt-in).

Критерий готовности: пользователь может остановить выполнение Workflow на произвольном Node, увидеть Data Slice на входном и выходном Port, установить Plugin из Marketplace с прохождением автоматического аудита, получить и явно подтвердить или отклонить одно AI Suggestion.

Target: The Security Researcher, The Digital Forensics Investigator; JTBD-001, JTBD-007, JTBD-008.

**V1 Production:**
Добавляется: полный процесс публикации в Marketplace с ручным и автоматическим аудитом, AI Assistant с подтверждением применения по всей поверхности Operation, экспорт Workflow как читаемого документа, паритет функциональности на всех поддерживаемых операционных системах, базовый проход доступности (клавиатурная навигация), локализация интерфейса.

Критерий готовности: сторонний разработчик может опубликовать Plugin в Marketplace и пройти аудит без участия команды платформы вручную на каждом шаге; экспортированный Workflow принимается как документация без дополнительных уточнений.

Target: The Data Journalist, The Backend / Platform Architect; JTBD-004, JTBD-005, JTBD-006.

**V2+:**
Векторы развития: новые категории Plugin (пользовательские Viewer, пользовательские типы Node), Macro Recorder для записи действий интерфейса, расширение реестра Data Type через Plugin без изменения Core, исследование условий для Cloud Collaboration при сохранении Law 5.

**Editions:**

Community Edition: полный локальный функционал Core Engine, Workspace Manager, Project System, Workflow Editor, Operations Library, Viewer System, Plugin System, Settings & Configuration; без ограничений объёма данных или сложности Workflow.

Professional Edition: добавляет приоритетный доступ к аудиту Marketplace для публикующих Plugin-разработчиков и официальную поддержку поверх Community Edition; не ограничивает и не расширяет базовые гарантии Core относительно локальности данных.

Enterprise Edition: не планируется на текущем горизонте. Vision §9 Target Audience определяет целевую аудиторию как индивидуальных специалистов, а не организации; пересмотр требует изменения Vision.

---

## 16. Product Lifecycle

| Stage | Definition | User Expectation | Support Level |
|---|---|---|---|
| Draft | Внутренняя разработка, невидима пользователю | Не доступно | None |
| Experimental | Доступно для тестирования, поведение может измениться | Возможны ломающие изменения без предварительного уведомления | Best effort |
| Stable | Полноценная поддержка, обратная совместимость публичных контрактов | Стабильное поведение и API | Full support |
| Deprecated | Будет удалено в следующей мажорной версии | Обязателен документированный миграционный путь | Critical fixes only |
| Removed | Удалено из продукта | Не доступно | None |

Ни один модуль не переходит из Experimental в Stable без прохождения критерия готовности соответствующей стадии из раздела 15 Definition of MVP. Текущие стадии модулей зафиксированы в карточках раздела 6.

---

## 17. Functional Requirements

**FR-001: Детерминированное выполнение Workflow**
Description: Core Engine обязан гарантировать идентичный результат выполнения Workflow при идентичном входном Data Slice и Execution Context независимо от количества повторных запусков и от машины выполнения.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: None
Traces to JTBD: JTBD-008
Traces to Module: Core Engine
Traces to Vision Principle: §6 Engineering Principles (детерминизм)

**FR-002: Иммутабельное версионирование данных**
Description: Каждая Operation обязана создавать новую версию Data Slice, не изменяя предыдущую версию; предыдущая версия остаётся доступной через History.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: None
Traces to JTBD: JTBD-007
Traces to Module: Core Engine
Traces to Vision Principle: Law 1 Data is immutable

**FR-003: История операций как первоклассная сущность**
Description: Полная последовательность применённых Operation обязана сохраняться автоматически без явного действия пользователя и быть доступной для просмотра в любой момент.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: FR-002
Traces to JTBD: JTBD-004
Traces to Module: Core Engine
Traces to Vision Principle: Law 15 Documentation is part of the product

**FR-004: Множественные одновременные Workspace**
Description: Пользователь обязан иметь возможность открыть более одного Workspace одновременно, каждый в независимом состоянии.
Priority: P1 (V1) | MoSCoW: Should Have
Depends On: None
Traces to JTBD: JTBD-003
Traces to Module: Workspace Manager
Traces to Vision Principle: §18 Platform Vision

**FR-005: Восстановление сессии Workspace**
Description: При повторном открытии Workspace Manager обязан восстановить последнее сохранённое Workspace State без участия пользователя.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: None
Traces to JTBD: JTBD-008
Traces to Module: Workspace Manager
Traces to Vision Principle: §6 Engineering Principles (воспроизводимость состояния)

**FR-006: Project как самодостаточный контейнер**
Description: Project обязан включать Workflow, ссылки на Data Slice, Annotation и Artifact в едином переносимом Bundle.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: None
Traces to JTBD: JTBD-005
Traces to Module: Project System
Traces to Vision Principle: §21 Workflow Vision

**FR-007: Экспорт и импорт Project в открытом формате**
Description: Project обязан экспортироваться и импортироваться в документированном, читаемом без DataForge формате.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: FR-006
Traces to JTBD: JTBD-005
Traces to Module: Project System
Traces to Vision Principle: Law 8 User always owns data

**FR-008: Снапшоты и версионирование Project**
Description: Явное сохранение Project обязано создавать неизменяемый Snapshot, доступный для сравнения с предыдущими версиями.
Priority: P1 (V1) | MoSCoW: Must Have
Depends On: FR-002
Traces to JTBD: JTBD-007
Traces to Module: Project System
Traces to Vision Principle: Law 1, Law 2

**FR-009: Визуальное построение графа Workflow**
Description: Пользователь обязан иметь возможность создавать, соединять и удалять Node и Edge через визуальный интерфейс без написания кода.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: None
Traces to JTBD: JTBD-003
Traces to Module: Workflow Editor
Traces to Vision Principle: §21 Workflow Vision

**FR-010: Вложенные Sub-Workflow**
Description: Workflow обязан поддерживать инкапсуляцию другого Workflow как единого Node с собственными внешними Port.
Priority: P1 (Beta) | MoSCoW: Should Have
Depends On: FR-009
Traces to JTBD: JTBD-006
Traces to Module: Workflow Editor
Traces to Vision Principle: §24 Extensibility Vision

**FR-011: Пошаговое выполнение и точки останова**
Description: Пользователь обязан иметь возможность установить Breakpoint на входном Port любого Node и инспектировать Data Slice на этой точке до продолжения выполнения.
Priority: P1 (Beta) | MoSCoW: Should Have
Depends On: FR-001, FR-009
Traces to JTBD: JTBD-008
Traces to Module: Workflow Editor
Traces to Vision Principle: §7 Design Philosophy (Explainability)

**FR-012: Экспорт Workflow как читаемого документа**
Description: Workflow обязан экспортироваться в виде текстового документа, однозначно описывающего последовательность Node, Operation и параметров.
Priority: P2 (V1) | MoSCoW: Should Have
Depends On: FR-009
Traces to JTBD: JTBD-004
Traces to Module: Workflow Editor
Traces to Vision Principle: §21 Workflow Vision

**FR-013: Базовый каталог Operation**
Description: Operations Library обязана предоставлять встроенный каталог Operation категорий Encoding, Hashing и Parsing, достаточный для покрытия JTBD-002.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: None
Traces to JTBD: JTBD-002
Traces to Module: Operations Library
Traces to Vision Principle: §2 Mission

**FR-014: Поиск и обнаружение Operation**
Description: Пользователь обязан иметь возможность находить нужную Operation по названию, категории или Data Type входа/выхода.
Priority: P1 (Beta) | MoSCoW: Should Have
Depends On: FR-013
Traces to JTBD: JTBD-003
Traces to Module: Operations Library
Traces to Vision Principle: §8 UX Philosophy

**FR-015: Определение пользовательской Operation через Plugin**
Description: Plugin обязан иметь возможность зарегистрировать новую Operation в Operations Library без модификации Core.
Priority: P1 (Beta) | MoSCoW: Should Have
Depends On: FR-013
Traces to JTBD: JTBD-006
Traces to Module: Operations Library
Traces to Vision Principle: Law 6 Plugin-first

**FR-016: Hex Viewer со структурным наложением**
Description: Viewer System обязана предоставлять представление Data Slice в виде байтов с возможностью наложения границ разобранных полей.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: None
Traces to JTBD: JTBD-001
Traces to Module: Viewer System
Traces to Vision Principle: §2 Mission

**FR-017: Структурный/древовидный Viewer**
Description: Viewer System обязана предоставлять древовидное представление разобранных структурированных данных.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: FR-013
Traces to JTBD: JTBD-001
Traces to Module: Viewer System
Traces to Vision Principle: §2 Mission

**FR-018: Binary Diff Viewer**
Description: Viewer System обязана предоставлять визуальное сравнение двух версий Data Slice на уровне байтов.
Priority: P1 (Beta) | MoSCoW: Should Have
Depends On: FR-002
Traces to JTBD: JTBD-007
Traces to Module: Viewer System
Traces to Vision Principle: Law 1 Data is immutable

**FR-019: Network/Packet Viewer**
Description: Viewer System обязана предоставлять структурированное представление сетевого захвата данных, сгруппированное по сессиям.
Priority: P1 (Beta) | MoSCoW: Should Have
Depends On: FR-013
Traces to JTBD: JTBD-001
Traces to Module: Viewer System
Traces to Vision Principle: §9 Target Audience

**FR-020: Изолированное выполнение Plugin**
Description: Plugin System обязана выполнять каждый Plugin в изолированной среде с доступом только к явно объявленным и предоставленным Permission.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: None
Traces to JTBD: JTBD-006
Traces to Module: Plugin System
Traces to Vision Principle: Law 14 Security by default

**FR-021: Жизненный цикл установки Plugin**
Description: Пользователь обязан иметь возможность устанавливать, включать, отключать и удалять Plugin без перезапуска Core Engine.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: FR-020
Traces to JTBD: JTBD-006
Traces to Module: Plugin System
Traces to Vision Principle: §20 Plugin Vision

**FR-022: AI-предложение с обязательным подтверждением**
Description: Любое предложение AI Assistant обязано сопровождаться объяснением и не применяться к Workflow или Data Slice без явного действия подтверждения пользователем.
Priority: P2 (Beta) | MoSCoW: Should Have
Depends On: FR-001
Traces to JTBD: JTBD-003
Traces to Module: AI Assistant
Traces to Vision Principle: Law 7 AI never changes data silently

**FR-023: AI-обнаружение аномалий с пометкой происхождения**
Description: Аннотация, созданная на основе вывода AI Assistant, обязана быть визуально и структурно помечена как AI-происхождения, отличимо от Annotation, созданной пользователем.
Priority: P2 (Beta) | MoSCoW: Could Have
Depends On: FR-022
Traces to JTBD: JTBD-001
Traces to Module: AI Assistant
Traces to Vision Principle: §19 AI Vision

**FR-024: Публикация и обнаружение Plugin в Marketplace**
Description: Разработчик Plugin обязан иметь возможность опубликовать Plugin, а пользователь — обнаружить и установить его через единый каталог.
Priority: P2 (V1) | MoSCoW: Should Have
Depends On: FR-021
Traces to JTBD: JTBD-006
Traces to Module: Marketplace
Traces to Vision Principle: §20 Plugin Vision

**FR-025: Аудит безопасности перед публикацией**
Description: Ни один Plugin не обязан становиться доступным для установки через Marketplace без прохождения автоматического и, для определённых категорий Permission, ручного аудита безопасности.
Priority: P2 (V1) | MoSCoW: Must Have
Depends On: FR-024
Traces to JTBD: JTBD-007
Traces to Module: Marketplace
Traces to Vision Principle: §23 Security Vision

**FR-026: Локальное хранение конфигурации по умолчанию**
Description: Settings & Configuration обязана хранить все настройки локально по умолчанию без обязательной синхронизации с внешним сервером.
Priority: P0 (MVP) | MoSCoW: Must Have
Depends On: None
Traces to JTBD: JTBD-003
Traces to Module: Settings & Configuration
Traces to Vision Principle: Law 5 Offline-first

**FR-027: Разграничение настроек Workspace и глобального уровня**
Description: Настройка обязана иметь чётко определённую область действия — глобальную или уровня конкретного Workspace, — и не должна неявно применяться на другом уровне.
Priority: P1 (V1) | MoSCoW: Should Have
Depends On: FR-026
Traces to JTBD: JTBD-003
Traces to Module: Settings & Configuration
Traces to Vision Principle: §17 Technical Vision

---

## 18. Traceability Matrix

| FR-ID | JTBD | Module | Persona | Vision Principle | Priority |
|---|---|---|---|---|---|
| FR-001 | JTBD-008 | Core Engine | The Backend / Platform Architect | §6 Engineering Principles | P0 |
| FR-002 | JTBD-007 | Core Engine | The Digital Forensics Investigator | Law 1 | P0 |
| FR-003 | JTBD-004 | Core Engine | The Data Journalist | Law 15 | P0 |
| FR-004 | JTBD-003 | Workspace Manager | The Backend / Platform Architect | §18 Platform Vision | P1 |
| FR-005 | JTBD-008 | Workspace Manager | The Data / Automation Engineer | §6 Engineering Principles | P0 |
| FR-006 | JTBD-005 | Project System | The Data Journalist | §21 Workflow Vision | P0 |
| FR-007 | JTBD-005 | Project System | The Data Journalist | Law 8 | P0 |
| FR-008 | JTBD-007 | Project System | The Digital Forensics Investigator | Law 1, Law 2 | P1 |
| FR-009 | JTBD-003 | Workflow Editor | The Backend / Platform Architect | §21 Workflow Vision | P0 |
| FR-010 | JTBD-006 | Workflow Editor | The Backend / Platform Architect | §24 Extensibility Vision | P1 |
| FR-011 | JTBD-008 | Workflow Editor | The Reverse Engineer | §7 Design Philosophy | P1 |
| FR-012 | JTBD-004 | Workflow Editor | The Data Journalist | §21 Workflow Vision | P2 |
| FR-013 | JTBD-002 | Operations Library | The Reverse Engineer | §2 Mission | P0 |
| FR-014 | JTBD-003 | Operations Library | The Security Researcher | §8 UX Philosophy | P1 |
| FR-015 | JTBD-006 | Operations Library | The Backend / Platform Architect | Law 6 | P1 |
| FR-016 | JTBD-001 | Viewer System | The Reverse Engineer | §2 Mission | P0 |
| FR-017 | JTBD-001 | Viewer System | The Data Journalist | §2 Mission | P0 |
| FR-018 | JTBD-007 | Viewer System | The Digital Forensics Investigator | Law 1 | P1 |
| FR-019 | JTBD-001 | Viewer System | The Security Researcher | §9 Target Audience | P1 |
| FR-020 | JTBD-006 | Plugin System | The Security Researcher | Law 14 | P0 |
| FR-021 | JTBD-006 | Plugin System | The Data / Automation Engineer | §20 Plugin Vision | P0 |
| FR-022 | JTBD-003 | AI Assistant | The Security Researcher | Law 7 | P2 |
| FR-023 | JTBD-001 | AI Assistant | The Security Researcher | §19 AI Vision | P2 |
| FR-024 | JTBD-006 | Marketplace | The Backend / Platform Architect | §20 Plugin Vision | P2 |
| FR-025 | JTBD-007 | Marketplace | The Digital Forensics Investigator | §23 Security Vision | P2 |
| FR-026 | JTBD-003 | Settings & Configuration | The Data / Automation Engineer | Law 5 | P0 |
| FR-027 | JTBD-003 | Settings & Configuration | The Backend / Platform Architect | §17 Technical Vision | P1 |

**Проверка полноты покрытия:**
Каждый JTBD (001–008) покрыт минимум одним FR. Каждый Core Module (раздел 6) покрыт минимум двумя FR. Каждая Persona (раздел 4) покрыта минимум одним FR как основная. Пустых ячеек нет.

---

## 19. Non-Functional Requirements

| ID | Category | Requirement | Metric | Priority |
|---|---|---|---|---|
| NFR-001 | Performance | Латентность выполнения одной Operation над данными типового объёма | < 50ms на операцию | P0 |
| NFR-002 | Performance | Отзывчивость интерфейса при выполнении Workflow | Ни одна операция не блокирует основной поток интерфейса дольше 16ms | P0 |
| NFR-003 | Security | Доступ Plugin к файловой системе и сети | Default-deny; доступ только по явно предоставленному Permission | P0 |
| NFR-004 | Security | Криптографические и хеш-операции | Используются только проверенные библиотеки; собственная реализация криптографии запрещена | P1 |
| NFR-005 | Reliability | Восстановление Workspace State после сбоя | Отсутствие потери данных при аварийном завершении | P0 |
| NFR-006 | Reliability | Детерминизм выполнения Operation | 100% совпадение результата с эталоном в Golden-Output Test | P0 |
| NFR-007 | Extensibility | Стабильность Plugin SDK | Ломающее изменение допустимо только с мажорной версией и документированным путём миграции | P1 |
| NFR-008 | Cross-Platform | Функциональный паритет Core между поддерживаемыми операционными системами | Идентичный набор Core-функций на Windows, macOS, Linux | P1 |
| NFR-009 | Accessibility | Клавиатурная доступность Workflow Editor | Все основные действия построения графа доступны без мыши | P2 |
| NFR-010 | Maintainability | Соблюдение границ Module | Автоматизированная проверка архитектурных границ в CI обнаруживает нарушение до слияния изменения | P0 |
| NFR-011 | Localization | Локализация интерфейса | 100% пользовательских строк вынесены во внешние ресурсы перевода | P2 |

---

## 20. Product Risks (Risk Register)

| Risk ID | Module/Area | Risk Description | Probability | Impact | Mitigation Strategy | Residual Risk |
|---|---|---|---|---|---|---|
| RISK-001 | Core Engine | Недетерминированное поведение проникает через зависимость от состояния ОС или времени выполнения | M | H | Golden-Output Test для каждой Operation; запрет на источники энтропии без явного объявления | L |
| RISK-002 | Workspace Manager | Повреждение Workspace State при аварийном завершении процесса | M | M | Атомарная запись состояния через журнал упреждающей записи | L |
| RISK-003 | Project System | Закрытый или недокументированный формат Project создаёт vendor lock-in | L | H | Открытый, документированный формат Bundle; обязательный экспорт по Law 8 | L |
| RISK-004 | Workflow Editor | Неконтролируемая сложность графа снижает удобство использования и производительность | H | M | Инкапсуляция через Sub-Workflow, ленивое вычисление, визуальный бюджет сложности интерфейса | M |
| RISK-005 | Operations Library | Дублирующиеся или расходящиеся реализации одной Operation | M | M | Единый канонический реестр Operation; сертификационные тесты перед регистрацией | L |
| RISK-006 | Viewer System | Viewer отображает устаревшее или некорректное представление данных | L | H | Viewer как чистая проекция без собственного состояния; принудительная синхронизация с Core Engine | L |
| RISK-007 | Plugin System | Вредоносный Plugin получает эскалацию привилегий за пределы объявленных Permission | M | H | Изолированный Sandbox, модель прав на основе явных возможностей, аудит перед публикацией | L |
| RISK-008 | AI Assistant | AI-интерпретация данных представлена как достоверный факт без пометки происхождения | H | M | Обязательная маркировка AI Suggestion, отображение исходных данных рядом с выводом, явное подтверждение перед применением | M |
| RISK-009 | Marketplace | Риск цепочки поставок через непроверенное обновление ранее аудированного Plugin | M | H | Версионированная установка, повторный аудит при обновлении, криптографическая подпись пакетов | L |
| RISK-010 | Settings & Configuration | Будущий участник разработки внедряет облачную синхронизацию по умолчанию, нарушая Law 5 | L | H | Архитектурный гейт: любая сетевая функциональность требует явного opt-in флага, проверяемого автоматизированным тестом на этапе сборки | L |
| RISK-011 | Cross-cutting | Несогласованная интерпретация продуктовых терминов командой из 500 инженеров | H | H | Обязательное использование Glossary (раздел 0) и Traceability Matrix (раздел 18) при code review | M |
| RISK-012 | Cross-cutting | Возникновение циклической зависимости между Module в процессе разработки | M | H | Автоматизированная проверка Dependency Map (раздел 8) в CI, блокирующая слияние при обнаружении цикла | L |

---

## 21. Product Constraints

**CONSTRAINT-001:** Ни одна пользовательская Operation не может блокировать основной поток интерфейса дольше чем на 16ms.
Rationale: порог восприятия отзывчивости интерфейса при частоте обновления 60 кадров в секунду.
Vision Reference: §22 Performance Vision, Law 13 Performance is a feature.

**CONSTRAINT-002:** Plugin никогда не имеет доступа к файловой системе или сети без явного, отдельного разрешения пользователя на каждое объявленное право.
Rationale: минимизация поверхности атаки через Plugin.
Vision Reference: §23 Security Vision, Law 14 Security by default.

**CONSTRAINT-003:** Все данные пользователя локальны по умолчанию; любая облачная синхронизация — исключительно opt-in.
Rationale: сохранение полной функциональности без сети и защита конфиденциальности данных.
Vision Reference: Law 5 Offline-first.

**CONSTRAINT-004:** Ни одна Operation не изменяет исходный буфер данных на месте; каждая Operation создаёт новую неизменяемую версию.
Rationale: воспроизводимость, возможность отмены, параллельный анализ одних и тех же исходных данных.
Vision Reference: Law 1 Data is immutable.

**CONSTRAINT-005:** Core Engine не имеет ни одной зависимости времени компиляции или времени выполнения от конкретного Plugin.
Rationale: сохранение стабильности и переносимости ядра независимо от состояния экосистемы расширений.
Vision Reference: §18 Platform Vision, Assumption 6.

**CONSTRAINT-006:** Каждый формат экспорта Workflow и Project документирован и читаем без использования самого DataForge.
Rationale: предотвращение vendor lock-in, гарантия долговременной доступности данных пользователя.
Vision Reference: Law 8 User always owns data.

**CONSTRAINT-007:** Вывод AI Assistant никогда не применяется к модели данных без явного, отдельного действия подтверждения пользователем.
Rationale: сохранение полного контроля пользователя над собственными данными.
Vision Reference: Law 7 AI never changes data silently.

---

## 22. Product Rules

**RULE-001:** Если Operation технически может быть обратимой, она обязана быть обратимой.
Applies to: Operations Library.
Rationale: Law 4 Every operation is reversible whenever technically possible.

**RULE-002:** Пользователь обязан иметь возможность просмотреть исходные, неизменённые данные в любой точке Workflow.
Applies to: Viewer System, Core Engine.
Rationale: Law 1 Data is immutable, Law 10 Explainability over magic.

**RULE-003:** Ни одна Operation не отбрасывает данные молча.
Applies to: Core Engine, Operations Library.
Rationale: Law 9 Zero hidden state, Law 3 Every workflow is inspectable.

**RULE-004:** Каждый Plugin обязан декларировать требуемые Permission до установки; использование недекларированной возможности отклоняется во время выполнения.
Applies to: Plugin System.
Rationale: Law 14 Security by default.

**RULE-005:** Workflow всегда может быть сериализован в текстовое, сравнимое построчно представление.
Applies to: Workflow Editor, Project System.
Rationale: §21 Workflow Vision.

**RULE-006:** Ни один Plugin не публикуется в Marketplace без прохождения автоматического и, для чувствительных категорий Permission, ручного аудита безопасности.
Applies to: Marketplace.
Rationale: §23 Security Vision.

---

## 23. User Experience Rules

**UX-001:** Каждое пользовательское действие обязано давать визуальную обратную связь быстрее чем за 100ms.
Applies to: все интерактивные поверхности интерфейса.
Rationale: Law 13 Performance is a feature; доверие пользователя формируется отзывчивостью.

**UX-002:** Любое обратимое действие обязано предоставлять явную возможность Undo в том же контексте взаимодействия, где действие было выполнено.
Applies to: Workflow Editor, Viewer System.
Rationale: Law 4 Every operation is reversible whenever technically possible.

**UX-003:** Предложение AI Assistant визуально отличимо от контента, созданного пользователем или детерминированной Operation, в любой момент отображения.
Applies to: AI Assistant, Workflow Editor.
Rationale: Law 7 AI never changes data silently, §19 AI Vision.

**UX-004:** Интерфейс никогда не скрывает факт выполнения фоновой операции; длительные операции отображают прогресс и допускают отмену.
Applies to: Core Engine, Workflow Editor.
Rationale: Law 9 Zero hidden state, §22 Performance Vision.

**UX-005:** Состояние ошибки объясняется в терминах данных и Workflow пользователя, а не только внутренним кодом ошибки.
Applies to: все модули, взаимодействующие с пользователем напрямую.
Rationale: Law 10 Explainability over magic.

---

## 24. Future Expansion

Модули, ожидаемые в V2/V3: расширенный реестр пользовательских Node-типов через Plugin (без изменения Workflow Editor как Core Module), Macro Recorder как отдельный модуль записи и воспроизведения действий интерфейса, модуль верифицируемого удалённого выполнения (при выполнении условий из раздела 14 Out of Scope).

Ожидаемые категории Plugin: пользовательские Operation для нишевых форматов и протоколов, пользовательские Viewer для специализированных визуализаций, пользовательские Data Type для доменных структур, парсеры для новых бинарных и текстовых форматов, интеграции с внешними AI-провайдерами через единый интерфейс AI Assistant.

Продукт адаптируется к новым форматам данных через расширение реестра Data Type и Operation исключительно средствами Plugin System — Core Engine не требует изменения при появлении нового формата.

Спроектировано с запасом на расширение уже сейчас: реестр Data Type (раздел 12) принимает регистрацию новых типов от Plugin без модификации Core Engine; система Port в Workflow Editor не ограничена фиксированным перечнем типов; Viewer System регистрирует новые Viewer через тот же механизм расширения, что и Operations Library регистрирует новые Operation, — оба используют единый интерфейс расширения Plugin System (раздел 6), что предотвращает дублирование логики регистрации (запрещённый анти-паттерн Vision, Приложение B, пункт 8).

---

## 25. Document Invariants

Любое будущее изменение этого документа обязано сохранять следующие инварианты. Изменение, нарушающее хотя бы один инвариант, отклоняется — пересматривается содержимое, а не инвариант.

INVARIANT-001: Все пользовательские данные остаются локальными по умолчанию.
INVARIANT-002: Workflow всегда является первоклассной сущностью.
INVARIANT-003: Core остаётся минимальным — только то, что необходимо для покрытия JTBD уровня MVP.
INVARIANT-004: Plugin остаются расширяемыми — любой разработчик может создать Plugin без модификации Core.
INVARIANT-005: AI никогда не изменяет данные пользователя молча.
INVARIANT-006: Все Operation остаются детерминированными.
INVARIANT-007: Все изменения данных обратимы, если это технически возможно.
INVARIANT-008: Каждый Functional Requirement обязан иметь трассируемость к JTBD, Module и Vision Principle.
INVARIANT-009: Ни одно положение этого документа не противоречит `00_VISION.md`.
INVARIANT-010: Любое исключение из Out of Scope (раздел 14) требует пересмотра Definition of MVP (раздел 15) и Traceability Matrix (раздел 18).
INVARIANT-011: Каждый термин, используемый в этом документе, определён в Glossary (раздел 0); неопределённый термин — дефект документа.
INVARIANT-012: Граф зависимостей Module (раздел 8) не содержит циклов; любая видимая потребность в обратной связи разрешается через события, а не через прямую циклическую зависимость.

---

# OUTPUT QUALITY GATES — Проверка

1. **Полнота глоссария:** Все термины из обязательного списка и все дополнительные термины, использованные в тексте, определены в разделе 0. ✅
2. **Полнота трассируемости:** Каждый FR-001…FR-027 содержит JTBD, Module и Vision Principle; Traceability Matrix (раздел 18) не содержит пустых ячеек. ✅
3. **Полнота покрытия JTBD:** JTBD-001…JTBD-008 покрыты минимум одним FR каждый (см. раздел 18). ✅
4. **Полнота покрытия персон:** Все шесть Persona раздела 4 покрыты минимум одним FR, решающим Primary Pain (см. раздел 18). ✅
5. **Непротиворечивость:** Ни одно утверждение не противоречит `00_VISION.md` или разделу 25 Document Invariants. ✅
6. **Однозначность:** Формулировки используют «обязан»/«не должен»; сослагательное наклонение исключено. ✅
7. **Действенность:** Product Manager может определить скоуп фичи через разделы 7, 14, 15 без дополнительных обсуждений. ✅
8. **Проверяемость:** Каждый FR и NFR сформулирован с объективно проверяемым критерием. ✅
9. **Полнота рисков:** Каждый Core Module раздела 6 имеет минимум один риск в разделе 20. ✅
10. **Отсутствие циклических зависимостей:** Dependency Map раздела 8 ациклична; см. также INVARIANT-012. ✅
11. **Инварианты сохранены:** Содержимое разделов 0–24 не нарушает ни один инвариант раздела 25. ✅

Документ готов.
