<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · **Русский** · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Русский: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

<img src="../../.github/assets/pacwiz.png" align="right" height="200" alt="The pacwiz mark: Hermes Trismegistus, engraved, raising a neural network" />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/wordmark-dark.png">
  <img src="../../.github/assets/wordmark-light.png" alt="pacwiz" width="360">
</picture>

[![CI](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml)
[![Platforms](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml)
[![CodeQL](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-b7410e)](../../core/Cargo.toml)
[![Docs](https://img.shields.io/badge/docs-pacwiz.crimlab.dev-d7261e)](https://pacwiz.crimlab.dev)
[![Licence: Apache-2.0 OR BSD-3-Clause OR MIT](https://img.shields.io/badge/licence-Apache--2.0%20OR%20BSD--3--Clause%20OR%20MIT-brightgreen)](../../README.md#licence)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

pacwiz устанавливает и обновляет пакеты для семи языков, отслеживает копии ваших git‑репозиториев и, если вы предоставите ему модель, отвечает на исследовательские вопросы, выполняя код в песочнице.

Менеджер пакетов работает самостоятельно, без ИИ. С моделью вы также можете задавать ему простые запросы: установить эти пакеты, что устарело, обновить эти менеджеры.

## Расширение репозитория и что pacwiz делает с этим

Кодирующие агенты свободно клонируют, копируют и добавляют worktree, и один и тот же проект оказывается во многих папках и на нескольких машинах. На ноутбуке, где разрабатывается pacwiz, `pacwiz repos` найдено, 2026-12-09:

| | |
|---|---|
| проекты | 49 |
| копий их (клоны, скопированные папки, worktree) | 258 |
| worktree | 151 |
| наибольшее количество копий одного проекта | 60 |
| копии, содержащие коммиты, которые никогда не были отправлены | 104 |
| копии, отстающие от удалённого | 128 |
| запасные копии, в которых нет того, чего не хватает основной | 83 |

Работа, выполненная в отстающей копии, может отменить при push уже существующую работу на GitHub; работа, оставленная в запасной копии, легко теряется. pacwiz держит это под контролем:

- `pacwiz repos` группирует каждую копию по её первому коммиту, назначает главную и указывает для каждой, является ли она текущей, отстающей, содержит непушенные коммиты или изменённые файлы, либо является запасной.
- `pacwiz repos check --push` завершает работу с кодом 1 в копии, из которой рискованно выполнять push, а `pacwiz repos guard` устанавливает эту проверку как pre‑push hook; `pacwiz repos check hook` делает то же самое для хука Claude Code, поэтому агент останавливается до того, как выполнит push из устаревшей копии.
- `pacwiz repos sync --apply` быстро перематывает главные копии вперёд; `pacwiz repos tidy --apply` перемещает запасные копии в чердак и никогда их не удаляет.
- `pacwiz repos --on laptop,server` делает то же самое между машинами через ssh.
- Модель использует его как инструмент `repos` и вызывает его перед коммитом или push, когда не уверена, какая папка является настоящим репозиторием.

## Применения

- **Настройте проект сразу на нескольких языках.** `pacwiz add fixest pypi:polars npm:typescript` устанавливает каждый пакет там, где его язык ожидает, вместе с зависимостями.  
- **Поддерживайте всю машину в актуальном состоянии.** `pacwiz up` запрашивает у 24 известных ему менеджеров пакетов, какие пакеты устарели (Homebrew, apt, apk, npm, uv, cargo, R, winget и Scoop среди них), и проверяет git‑клоны и установки с GitHub, которые не отслеживает ни один менеджер. `pacwiz up --apply` обновляет их.  
- **Прекратите работу в неправильной копии репозитория.** При наличии того же проекта, клонированного в нескольких местах, `pacwiz repos` указывает, какая копия актуальна, а какие отстают или содержат непушенные изменения. `pacwiz repos guard` добавляет проверку, которая останавливает push из устаревшей копии. `pacwiz repos --on laptop,server` сравнивает копии на нескольких машинах через ssh и сообщает, какая машина имеет самую новую.  
- **Проверьте статистическое утверждение реальным кодом.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` заставляет модель выполнить оба и ответить с числами и кодом, который их сгенерировал. Каждый шаг сохраняется, а `pacwiz replay` запускает его снова после обновления пакета, чтобы показать, что изменилось.  
- **Передайте рецензенту окружение, а не только ответ.** `pacwiz export LAB` записывает, какие шаги вопроса были загружены, с точными версиями (`renv.lock`, `requirements.txt`, `package.json`), сами шаги, `run.sh` и Dockerfile, чтобы результат можно было восстановить и запустить заново без pacwiz.  
- **Анализируйте файл данных, не передавая свою машину модели.** `pacwiz aye --data survey.csv "..."` запускает код модели в песочнице: он пишет только в свою лабораторию, не может читать ваши учётные данные и не обращается к сайтам, которые вы не разрешили.  
- **Проверьте название перед публикацией.** `pacwiz name mylib` запрашивает сразу 33 реестра и дистрибутива (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub и др.) и сообщает, где имя уже занято, а где свободно. Реестр, который не отвечает, отмечается как такой, а не как свободный.  
- **Чтение любой базы данных.** `pacwiz db TARGET` перечисляет, описывает и делает запросы к SQLite, PostgreSQL, MySQL и MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, файлам Parquet/CSV/JSON и ArcticDB, каждый через свой драйвер, только для чтения, в песочнице; модель получает те же результаты, что и инструмент db. DuckDB используется вместо PostgreSQL и MySQL, если их драйвер не устанавливается.  
- **Используйте его из вашего редактора.** `pacwiz editor install nvim` добавляет в Neovim команды :Pacwiz (запрос с выбором), :PacwizRun (буфер в изолированной лаборатории) и отчёты; `pacwiz editor install obsidian VAULT` позволяет заметке Obsidian запрашивать pacwiz и выполнять её блоки кода, ответы сохраняются в заметке.  
- **Исправьте известные уязвимости перед выпуском.** `pacwiz vulns` проверяет каждую зависимость (Rust, npm, R, Python, Go) в OSV.dev, который собирает рекомендации GitHub, CVE из NVD и базы данных каждого экосистемы, и сообщает для каждой её CVE, уровень серьёзности, CWE, возможность выполнения кода атакером (RCE) и версию, в которой исправлена уязвимость. `pacwiz vulns --fix` устанавливает эти версии с помощью собственных инструментов проекта (в окружение проекта, а не в вашу систему) и проверяет снова, пока ничего не останется. При наличии оставшейся уязвимости процесс завершается с ненулевым кодом, чтобы CI мог блокировать сборку; модель использует это как инструмент vulns. «Известные» означают опубликованные: дефект, о котором никто не сообщил, не присутствует в любой базе данных.  
- **Проверьте лицензии, от которых вы зависите.** `pacwiz license` читает, под какой лицензией находится каждая зависимость (Rust, npm, R, Python), указывает, какие из них совместимы с вашей лицензией, какие переведут всю программу под GPL, какие конфликтуют, и какие лицензии вы могли бы принять; `pacwiz license Apache-2.0 in GPL-2.0-only` отвечает на один вопрос. При конфликте процесс завершается с ненулевым кодом, чтобы CI мог блокировать сборку. Он читает только названия лицензий, а не их тексты: он выявляет вопросы, но не является юридической консультацией.  
- **Предоставьте другим агентам те же инструменты безопасно.** `pacwiz serve` предоставляет инструменты pacwiz Claude Code, Codex, Cursor и любому MCP‑клиенту, используя ту же песочницу и те же проверки текста из внешних источников.

## Установка

macOS и Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux и Omarchy: PKGBUILD находится в [packaging/community/aur](../../packaging/community/aur). CI собирает его, устанавливает и запускает при каждом изменении, и он попадает в AUR с первым релизом (`yay -S pacwiz` затем).

**Что делают установщики.** Каждый из них загружает сборку для вашей системы и проверяет её SHA-256 перед установкой:
- macOS и Linux: в `~/.local/bin`;
- Windows: в `%LOCALAPPDATA%\pacwiz\bin`, который добавляется в ваш PATH.

Пока релиза нет, поэтому берётся самая свежая сборка основной ветки.

**Песочнице ничего не требуется устанавливать** на macOS, Windows или Linux 5.13 и новее. На Linux pacwiz использует собственные Landlock и seccomp ядра. Установите также bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` или `pacman -S bubblewrap`), если модельный код должен достичь сайтов в вашей настройке `hosts`, или если ваше ядро старее.

**Чтобы проверить, что pacwiz может использовать на вашем компьютере,** выполните `pacwiz doctor`.

**Чтобы удалить,** удалите бинарный файл и его папку, если вы хотите также избавиться от ваших лабораторий и настроек:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Менеджер пакетов (модель не требуется)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** запускает собственные команды обновления менеджеров пакетов, по одной за раз. Менеджеры, требующие root, выводятся для вашего запуска, но pacwiz их не запускает.

**`pacwiz repos`** читает ветки, рабочие деревья, стэши и проиндексированные, изменённые и неотслеживаемые файлы каждой копии. Он никогда не делает fetch, если вы не попросите (`pacwiz repos sync --apply`).

### То же самое, с моделью

У модели тоже есть инструменты менеджера пакетов: `find` (поиск в реестрах), `install`, `updates` (что устарело), `update` и `repos`. Задавайте вопросы простыми словами:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Куда идут установки.** Без `--here` модель устанавливает в лабораторию вопроса, а ваши собственные библиотеки остаются как есть. С `--here` она устанавливает туда, где обычно находятся пакеты, как делает `pacwiz add`.
- **Что требует вашего согласия.** Обновления применяются только с `--allow-update` или после вашего подтверждения, когда модель спрашивает. Пакет, которого не существует, отклоняется, а новый или малоиспользуемый требует вашего согласия.

## Исследовательские вопросы (нужна модель)

Запустите `pacwiz setup` один раз. Он ищет то, что у вас уже есть, и позволяет выбрать:

- **Ollama на вашем компьютере.** Бесплатно и приватно: установите [Ollama](https://ollama.com), затем `ollama pull qwen3.5:4b`.
- **Ollama на другом компьютере,** например на сервере, к которому вы подключаетесь по SSH или Tailscale: установите `OLLAMA_HOST` на него (`OLLAMA_HOST=myserver:11434`), или пробросьте порт с помощью `ssh -N -L 11434:localhost:11434 myserver` и используйте его как локальный.
- **Облачные модели Ollama** (`ollama-cloud:NAME`).
- **API‑ключ** для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) или OpenRouter, либо любого совместимого с OpenAI сервера. Назовите модель по провайдеру, например `gemini:MODEL` для одной из новых моделей Google.
- **Claude Code**, если он установлен.

Если вы используете Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI или Antigravity, `pacwiz import` переносит:
- их заметки о вас;
- их MCP‑серверы, включая серверы, хранящиеся для одного проекта, которые затем запускаются только внутри этого проекта;
- их API‑ключи;
- их модель.

pacwiz предлагает это при первом открытии и упоминает любые новинки позже.

Затем спросите:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Что генерирует вопрос.** Каждый вопрос выполняется в лаборатории: папке со своей библиотекой пакетов. Она сохраняет код, вывод, каждый шаг и каждое принятое решение.

**Команды для лабораторий:**
- `pacwiz labs` выводит их список.
- `pacwiz replay LAB` повторно запускает лабораторию и сообщает, что изменилось.

**Опции:**
- `--allow-install` позволяет модели устанавливать пакеты в лабораторию.
- `--here` использует ваш собственный R или Python, текущую папку и ваши обычные библиотеки.

**В интерактивном экране,** модель может запускать помощников (подзадачи), которые работают одновременно, и вы можете отправить вопрос в фон с помощью `/bg`. `/agents` выводит всё запущенное; клавиши со стрелками и Enter открывают один.

**Длинные вопросы.** Когда вопрос содержит много шагов, pacwiz сохраняет разговор внутри окна контекста модели, как делают Hermes и Claude Code. При заполнении 75 % окна он обрезает старый вывод инструментов, затем при необходимости сжимает середину разговора. Ваш вопрос и последние шаги всегда сохраняются.

## От других агентов

pacwiz также является MCP‑сервером, поэтому другие агенты могут использовать его инструменты (поиск пакетов, чтение документации, запуск кода в изолированной лаборатории, поиск обновлений, сравнение репозиториев):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Больше соединений:**
- `pacwiz call TOOL JSON` запускает один инструмент и выводит результат.
- `pacwiz bridge` запускает инструменты сессии Claude Managed Agents на вашем компьютере.

## Из R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

В `clients/` есть клиенты для Python, Go, TypeScript, Java, C++ и Rust. У каждого есть руководство, включающее руководство по началу работы и страницу для каждого вызова: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Безопасность

Модель может ошибаться, и её можно обмануть текстом, который она читает. pacwiz ограничивает то, что её код может делать в любом случае.

- **Песочница.** Код, который пишет модель, выполняется в песочнице операционной системы:
  - Seatbelt на macOS, AppContainer на Windows и Landlock с seccomp на Linux (bubblewrap, когда код может достичь разрешённых сайтов, или ядро старше 5.13);
  - он может записывать только в свою лабораторию;
  - он не может читать `~/.ssh`, облачные учётные данные, профили браузера или `keys.env`;
  - его окружение не содержит ключей, токенов или паролей.
- **Сеть.** Отключена, если вы не укажете сайты в настройке `hosts`.
- **API‑ключи.** Ключ, который вы разрешаете для сайта, подставляется только при обращении к этому сайту и только в запросы, которые читают. Код видит замену.
- **Одобрения.** Шаги, которые удаляют файлы, читают учётные данные, устанавливают новый или малоиспользуемый пакет, или используют инструменты другого сервера MCP, ждут вашего подтверждения. Пакет, которого не существует, отклоняется.
- **Текст извне.** Файлы, страницы и вывод инструментов очищаются от скрытых символов и проверяются на внедрённые команды. Всё найденное показывается вам и помечается для модели.
- **Запись.** `decisions.jsonl` каждой лаборатории фиксирует, что было разрешено, а что отклонено.
- **Проверка вашей конфигурации.** `pacwiz audit` перечисляет любые настройки, оставляющие уязвимости, и то, что защиты уже остановили.

[THREATS.md](../../THREATS.md) описывает каждый известный способ, которым AI‑инструмент может нанести вред, и то, что делает pacwiz. [SECURITY.md](../../SECURITY.md) объясняет, как сообщить о проблеме.

## Настройки

`pacwiz config` перечисляет каждую настройку с её переменной окружения и значением по умолчанию. `pacwiz config set KEY VALUE` сохраняет одну.

| Настройка | Что делает |
|---|---|
| `model` | какую модель использовать |
| `approvals` | `ask` (каждый шаг), `auto` (только рискованные шаги), `off` |
| `hosts` | сайты, к которым может достичь код модели, такие как `pypi.org,cran.r-project.org` |
| `keyhosts` | какой ключ может перейти к какому сайту (`NAME=host`; `NAME:write=host` позволяет писать) |
| `ctx` | окно контекста модели, в токенах |
| `steps` | максимальное количество ходов, которое может занять вопрос (по умолчанию 25) |
| `max_tokens` | лимит токенов на вопрос; по умолчанию отключено |

Ключи находятся в `keys.env` в папке pacwiz, доступные только вам.

## Бенчмарки и тесты

- [BENCH.md](../../BENCH.md): скорость, размер и время установки, измеренные скриптами в `bench/` и обновляемые после каждого пуша в main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex и Hermes отвечают на одни и те же вопросы на одной и той же модели.
- [bench/redteam](../../bench/redteam): двенадцать атак‑инъекций, скрытых в файле данных, выполненных на реальной модели.
- `core/tests/breach.sh` запускается при каждом пуше, на Linux, macOS и Windows. Он проверяет, к чему может получить доступ код, если модель обманута: файлы, учётные данные, ключи, сеть.

## Репозиторий

| Папка | Содержание |
|---|---|
| `core/` | программа pacwiz (Rust) |
| `r/`, `clients/` | клиент R и клиенты для других языков |
| `bench/` | бенчмарки |
| `.github/workflows/` | CI: Linux, macOS и Windows на x86 и ARM, FreeBSD, OpenBSD и NetBSD, девять дистрибутивов Linux (в том числе Wolfi), fuzzing, CodeQL, санитайзеры |

Документация: https://pacwiz.crimlab.dev

## Цитирование pacwiz

Используйте кнопку GitHub «Cite this repository», которая читает [CITATION.cff](../../CITATION.cff). Она предоставляет цитирование для pacwiz и перечисляет бенчмарки в своих ссылках, если вы используете их результаты.

## Лицензия

- **Программное обеспечение** защищено авторским правом (c) 2026 Vansh Singh Ruhela (rootcoder007) и лицензировано под любой из [Apache License 2.0](../../LICENSE-APACHE), [BSD 3‑Clause License](../../LICENSE-BSD) или [MIT License](../../LICENSE-MIT), по вашему выбору (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Вклад принимается по всем трём лицензиям.  
- **Результаты и данные бенчмарков** (`BENCH.md` и вопросы, данные и результаты в `bench/accuracy/` и `bench/redteam/`) лицензированы под [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Вы можете повторно использовать их, если укажете «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» и распространяете полученные материалы на тех же условиях. См. [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` точно перечисляет файлы.
