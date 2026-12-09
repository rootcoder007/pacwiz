<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · **Русский** · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Русский: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 4097a604fa9c9b70 -->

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

pacwiz устанавливает и обновляет пакеты для семи языков, отслеживает копии ваших репозиториев git и, если вы предоставите ему модель, отвечает на исследовательские вопросы, выполняя код в песочнице.

Менеджер пакетов работает самостоятельно, без ИИ. С моделью вы также можете задавать ему простые запросы: установить эти пакеты, что устарело, обновить эти менеджеры.

## Расширение репозиториев и то, что делает pacwiz

Кодирующие агенты свободно клонируют, копируют и добавляют рабочие деревья, и один и тот же проект оказывается во множестве папок и на нескольких машинах. На ноутбуке, на котором разрабатывается pacwiz, найдено `pacwiz repos`, 2026‑12‑09:

| | |
|---|---|
| проекты | 49 |
| копий их (клоны, скопированные папки, рабочие деревья) | 258 |
| рабочие деревья | 151 |
| наибольшее количество копий одного проекта | 60 |
| копии, содержащие коммиты, которые никогда не были отправлены | 104 |
| копии, отстающие от удалённого | 128 |
| запасные копии, в которых нет того, чего не хватает основной | 83 |

- `pacwiz repos` группирует каждую копию по её первому коммиту, назначает главную и указывает для каждой, является ли она текущей, отстающей, содержит непушенные коммиты или изменённые файлы, или является запасной.
- `pacwiz repos check --push` завершает работу с кодом 1 в копии, из которой рискованно выполнять push, а `pacwiz repos guard` устанавливает эту проверку как pre‑push hook; `pacwiz repos check hook` делает то же самое для хука Claude Code, поэтому агент останавливается, прежде чем выполнить push из устаревшей копии.
- `pacwiz repos sync --apply` быстро перематывает главные копии вперёд; `pacwiz repos tidy --apply` перемещает запасные копии в чердак и никогда их не удаляет.
- `pacwiz repos --on laptop,server` делает то же самое между машинами через ssh.
- Модель имеет его как инструмент `repos` и вызывает его перед коммитом или push‑ом, когда не уверена, какая папка является настоящим репозиторием.

## Примеры использования

