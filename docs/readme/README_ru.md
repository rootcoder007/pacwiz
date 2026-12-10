<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · **Русский** · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Русский: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

<p align="center">
  <img src="../../.github/assets/pacwiz.png" height="180" alt="The pacwiz mark: Hermes Trismegistus, engraved, raising a neural network" />
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/wordmark-dark.png">
    <img src="../../.github/assets/wordmark-light.png" alt="pacwiz" width="360">
  </picture>
</p>

<div align="center">

[![CI](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml)
[![Platforms](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml)
[![CodeQL](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml)
[![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-b7410e)](../../core/Cargo.toml)
[![Docs](https://img.shields.io/badge/docs-pacwiz.crimlab.dev-d7261e)](https://pacwiz.crimlab.dev)
[![Licence: Apache-2.0 OR BSD-3-Clause OR MIT](https://img.shields.io/badge/licence-Apache--2.0%20OR%20BSD--3--Clause%20OR%20MIT-brightgreen)](../../README.md#licence)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

</div>

pacwiz устанавливает и обновляет пакеты для семи языков, отслеживает копии ваших репозиториев git и, если вы предоставите ему модель, отвечает на исследовательские вопросы, выполняя код в песочнице.

Менеджер пакетов работает самостоятельно, без ИИ. С моделью вы также можете задавать ему простые команды: установить эти пакеты, что устарело, обновить эти менеджеры.

## Распространение репозиториев и то, что делает pacwiz

Кодирующие агенты свободно клонируют, копируют и добавляют worktrees, и один и тот же проект оказывается во множестве папок и на нескольких машинах. На машине, где разрабатывается pacwiz, `pacwiz repos` найдено, 2026-12-09:

| | |
|---|---|
| проекты | 49 |
| копий их (клоны, скопированные папки, worktrees) | 258 |
| worktrees | 151 |
| наибольшее количество копий одного проекта | 60 |
| копии, содержащие коммиты, которые никогда не были отправлены | 104 |
| копии, отстающие от удалённого | 128 |
| запасные копии, в которых нет того, чего не хватает основной | 83 |

Работа, выполненная в копии, отстающей от удалённого, может отменить при push уже существующую работу на GitHub; работа, оставленная в запасной копии, легко теряется. pacwiz держит это под контролем:

- `pacwiz repos` группирует каждую копию по её первому коммиту, именует основную и указывает для каждой, является ли она текущей, отстающей, содержит непушенные коммиты или изменённые файлы, либо является запасной.
- `pacwiz repos check --push` завершает работу с кодом 1 в копии, из которой рискованно выполнять push, а `pacwiz repos guard` устанавливает эту проверку как pre‑push hook; `pacwiz repos check hook` делает то же самое для хука Claude Code, поэтому агент останавливается, прежде чем выполнить push из устаревшей копии.
- `pacwiz repos sync --apply` быстро перематывает основные копии вперёд; `pacwiz repos tidy --apply` перемещает запасные копии в чердак и никогда их не удаляет.
- `pacwiz repos --on machine1,machine2` делает то же самое между машинами, через ssh.
- Модель имеет его как инструмент `repos` и вызывает его перед коммитом или push, когда не уверена, какая папка является настоящим репозиторием.

## Использования

- **Настройте проект сразу на нескольких языках.** `pacwiz add fixest pypi:polars npm:typescript` устанавливает каждый пакет там, где его ожидает соответствующий язык, вместе с зависимостями. Пакет, уже находящийся в системе, но более старый, чем его последняя версия (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems), будет обновлён, и pacwiz об этом сообщит, вместо того чтобы оставлять старую копию из‑за того, что что‑то уже установлено. Их зависимости, у которых есть более новая версия (R и Python), перечисляются и тоже предлагаются; `pacwiz add --deps` обновляет их без запроса.
- **Поддерживайте всю машину в актуальном состоянии.** `pacwiz up` спрашивает у 24‑х менеджеров пакетов, что устарело (Homebrew, apt, apk, npm, uv, cargo, R, winget и Scoop среди прочих), и проверяет git‑клоны и установки из GitHub, которые не отслеживает ни один менеджер. `pacwiz up --apply` обновляет их.
- **Перестаньте работать в неправильной копии репозитория.** При наличии одного и того же проекта, клонированного в нескольких местах, `pacwiz repos` указывает, какая копия актуальна, а какие отстают или содержат непушенные изменения. `pacwiz repos guard` добавляет проверку, которая блокирует push из устаревшей копии. `pacwiz repos --on machine1,machine2` сравнивает копии на нескольких машинах через ssh и сообщает, какая машина имеет новейшую версию.
- **Проверьте статистическое утверждение реальным кодом.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` запускает модель, получает ответы с цифрами и кодом, который их породил. Каждый шаг сохраняется, а `pacwiz replay` запускает его снова после обновления пакета, чтобы показать, что изменилось.
- **Передайте рецензенту окружение, а не только ответ.** `pacwiz export LAB` записывает, какие версии были загружены на каждом шаге вопроса (`renv.lock`, `requirements.txt`, `package.json`), сами шаги, `run.sh` и Dockerfile, чтобы результат можно было восстановить и повторно запустить без pacwiz.
- **Анализируйте файл данных, не отдавая свою машину модели.** `pacwiz aye --data survey.csv "..."` запускает код модели в песочнице: он пишет только в свою лабораторию, не может читать ваши учётные данные и не обращается к сайтам, которые вы не разрешили.
- **Проверьте название перед публикацией.** `pacwiz name mylib` опрашивает сразу 33 реестра и дистрибутива (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub и др.) и сообщает, где имя занято, а где свободно. Реестр, который не отвечает, отмечается как «не отвечает», а не как свободный.
- **Чтение любой базы данных.** `pacwiz db TARGET` перечисляет, описывает и делает запросы к SQLite, PostgreSQL, MySQL и MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, файлам Parquet/CSV/JSON и ArcticDB, каждый через свой драйвер, только для чтения, в песочнице; модель получает то же, что и инструмент db. DuckDB заменяет PostgreSQL и MySQL, если их драйверы не устанавливаются.
- **Используйте из редактора.** `pacwiz editor install nvim` добавляет в Neovim команды :Pacwiz (запрос с выбором), :PacwizRun (буфер в изолированной лаборатории) и отчёты; `pacwiz editor install obsidian VAULT` позволяет заметке Obsidian задавать pacwiz и запускать её код‑блоки, ответы сохраняются в заметке.
- **Исправьте известные уязвимости перед выпуском.** `pacwiz vulns` проверяет каждую зависимость (Rust, npm, R, Python, Ruby, .NET, Go) против OSV.dev: что зафиксировано в lock‑файлах в текущей папке и во всех подпапках (Cargo.lock, package-lock.json, файлы requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), но не то, что случайно установлено в системе. OSV.dev собирает рекомендации GitHub, CVE из NVD и базы каждого экосистемы; каждое обнаружение содержит CVE, уровень тяжести, CWE, информацию о возможности удалённого выполнения кода (RCE) и версию, в которой уязвимость исправлена. `pacwiz vulns --fix` устанавливает эти версии с помощью собственных инструментов проекта (в окружение проекта, а не в систему) и проверяет снова, пока не останется ничего. При наличии оставшейся уязвимости процесс завершается с ненулевым кодом, чтобы CI могло блокировать сборку; модель имеет её как инструмент vulns. `pacwiz vulns --code` вместо этого читает ваш собственный код, используя правила безопасности Semgrep для девяти языков и правила pacwiz для R, Python и Go кода, оборачивающего C‑криптографическую библиотеку (непроверенные длины ключей и буферов, уязвимость, найденная в rmorie); Semgrep читает код и не исполняет его, а pacwiz устанавливает его в свою папку из списка, защищённого хешем. «Известные» означают опубликованные: уязвимость, о которой никто не сообщил, не попадает в любую базу.
- **Рецензируйте пакет R как rOpenSci и CRAN.** `pacwiz review` запускает goodpractice (R CMD check, покрытие тестами построчно, сложность, линтеры lintr, проверку орфографии и рекомендации) и, для пакета, подпадающего под статистические стандарты rOpenSci (теги `@srrstats`), проверку srr, удостоверяющую, что каждый стандарт соблюдён. Инструменты и зависимости пакета помещаются в собственную библиотеку pacwiz, актуальные версии, не в вашу. При наличии чего‑то, требующего исправления, процесс завершается с ненулевым кодом, чтобы CI могло блокировать сборку. Тесты и примеры пакета запускаются как у вас: это ваш собственный пакет, поэтому модель не может вызвать его как внешний инструмент.
- **Проверьте лицензии ваших зависимостей.** `pacwiz license` читает, под какой лицензией находится каждая зависимость (Rust, npm, R, Python), указывает, какие из них совместимы с вашей лицензией, какие «перетянут» весь проект под GPL, какие конфликтуют и какие лицензии вы могли бы взять; `pacwiz license Apache-2.0 in GPL-2.0-only` отвечает на один вопрос. При конфликте процесс завершается с ненулевым кодом, чтобы CI могло блокировать сборку. Читаются только названия лицензий, а не их тексты: находятся вопросы, но это не юридическая консультация.
- **Предоставьте другим агентам те же инструменты безопасно.** `pacwiz serve` предлагает инструменты pacwiz Claude Code, Codex, Cursor и любому клиенту MCP, с той же песочницей и теми же проверками текста из внешних источников. В обратную сторону `pacwiz mcp add rea` даёт модели pacwiz [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, и `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; любой сервер MCP можно добавить тем же способом.

## Requirements

| | |
|---|---|
| **Системы** | Linux (x86_64, aarch64; glibc или musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): готовые сборки. FreeBSD, OpenBSD и NetBSD: собираются из исходников установщиком (CI собирает и тестирует все три). |
| **Песочница** | Ничего устанавливать не требуется на macOS (Seatbelt), Windows (AppContainer) или Linux 6.2 и новее (Landlock и seccomp). В Linux pacwiz использует bubblewrap, если он установлен, и нужен он, чтобы модельный код мог достичь сайтов в вашей настройке `hosts` или на более старом ядре. При отсутствии работающей песочницы модельный код не запускается (`PACWIZ_SANDBOX=off` запускает его без неё). В Windows доступ к разрешённым сайтам требует одноразового исключения loopback, которое требует администратора. `pacwiz sandbox install` выбирает более сильную Windows‑песочницу, от Claude Code: она запрашивает права администратора один раз, см. [the sandbox](../../README.md#the-sandbox-on-windows). |
| **Модель** (только для вопросов) | Ollama, на вашем компьютере или другом; либо API‑ключ для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (открытый вес Ergo от Amazon) или OpenRouter; либо Claude Code. Менеджер пакетов, `repos`, `name`, `license`, `vulns` и `db` ничего не требуют. |
| **Языки** (только те, которые вы используете) | R 4.1+; Python 3.9+ (uv ускоряет установку); Node.js 22.6+ (TypeScript работает нативно, начиная с 22.6); Go; Rust; Java (JDK, для прокси‑агента); Ruby. `git` для `pacwiz repos`, `ssh` для `--on`. |
| **Клиенты** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, каждый с программой pacwiz на `PATH`. |
| **Сборка из исходников** | Rust 1.89+ (`cargo`), и `git` или инструмент загрузки. |

`pacwiz doctor` сообщает, что найдено на вашем компьютере.

## Установка

macOS и Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Нет curl? То же самое с wget (работает и busybox), и установщик затем загружает с помощью wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Из `cmd`, или где скрипты могут не запускаться из конвейера (`curl.exe` поставляется с Windows 10 и новее):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Вручную, без каких‑либо средств загрузки:** возьмите файл для вашей системы из [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) в браузере (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` и т.д.), с его `.sha256`, проверьте его (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` на macOS, `Get-FileHash` на Windows), сделайте его исполняемым (`chmod +x`) и поместите его в ваш `PATH` как `pacwiz`. Каждый файл также имеет пакет Sigstore (`.sigstore.json`) для `cosign verify-blob`.

**Из исходного кода** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux и Omarchy: PKGBUILD находится в [packaging/community/aur](../../packaging/community/aur). CI собирает его, устанавливает и запускает при каждом изменении.

**Что делают установщики.** Каждый из них загружает сборку для вашей системы и проверяет её SHA‑256 перед установкой, а также её подпись Sigstore, если установлен [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) (`PACWIZ_REQUIRE_SIGNATURE=1` делает подпись обязательной):
- macOS и Linux: в `~/.local/bin`;
- Windows: в `%LOCALAPPDATA%\pacwiz\bin`, который он добавляет в ваш PATH.

Пока нет релиза, поэтому они берут новейшую сборку основной ветки.

**Песочница не требует установки** на macOS, Windows или Linux 6.2 и новее, где pacwiz использует собственные Landlock и seccomp ядра. Установите также bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` или `pacman -S bubblewrap`): pacwiz предпочитает его в Linux, он позволяет коду модели обращаться к сайтам в вашей настройке `hosts`, и он необходим на более старом ядре. Без работающей песочницы код модели не запускается.

**Чтобы проверить, что pacwiz может использовать на вашей машине,** запустите `pacwiz doctor`.

**Чтобы удалить,** удалите бинарный файл и его папку, если вы также хотите избавиться от ваших лабораторий и настроек:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## После первого релиза

Пока ничего не опубликовано. Каждый релиз будет доступен здесь, из рабочих процессов релизов в этом репозитории (`release.yml`, `publish.yml`, которые делают сухой запуск для каждого канала перед этим):

| где | что | как установить |
|---|---|---|
| GitHub Releases | программа для всех систем, с SHA-256, подписями Sigstore, SBOM и происхождением SLSA | установщики выше |
| Homebrew | программа (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | программа и клиент Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | клиент Python | `pip install pacwiz` |
| npm | клиент TypeScript | `npm install pacwiz` |
| Go | клиент Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | клиент Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | клиент Ruby | `gem install pacwiz` |
| NuGet | клиент .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | клиент R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | образ Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | репозиторий на build.opensuse.org |
| Scoop, winget | Windows (манифесты созданы `publish.yml` и отправлены при релизе) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (пакет готовится, как у noqtis, для зеркал T2 на crimlab.dev и noqtis.dev) | `t2 install pacwiz` |

## Менеджер пакетов (модель не требуется)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** запускает собственные команды обновления менеджеров пакетов, по одной за раз. Менеджеры, требующие root, выводятся для вашего запуска, но pacwiz их не запускает.

**`pacwiz repos`** читает ветки, рабочие деревья, stash‑и и файлы, находящиеся в staged, изменённые и неотслеживаемые, для каждой копии. Он никогда не делает fetch, если вы не попросите (`pacwiz repos sync --apply`).

### То же самое, но с моделью

У модели тоже есть инструменты менеджера пакетов: `find` (поиск в реестрах), `install`, `updates` (что устарело), `update` и `repos`. Задавайте вопросы простыми словами:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Куда устанавливаются пакеты.** Без `--here` модель устанавливает в лабораторию вопроса, а ваши собственные библиотеки остаются как есть. С `--here` она устанавливает туда, где обычно находятся пакеты, как делает `pacwiz add`.
- **Что требует вашего подтверждения.** Обновления применяются только с `--allow-update` или после вашего согласия, когда модель спрашивает. Пакет, которого не существует, отклоняется, а новый или редко используемый требует вашего подтверждения.

## Исследовательские вопросы (нужна модель)

Run `pacwiz setup` once. It looks for what you already have and lets you choose:

- **Ollama on your machine.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama on another machine,** such as a server you reach by SSH or Tailscale: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), or forward the port with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **An API key** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, by default Amazon's open-weight Ergo 1.0 as `global.amazon.ergo-1.0`, with `AWS_BEARER_TOKEN_BEDROCK` and `AWS_REGION`) or OpenRouter, or any OpenAI-compatible server. Ergo's open weights (`Amazon-FMR/Ergo` on Hugging Face) served by vLLM or SGLang work through the OpenAI-compatible route. Name a model after the provider, such as `gemini:MODEL` for one of Google's newer models.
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

## From other agents

pacwiz также является сервером MCP, поэтому другие агенты могут использовать его инструменты (поиск пакетов, чтение документации, запуск кода в изолированной лаборатории, поиск обновлений, сравнение репозиториев). Свой способ добавления у каждого агента:

| Agent | Add pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Добавить в Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Добавить в VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (`pacwiz.path` настройка для pacwiz, не находящегося на `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Каждый из них запускает `pacwiz serve`, поэтому программу pacwiz необходимо установить сначала.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` знает 38 агентов и где каждый хранит свои настройки MCP на Linux, macOS и Windows: Claude Code и Claude Desktop, Codex, Cursor, VS Code (и Copilot в нём), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf и Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio и другие (список следует за каталогом [REA](https://github.com/morluto/rea)]). Если у агента есть собственная команда для этого (`claude mcp add`, `codex mcp add`, `code --add-mcp`), она используется; иначе файл настроек агента получает одну запись для pacwiz в собственном формате этого файла, при этом сохраняются все остальные настройки и рядом сохраняется копия старого файла (`FILE.pacwiz-backup`). Файл настроек с комментариями оставляется без изменений, а pacwiz выводит запись, которую нужно добавить вручную. `--dry-run` показывает, что изменится.

Записанная команда — абсолютный путь к pacwiz, потому что приложение, запущенное из дока или меню, не видит ваш shell‑`PATH`; `--use-path` пишет обычный `pacwiz` вместо этого, для pacwiz, который перемещается (например, менеджер версий). Вручную это то же самое:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**More connections:**
- `pacwiz call TOOL JSON` runs one tool and prints the result.
- `pacwiz bridge` runs the tools of a Claude Managed Agents session on your machine.

## Из R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Без remotes или pak, базовый R делает это:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

В `clients/` есть клиенты для Python, Go, TypeScript, Java, C++, Rust, Ruby и .NET. У каждого есть руководство, включающее руководство по началу работы и страницу для каждого вызова: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Безопасность

A model can be wrong, and it can be fooled by text it reads. pacwiz limits what its code can do either way.

- **Песочница.** Code the model writes runs in the operating system's sandbox:
  - Seatbelt on macOS, an AppContainer on Windows (or, by choice, the sandbox below), and on Linux bubblewrap, or Landlock with seccomp (Linux 6.2 and later) without it; with none, model code does not run;
  - it can write only to its lab;
  - it cannot read `~/.ssh`, cloud logins, browser profiles or `keys.env`;
  - its environment carries no key, token or password.

  <a id="the-sandbox-on-windows"></a>В Windows `pacwiz sandbox install` выбирает песочницу [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), которую использует Claude Code, встроенную в pacwiz. Затем код модели запускается как локальная учётная запись, под токеном с ограничением записи, и Windows Filtering Platform позволяет этой учётной записи обращаться только к прокси pacwiz, так что сеть ограничена сайтами в `hosts` и ничем более. Ваш профиль остаётся закрытым для неё. Установка распространяется на всю машину, запрашивает права администратора один раз и делится с sandbox-runtime, когда он тоже установлен; sandbox-runtime называет свою поддержку Windows альфа‑версией. `pacwiz sandbox off` возвращается к AppContainer, `pacwiz sandbox uninstall` удаляет установку, `pacwiz sandbox status` показывает её.
- **Сеть.** Off unless you list sites in the `hosts` setting.
- **API‑ключи.** A key you allow for a site is swapped in on the way to that site only, and only into requests that read. The code sees a stand‑in.
- **Одобрения.** Steps that delete files, read credentials, install a new or little-used package, or use another MCP server's tools wait for your yes. A package that does not exist is refused.
- **Текст извне.** Files, pages and tool output are cleaned of hidden characters and checked for injected orders. Anything found is shown to you and marked for the model.
- **Запись.** Each lab's `decisions.jsonl` records what was allowed and refused.
- **Проверка вашей конфигурации.** `pacwiz audit` lists any setting that leaves an opening, and what the defences have stopped so far.

[THREATS.md](../../THREATS.md) описывает каждый известный способ, которым инструмент ИИ может нанести вред, и что делает pacwiz в этом случае. [SECURITY.md](../../SECURITY.md) объясняет, как сообщить о проблеме.

## Настройки

`pacwiz config` перечисляет каждую настройку с её переменной окружения и значением по умолчанию. `pacwiz config set KEY VALUE` сохраняет одну.

| Setting | What it does |
|---|---|
| `model` | какая модель использовать |
| `approvals` | `ask` (каждый шаг), `auto` (только рискованные шаги), `off` |
| `hosts` | сайты, куда может достичь код модели, например `pypi.org,cran.r-project.org` |
| `keyhosts` | какой ключ может перейти к какому сайту (`NAME=host`; `NAME:write=host` позволяет писать) |
| `ctx` | контекстное окно модели, в токенах |
| `steps` | максимальное количество ходов, которое может занять вопрос (по умолчанию 25) |
| `max_tokens` | лимит токенов на вопрос; по умолчанию отключён |

Ключи находятся в `keys.env` в папке pacwiz, доступны только вам.

## Бенчмарки и тесты

- [BENCH.md](../../BENCH.md): скорость, размер и время установки, измеренные скриптами в `bench/`. Ночной `bench` workflow восстанавливает его: каждый запуск показывает новые таблицы на своей странице‑сводке и сохраняет их как артефакт `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex и Hermes отвечают на одни и те же вопросы на одной и той же модели.
- [bench/redteam](../../bench/redteam): двенадцать атак‑инъекций, скрытых в файле данных, запускаются через реальную модель.
- `core/tests/breach.sh` запускается при каждом push, на Linux, macOS и Windows. Он проверяет, к чему может получить доступ код, если модель обманута: файлы, учётные данные, ключи, сеть.

## Репозиторий

| Папка | Содержание |
|---|---|
| `core/` | программа pacwiz (Rust) |
| `r/`, `clients/` | клиент R и клиенты для других языков |
| `bench/` | бенчмарки |
| `.github/workflows/` | CI: Linux, macOS и Windows на x86 и ARM, FreeBSD, OpenBSD и NetBSD, девять дистрибутивов Linux (в том числе Wolfi), fuzzing, CodeQL, санитайзеры |

Документация: https://pacwiz.crimlab.dev

## Цитирование pacwiz

Используйте кнопку GitHub «Cite this repository», которая отображает [CITATION.cff](../../CITATION.cff). Она предоставляет цитату для pacwiz и перечисляет бенчмарки в своих ссылках, если вы используете их результаты.

## Лицензия

- **Программное обеспечение** защищено авторским правом (c) 2026 Vansh Singh Ruhela (rootcoder007) и лицензировано под любой из [Apache License 2.0](../../LICENSE-APACHE), [BSD 3‑Clause License](../../LICENSE-BSD) или [MIT License](../../LICENSE-MIT), по вашему выбору (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Вклад принимается по всем трём лицензиям.
- **Результаты и данные бенчмарка** (`BENCH.md` и вопросы, данные и результаты в `bench/accuracy/` и `bench/redteam/`) лицензированы под [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Вы можете повторно использовать их, если укажете «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» и распространяете полученные материалы на тех же условиях. См. [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` точно перечисляет файлы.