- **Настройте проект сразу на нескольких языках.** `pacwiz add fixest pypi:polars npm:typescript` устанавливает каждый пакет там, где его ожидает соответствующий язык, вместе с зависимостями.
- **Поддерживайте всю машину в актуальном состоянии.** `pacwiz up` запрашивает у 24 известных ему менеджеров пакетов, какие пакеты устарели (в том числе Homebrew, apt, apk, npm, uv, cargo, R, winget и Scoop), и проверяет git‑клоны и установки с GitHub, которые не отслеживает ни один менеджер. `pacwiz up --apply` обновляет их.
- **Прекратите работать в неправильной копии репозитория.** При наличии одного проекта, клонированного в нескольких местах, `pacwiz repos` указывает, какая копия актуальна, а какие отстают или содержат непушенные изменения. `pacwiz repos guard` добавляет проверку, блокирующую push из устаревшей копии. `pacwiz repos --on laptop,server` сравнивает копии на нескольких машинах через ssh и сообщает, какая машина имеет самую новую версию.
- **Проверьте статистическое утверждение реальным кодом.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` имеет модель, которая запускает оба варианта и отвечает цифрами и кодом, их создавшим. Каждый шаг сохраняется, а `pacwiz replay` запускает его снова после обновления пакета, чтобы показать, что изменилось.
- **Передайте рецензенту окружение, а не только ответ.** `pacwiz export LAB` записывает, какие шаги загрузил вопрос, с точными версиями (`renv.lock`, `requirements.txt`, `package.json`), сами шаги, `run.sh` и Dockerfile, чтобы результат можно было восстановить и повторно выполнить без pacwiz.
- **Анализируйте файл данных, не отдавая свою машину модели.** `pacwiz aye --data survey.csv "..."` запускает код модели в песочнице: он пишет только в свою лабораторию, не может читать ваши учётные данные и не обращается к сайтам, которые вы не разрешили.
- **Проверьте название перед публикацией.** `pacwiz name mylib` запрашивает сразу 33 реестра и дистрибутива (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub и др.) и сообщает, где имя занято, а где свободно. Реестр, который не отвечает, отмечается как не отвечающий, а не как свободный.
- **Чтение любой базы данных.** `pacwiz db TARGET` перечисляет, описывает и делает запросы к SQLite, PostgreSQL, MySQL и MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, файлам Parquet/CSV/JSON и ArcticDB, каждый через свой драйвер, только для чтения, в песочнице; модель получает те же данные, что и инструмент db. DuckDB заменяет PostgreSQL и MySQL там, где их драйверы не устанавливаются.
- **Используйте его из редактора.** `pacwiz editor install nvim` добавляет :Pacwiz (запрос с выбором), :PacwizRun (буфер в изолированной лаборатории) и отчёты в Neovim; `pacwiz editor install obsidian VAULT` позволяет заметке Obsidian запрашивать pacwiz и выполнять её кодовые блоки, ответы сохраняются в заметке.
- **Устраняйте известные уязвимости перед выпуском.** `pacwiz vulns` проверяет каждую зависимость (Rust, npm, R, Python, Go) в OSV.dev, который собирает рекомендации GitHub, CVE из NVD и базы данных каждого экосистемы, и сообщает каждую уязвимость с её CVE, уровнем тяжести, CWE, возможностью выполнения кода атакером (RCE) и версией, устраняющей её. `pacwiz vulns --fix` устанавливает эти версии с помощью собственных инструментов проекта (в окружение проекта, а не в вашу систему) и проверяет снова, пока ничего не останется. При наличии оставшейся уязвимости процесс завершается с ненулевым кодом, чтобы CI мог блокировать сборку; модель использует её как инструмент vulns. «Известные» означают опубликованные: дефект, о котором никто не сообщил, не присутствует ни в одной базе.
- **Проверьте лицензии ваших зависимостей.** `pacwiz license` определяет, под какой лицензией находится каждая зависимость (Rust, npm, R, Python), указывает, какие совместимы с вашей лицензией, какие переведут всю программу под GPL, какие конфликтуют и какие лицензии вы могли бы принять; `pacwiz license Apache-2.0 in GPL-2.0-only` отвечает на один вопрос. При конфликте процесс завершается с ненулевым кодом, чтобы CI мог блокировать сборку. Он читает только названия лицензий, а не тексты: он выявляет вопросы, но не является юридической консультацией.
- **Предоставьте другим агентам те же инструменты безопасно.** `pacwiz serve` предлагает инструменты pacwiz для Claude Code, Codex, Cursor и любого клиента MCP, с той же песочницей и теми же проверками внешнего текста. В обратном направлении `pacwiz mcp add rea` дает модели pacwiz инструменты обратного проектирования [REA](https://github.com/morluto/rea), а `pacwiz mcp add sculta` — [Sculta](https://github.com/wrong-nebula/sculta)'s 3D‑моделирование; любой сервер MCP можно добавить тем же способом.

## Требования

| | |
|---|---|
| **Системы** | Linux (x86_64, aarch64; glibc или musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): готовые сборки. FreeBSD, OpenBSD и NetBSD: собираются из исходников установщиком (CI собирает и тестирует все три). |
| **Песочница** | Ничего устанавливать не нужно на macOS (Seatbelt), Windows (AppContainer) или Linux 5.13 и новее (Landlock и seccomp). На Linux также bubblewrap, если код модели должен обращаться к сайтам в вашей настройке `hosts`, или если ваше ядро старее. На Windows доступ к разрешённым сайтам требует одноразового исключения loopback, которое требует прав администратора. |
| **Модель** (только для вопросов) | Ollama, на вашей машине или другой; либо API‑ключ для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse или OpenRouter; либо Claude Code. Менеджеру пакетов `repos`, `name`, `license`, `vulns` и `db` ничего не требуется. |
| **Языки** (только те, что вы используете) | R 4.1+; Python 3.9+ (uv ускоряет установку); Node.js 22.6+ (TypeScript работает нативно, начиная с 22.6); Go; Rust; Java (JDK, для прокси‑агента); Ruby. `git` для `pacwiz repos`, `ssh` для `--on`. |
| **Клиенты** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, каждый с программой pacwiz на `PATH`. |
| **Сборка из исходников** | Rust 1.88+ (`cargo`), и `git` или инструмент загрузки. |

`pacwiz doctor` сообщает, что найдено на вашей машине.

## Установка

macOS и Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Нет curl? То же самое с wget (работает и busybox), а установщик затем скачивает с помощью wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Из `cmd`, или когда скрипты могут не запускаться из конвейера (`curl.exe` поставляется с Windows 10 и новее):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Вручную, без какого‑либо инструмента загрузки:** возьмите файл для вашей системы из [самой новой сборки](https://github.com/rootcoder007/pacwiz/releases/tag/dev) в браузере (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` и т.д.), вместе с его `.sha256`, проверьте его (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` на macOS, `Get-FileHash` на Windows), сделайте исполняемым (`chmod +x`) и поместите его в ваш `PATH` как `pacwiz`. Каждый файл также имеет пакет Sigstore (`.sigstore.json`) для `cosign verify-blob`.

**Из исходного кода** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux и Omarchy: PKGBUILD находится в [packaging/community/aur](../../packaging/community/aur). CI собирает его, устанавливает и запускает при каждом изменении.

**Что делают установщики.** Каждый из них скачивает сборку для вашей системы и проверяет её SHA‑256 перед установкой:
- macOS и Linux: в `~/.local/bin`;
- Windows: в `%LOCALAPPDATA%\pacwiz\bin`, который добавляется в ваш PATH.

Пока нет официального релиза, поэтому используется самая новая сборка основной ветки.

**Песочница ничего не требует** на macOS, Windows или Linux 5.13 и новее. На Linux pacwiz использует собственные Landlock и seccomp ядра. Установите также bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` или `pacman -S bubblewrap`), если модельный код должен иметь доступ к сайтам в вашей настройке `hosts`, или если ваше ядро старее.

**Чтобы проверить, что pacwiz может использовать на вашем компьютере,** выполните `pacwiz doctor`.

**Чтобы удалить,** удалите бинарный файл и его папку, если хотите полностью избавиться от лабораторий и настроек:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## После первого релиза

Пока ничего не опубликовано. Каждый релиз будет распространяться через следующие каналы, из рабочих процессов релиза в этом репозитории (`release.yml`, `publish.yml`, которые делают сухой запуск для каждого канала перед этим):

| где | что | как вы установите |
|---|---|---|
| GitHub Releases | программа для всех систем, с SHA-256, подписями Sigstore, SBOM и провенансом SLSA | установщики выше |
| Homebrew | программа (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | программа и клиент Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | клиент Python | `pip install pacwiz` |
| npm | клиент TypeScript | `npm install pacwiz` |
| Go | клиент Go (тег `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | клиент Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | клиент Ruby | `gem install pacwiz` |
| NuGet | клиент .NET | `dotnet add package Pacwiz` |
| r-universe, затем CRAN | клиент R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | образ Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | репозиторий на build.opensuse.org |
| Scoop, winget | Windows (манифесты создаются `publish.yml` и отправляются при релизе) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (пакет готовится, как и пакет noqtis, для зеркал T2 на crimlab.dev и noqtis.dev) | `t2 install pacwiz`

## Менеджер пакетов (модель не требуется)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** запускает собственные команды обновления менеджеров пакетов, по одной. Менеджеры, требующие прав root, выводятся для вашего запуска, но pacwiz их не запускает.

**`pacwiz repos`** читает ветки, рабочие деревья, стэши и файлы, находящиеся в индексе, изменённые и неотслеживаемые, для каждой копии. Он никогда не делает fetch, если вы не попросите (`pacwiz repos sync --apply`).

### То же самое, но с моделью

У модели тоже есть инструменты менеджера пакетов: `find` (поиск в реестрах), `install`, `updates` (что устарело), `update` и `repos`. Задавайте простыми словами:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Куда устанавливаются пакеты.** Без `--here` модель устанавливает в лабораторию вопроса, а ваши собственные библиотеки остаются как есть. С `--here` она устанавливает туда, где обычно находятся пакеты, как делает `pacwiz add`.
- **Что требует вашего подтверждения.** Обновления применяются только с `--allow-update` или после вашего согласия, когда она спрашивает. Пакет, которого нет, отклоняется, а новый или малоиспользуемый требует вашего подтверждения.

## Research questions (needs a model)

Run `pacwiz setup` once. It looks for what you already have and lets you choose:

- **Ollama on your machine.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama on another machine,** such as a server you reach by SSH or Tailscale: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), or forward the port with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **An API key** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) or OpenRouter, or any OpenAI-compatible server. Name a model after the provider, such as `gemini:MODEL` for one of Google's newer models.
- **Claude Code**, if it is installed.

If you use Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI or Antigravity, `pacwiz import` brings over:
- their notes about you;
- their MCP servers, including servers kept for one project, which then start only inside that project;
- their API keys;
- their model.

pacwiz offers this the first time you open it, and mentions anything new later.

Then ask:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** Each question runs in a lab: a folder with its own package library. It keeps the code, the output, every step and every decision made about it.

**Commands for labs:**
- `pacwiz labs` lists them.
- `pacwiz replay LAB` runs a lab again and reports what changed.

**Options:**
- `--allow-install` lets the model install packages into the lab.
- `--here` uses your own R or Python, the current folder, and your usual libraries.

**In the interactive screen,** the model can start helpers (subtasks) that run at the same time, and you can send a question to the background with `/bg`. `/agents` lists everything running; arrow keys and Enter open one.

**Long questions.** When a question has many steps, pacwiz keeps the conversation inside the model's context window, as Hermes and Claude Code do. At 75% of the window it trims old tool output, then condenses the middle of the conversation if it has to. Your question and the latest steps are always kept.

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
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Без remotes или pak базовый R делает это:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

В `clients/` есть клиенты для Python, Go, TypeScript, Java, C++, Rust, Ruby и .NET. У каждого есть руководство, включающее руководство по началу работы и страницу для каждого вызова: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Безопасность

Модель может ошибаться, и её можно обмануть текстом, который она читает. pacwiz ограничивает, что её код может делать в любом случае.

- **Песочница.** Код, который пишет модель, выполняется в песочнице операционной системы:
  - Seatbelt на macOS, AppContainer на Windows и Landlock с seccomp на Linux (bubblewrap, когда код может достичь разрешённых сайтов, или ядро старше 5.13);
  - он может записывать только в свою лабораторию;
  - он не может читать `~/.ssh`, облачные учётные данные, профили браузера или `keys.env`;
  - его окружение не содержит ключей, токенов или паролей.
- **Сеть.** Отключена, если вы не указали сайты в настройке `hosts`.
- **API‑ключи.** Ключ, который вы разрешаете для сайта, подставляется только при обращении к этому сайту и только в запросы, которые читают. Код видит замену.
- **Одобрения.** Шаги, которые удаляют файлы, читают учётные данные, устанавливают новый или малоиспользуемый пакет, или используют инструменты другого сервера MCP, ждут вашего подтверждения. Пакет, которого нет, отклоняется.
- **Текст извне.** Файлы, страницы и вывод инструментов очищаются от скрытых символов и проверяются на внедрённые команды. Всё найденное показывается вам и помечается для модели.
- **Запись.** `decisions.jsonl` каждой лаборатории фиксирует, что было разрешено и отклонено.
- **Проверка вашей собственной настройки.** `pacwiz audit` перечисляет любые настройки, оставляющие уязвимость, и что защиты уже остановили.

[THREATS.md](../../THREATS.md) описывает каждый известный способ, которым AI‑инструмент может нанести вред, и что делает pacwiz в отношении этого. [SECURITY.md](../../SECURITY.md) объясняет, как сообщить о проблеме.

## Настройки

`pacwiz config` перечисляет каждую настройку с её переменной окружения и значением по умолчанию. `pacwiz config set KEY VALUE` сохраняет одну.

| Настройка | Что делает |
|---|---|
| `model` | какую модель использовать |
| `approvals` | `ask` (каждый шаг), `auto` (только рискованные шаги), `off` |
| `hosts` | сайты, к которым может достичь код модели, такие как `pypi.org,cran.r-project.org` |
| `keyhosts` | какой ключ может перейти к какому сайту (`NAME=host`; `NAME:write=host` позволяет писать) |
| `ctx` | контекстное окно модели, в токенах |
| `steps` | максимальное количество ходов, которое может занять вопрос (по умолчанию 25) |
| `max_tokens` | лимит токенов на вопрос; по умолчанию отключено |

Ключи находятся в `keys.env` в папке pacwiz, доступные только вам.

## Бенчмарки и тесты

- [BENCH.md](../../BENCH.md): скорость, размер и время установки, измеренные скриптами в `bench/` и обновляемые после каждого push в main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex и Hermes отвечают на одинаковые вопросы на одной и той же модели.
- [bench/redteam](../../bench/redteam): двенадцать атак‑инъекций, скрытых в файле данных, запускаются через реальную модель.
- `core/tests/breach.sh` запускается при каждом push, на Linux, macOS и Windows. Он проверяет, к чему может получить доступ код, если модель обманута: файлы, учётные данные, ключи, сеть.

## Репозиторий

| Папка | Содержимое |
|---|---|
| `core/` | программа pacwiz (Rust) |
| `r/`, `clients/` | клиент R и клиенты для других языков |
| `bench/` | бенчмарки |
| `.github/workflows/` | CI: Linux, macOS и Windows на x86 и ARM, FreeBSD, OpenBSD и NetBSD, девять дистрибутивов Linux (в том числе Wolfi), fuzzing, CodeQL, санитайзеры |

Документация: https://pacwiz.crimlab.dev

## Цитирование pacwiz

Используйте кнопку GitHub «Cite this repository», которая отображает [CITATION.cff](../../CITATION.cff). Она предоставляет цитирование для pacwiz и перечисляет бенчмарки в своих ссылках, если вы используете их результаты.

## Лицензия

- **Программное обеспечение** защищено авторским правом (c) 2026 Vansh Singh Ruhela (rootcoder007) и лицензировано под любой из [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), по вашему выбору (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Вклад принимается по всем трём лицензиям.
- **Результаты и данные бенчмарков** (`BENCH.md` и вопросы, данные и результаты в `bench/accuracy/` и `bench/redteam/`) лицензированы под [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Вы можете повторно использовать их, указав «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» и делясь тем, что из них получаете, на тех же условиях. См. [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` перечисляет файлы точно.
