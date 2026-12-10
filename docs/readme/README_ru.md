<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · **Русский** · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Русский: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source ac4a06f0f14ae567 -->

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
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-b7410e)](../../core/Cargo.toml)
[![Docs](https://img.shields.io/badge/docs-pacwiz.crimlab.dev-d7261e)](https://pacwiz.crimlab.dev)
[![Licence: Apache-2.0 OR BSD-3-Clause OR MIT](https://img.shields.io/badge/licence-Apache--2.0%20OR%20BSD--3--Clause%20OR%20MIT-brightgreen)](../../README.md#licence)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

</div>

pacwiz устанавливает и обновляет пакеты для семи языков, отслеживает копии ваших репозиториев git и, если вы предоставите ему модель, отвечает на исследовательские вопросы, выполняя код в песочнице.

Менеджер пакетов работает самостоятельно, без ИИ. С моделью вы также можете задавать ему простые запросы: установить эти пакеты, что устарело, обновить эти менеджеры.

## Разрастание репозитория и то, что делает pacwiz

Кодирующие агенты свободно клонируют, копируют и добавляют рабочие деревья, и один и тот же проект оказывается в множестве папок и на нескольких машинах. На машине, где разрабатывается pacwiz, `pacwiz repos` найдено, 2026-12-09:

| | |
|---|---|
| проекты | 49 |
| копий их (клоны, скопированные папки, рабочие деревья) | 258 |
| рабочие деревья | 151 |
| наибольшее количество копий одного проекта | 60 |
| копии, содержащие коммиты, которые никогда не были отправлены | 104 |
| копии, отстающие от удалённого | 128 |
| запасные копии, в которых нет того, чего не хватает основной | 83 |

- `pacwiz repos` группирует каждую копию по её первому коммиту, именует основную и указывает для каждой, является ли она текущей, отстающей, содержит непушенные коммиты или изменённые файлы, или является запасной.  
- `pacwiz repos check --push` выходит с кодом 1 в копии, из которой рискованно выполнять push, а `pacwiz repos guard` устанавливает эту проверку как pre‑push hook; `pacwiz repos check hook` делает то же самое для хука Claude Code, поэтому агент останавливается, прежде чем выполнить push из устаревшей копии.  
- `pacwiz repos sync --apply` быстро перематывает основные копии вперёд; `pacwiz repos tidy --apply` перемещает запасные копии в чердак и никогда их не удаляет.  
- `pacwiz repos --on machine1,machine2` делает то же самое между машинами через ssh.  
- Модель имеет его как инструмент `repos` и вызывает его перед коммитом или push, когда не уверена, какая папка является настоящим репозиторием.

## Usages

- **Set up a project in several languages at once.** `pacwiz add fixest pypi:polars npm:typescript` installs each package where its own language expects it, with its dependencies. A package already there but older than its newest release (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) is brought up to it, and pacwiz says so, instead of the old copy being kept because something is installed. Their dependencies that have a newer release (R and Python) are listed and offered too; `pacwiz add --deps` updates them without asking.
- **Keep a whole machine up to date.** `pacwiz up` asks the 24 package managers it knows what is out of date (Homebrew, apt, apk, npm, uv, cargo, R, winget and Scoop among them), and checks the git clones and GitHub installs that no manager tracks. `pacwiz up --apply` updates them.
- **Stop working in the wrong copy of a repository.** With the same project cloned in several places, `pacwiz repos` says which copy is current and which are behind or hold unpushed work. `pacwiz repos guard` adds a check that stops a push from a stale copy. `pacwiz repos --on machine1,machine2` compares the copies on several machines over ssh and says which machine has the newest.
- **Check a statistical claim with real code.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` has a model run both and answer with the numbers and the code that produced them. Every step is kept, and `pacwiz replay` runs it again after a package update to show what changed.
- **Hand a reviewer the environment, not just the answer.** `pacwiz export LAB` writes what every step of a question loaded, at the exact versions (`renv.lock`, `requirements.txt`, `package.json`), the steps themselves, `run.sh` and a Dockerfile, so the result can be rebuilt and rerun without pacwiz.
- **Analyse a data file without handing your machine to a model.** `pacwiz aye --data survey.csv "..."` runs the model's code in a sandbox: it writes only to its lab, cannot read your credentials, and reaches no website you have not allowed.
- **Check a name before you publish.** `pacwiz name mylib` asks 33 registries and distributions at once (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, the AUR, Nixpkgs, Docker Hub, GitHub and more) and says where the name is taken and where it is free. A registry that does not answer is reported as such, never as free.
- **Read any database.** `pacwiz db TARGET` lists, describes and queries SQLite, PostgreSQL, MySQL and MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON files and ArcticDB, each through its own driver, read‑only, in the sandbox; the model gets the same as the db tool. DuckDB stands in for PostgreSQL and MySQL where their driver will not install.
- **Use it from your editor.** `pacwiz editor install nvim` adds :Pacwiz (ask, with the selection), :PacwizRun (the buffer in a sandboxed lab) and the reports to Neovim; `pacwiz editor install obsidian VAULT` lets an Obsidian note ask pacwiz and run its code blocks, the answers kept in the note.
- **Fix known vulnerabilities before you ship.** `pacwiz vulns` checks every dependency (Rust, npm, R, Python, Ruby, .NET, Go) against OSV.dev: what the lockfiles pin, in the folder and every folder below it (Cargo.lock, package-lock.json, requirements files, Gemfile.lock, packages.lock.json, go.sum, renv.lock), never what this machine happens to have installed. OSV.dev gathers GitHub's advisories, the NVD's CVEs and each ecosystem's own database; each finding comes with its CVE, severity, CWE, whether it lets an attacker run code (RCE), and the version that fixes it. `pacwiz vulns --fix` installs those versions with the project's own tools (into the project's environment, never your system's) and checks again until nothing is left. It exits non‑zero while one is left, so CI can gate on it; the model has it as the vulns tool. `pacwiz vulns --code` reads your own code instead, with Semgrep's security rules for nine languages and pacwiz's rules for R, Python and Go code that wraps a C crypto library (unchecked key and buffer lengths, the flaw found in rmorie); Semgrep reads the code and runs none of it, and pacwiz installs it into its own folder from a hash‑locked list. Known means published: a flaw nobody has reported is not in any database.
- **Review an R package as rOpenSci and CRAN reviewers do.** `pacwiz review` runs goodpractice (R CMD check, test coverage line by line, complexity, lintr's linters, spelling and its advice) and, for a package under rOpenSci's statistical software standards (`@srrstats` tags), srr's check that every standard is addressed. The tools and the package's dependencies go into pacwiz's own library, current versions, never into yours. It exits non‑zero while something is to be fixed, so CI can gate on it. The package's own tests and examples run, as you: it is for your own packages, so it is not a tool the model can call.
- **Check the licences you depend on.** `pacwiz license` reads what every dependency is under (Rust, npm, R, Python), says which go with your licence, which would pull the whole program under the GPL, which conflict, and which licences you could take; `pacwiz license Apache-2.0 in GPL-2.0-only` answers one question. It exits non‑zero on a conflict, so CI can gate on it. It reads licence names, not texts: it finds the questions, it is not legal advice.
- **Give other agents the same tools, safely.** `pacwiz serve` offers pacwiz's tools to Claude Code, Codex, Cursor and any MCP client, with the same sandbox and the same checks on text from outside. The other way round, `pacwiz mcp add rea` gives pacwiz's model [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, and `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; any MCP server can be added the same way.

## Требования

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc или musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): готовые сборки. FreeBSD, OpenBSD и NetBSD: собираются из исходников установщиком (CI собирает и тестирует все три). |
| **Sandbox** | Ничего не нужно устанавливать на macOS (Seatbelt), Windows (AppContainer) или Linux 6.2 и новее (Landlock и seccomp). На Linux pacwiz использует bubblewrap, когда он установлен, и нужен он для того, чтобы модельный код мог достичь сайтов в вашей `hosts` настройке или на более старом ядре. Без работающей песочницы модельный код не запускается (`PACWIZ_SANDBOX=off` запускает его без неё). На Windows для доступа к разрешённым сайтам требуется одноразовое исключение loopback, которое нужно выполнить от имени администратора. |
| **A model** (only for questions) | Ollama, на вашей машине или другой; или API‑ключ для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (открытый вес Ergo от Amazon) или OpenRouter; или Claude Code. Менеджер пакетов, `repos`, `name`, `license`, `vulns` и `db` ничего не требуют. |
| **Languages** (only those you use) | R 4.1+; Python 3.9+ (uv ускоряет установки); Node.js 22.6+ (TypeScript работает нативно с 22.6); Go; Rust; Java (JDK, для прокси‑агента); Ruby. `git` для `pacwiz repos`, `ssh` для `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, каждый с программой pacwiz на `PATH`. |
| **Building from source** | Rust 1.88+ (`cargo`), и `git` или инструмент загрузки. |

`pacwiz doctor` сообщает, что найдено на вашей машине.

## Установка

macOS и Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Нет curl? То же самое с wget (работает и busybox), а установщик затем скачивает с wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Из `cmd`, или когда скрипты могут не запускаться из канала (`curl.exe` поставляется с Windows 10 и новее):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Вручную, без каких‑либо средств загрузки:** возьмите файл для вашей системы из [самой новой сборки](https://github.com/rootcoder007/pacwiz/releases/tag/dev) в браузере (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` и т.д.), вместе с его `.sha256`, проверьте его (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` на macOS, `Get-FileHash` на Windows), сделайте его исполняемым (`chmod +x`) и поместите в ваш `PATH` как `pacwiz`. Каждый файл также имеет пакет Sigstore (`.sigstore.json`) для `cosign verify-blob`.

**Из исходного кода** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux и Omarchy: PKGBUILD находится в [packaging/community/aur](../../packaging/community/aur). CI собирает его, устанавливает и запускает при каждом изменении.

**Что делают установщики.** Каждый из них скачивает сборку для вашей системы и проверяет её SHA‑256 перед установкой, а также её подпись Sigstore, если установлен [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) (`PACWIZ_REQUIRE_SIGNATURE=1` делает подпись обязательной):
- macOS и Linux: в `~/.local/bin`;
- Windows: в `%LOCALAPPDATA%\pacwiz\bin`, который добавляется в ваш PATH.

Релиз пока отсутствует, поэтому используется самая новая сборка основной ветки.

**Песочница ничего не требует** на macOS, Windows или Linux 6.2 и новее, где pacwiz использует собственные Landlock и seccomp ядра. Установите также bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` или `pacman -S bubblewrap`): pacwiz предпочитает его на Linux, он позволяет коду модели обращаться к сайтам в вашей настройке `hosts` и нужен на более старом ядре. Без работающей песочницы код модели не запускается.

**Чтобы проверить, что pacwiz может использовать на вашем компьютере,** выполните `pacwiz doctor`.

**Чтобы удалить,** удалите бинарный файл и его папку, если вы хотите избавиться также от ваших лабораторий и настроек:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## После первого релиза

Пока ничего не опубликовано. Каждый релиз будет распространяться следующим образом, из рабочих процессов релизов в этом репозитории (`release.yml`, `publish.yml`, которые делают сухой запуск для каждого канала перед этим):

| где | что | как вы будете устанавливать |
|---|---|---|
| GitHub Releases | программа для всех систем, с SHA-256, подписями Sigstore, SBOM и провенансом SLSA | установщики выше |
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
| Scoop, winget | Windows (манифесты создаются `publish.yml` и отправляются при релизе) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (пакет готовится, как и пакет noqtis, для зеркал T2 на crimlab.dev и noqtis.dev) | `t2 install pacwiz` |

## Менеджер пакетов (модель не требуется)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** запускает собственные команды обновления менеджеров пакетов, по одной за раз. Менеджеры, требующие root, выводятся для вас, чтобы вы их запустили, и никогда не запускаются pacwiz.

**`pacwiz repos`** читает ветки, рабочие деревья, стэши и файлы, находящиеся в индексе, изменённые и неотслеживаемые, для каждой копии. Он никогда не делает fetch, если вы не попросите (`pacwiz repos sync --apply`).

### То же самое, но с моделью

У модели тоже есть инструменты менеджера пакетов: `find` (поиск в реестрах), `install`, `updates` (что устарело), `update` и `repos`. Спросите простыми словами:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Куда устанавливаются пакеты.** Без `--here` модель устанавливает в лабораторию вопроса, а ваши собственные библиотеки остаются как есть. С `--here` она устанавливает туда, где обычно находятся пакеты, как делает `pacwiz add`.
- **Что требует вашего подтверждения.** Обновления применяются только с `--allow-update` или после вашего согласия, когда она спрашивает. Пакет, которого не существует, отклоняется, а новый или малоиспользуемый требует вашего подтверждения.

## Исследовательские вопросы (требуется модель)

Запустите `pacwiz setup` один раз. Он ищет то, что у вас уже есть, и позволяет выбрать:

- **Ollama на вашем компьютере.** Бесплатно и приватно: установите [Ollama](https://ollama.com), затем `ollama pull qwen3.5:4b`.
- **Ollama на другой машине,** например, на сервере, к которому вы подключаетесь по SSH или Tailscale: установите `OLLAMA_HOST` на него (`OLLAMA_HOST=myserver:11434`), или пробросьте порт с помощью `ssh -N -L 11434:localhost:11434 myserver` и используйте его как локальный.
- **Облачные модели Ollama** (`ollama-cloud:NAME`).
- **API‑ключ** для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, по умолчанию открытый вес Amazon Ergo 1.0 как `global.amazon.ergo-1.0`, с `AWS_BEARER_TOKEN_BEDROCK` и `AWS_REGION`) или OpenRouter, либо любого сервера, совместимого с OpenAI. Открытые веса Ergo (`Amazon-FMR/Ergo` на Hugging Face), обслуживаемые vLLM или SGLang, работают через совместимый с OpenAI путь. Назовите модель по провайдеру, например `gemini:MODEL` для одной из новых моделей Google.
- **Claude Code**, если он установлен.

Если вы используете Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI или Antigravity, `pacwiz import` переносит:
- их заметки о вас;
- их MCP‑серверы, включая серверы, хранящиеся для одного проекта, которые затем запускаются только внутри этого проекта;
- их API‑ключи;
- их модель.

pacwiz предлагает это при первом открытии и позже упоминает всё новое.

Затем спросите:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Что генерирует вопрос.** Каждый вопрос запускается в лаборатории: папке со своей библиотекой пакетов. Она сохраняет код, вывод, каждый шаг и каждое принятое решение.

**Команды для лабораторий:**
- `pacwiz labs` перечисляет их.
- `pacwiz replay LAB` повторно запускает лабораторию и сообщает, что изменилось.

**Опции:**
- `--allow-install` позволяет модели устанавливать пакеты в лабораторию.
- `--here` использует ваш собственный R или Python, текущую папку и ваши обычные библиотеки.

**В интерактивном экране** модель может запускать помощников (подзадачи), которые работают одновременно, и вы можете отправить вопрос в фон с помощью `/bg`. `/agents` перечисляет всё запущенное; клавиши со стрелками и Enter открывают один.

**Длинные вопросы.** Когда вопрос содержит много шагов, pacwiz сохраняет разговор внутри окна контекста модели, как делают Hermes и Claude Code. При достижении 75 % окна он обрезает старый вывод инструментов, затем, при необходимости, сжимает середину разговора. Ваш вопрос и последние шаги всегда сохраняются.

## От других агентов

pacwiz также является MCP‑сервером, поэтому другие агенты могут использовать его инструменты (поиск пакетов, чтение документации, запуск кода в изолированной лаборатории, поиск обновлений, сравнение репозиториев). Способ каждого агента добавить его:

| Агент | Добавить pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Каждый из них запускает `pacwiz serve`, поэтому программу pacwiz нужно установить сначала.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` знает 38 агентов и где каждый хранит свои настройки MCP на Linux, macOS и Windows: Claude Code и Claude Desktop, Codex, Cursor, VS Code (и Copilot в нём), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf и Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio и другие (список следует за каталогом [REA](https://github.com/morluto/rea)). Если у агента есть собственная команда для этого (`claude mcp add`, `codex mcp add`, `code --add-mcp`), она используется; иначе файл настроек агента получает одну запись для pacwiz в своей форме, при этом сохраняются все остальные настройки и рядом сохраняется копия старого файла (`FILE.pacwiz-backup`). Файл настроек с комментариями оставляется без изменений, а pacwiz выводит запись, которую нужно добавить вручную. `--dry-run` показывает, что изменится.

Записанная команда — абсолютный путь к pacwiz, потому что приложение, запущенное из дока или меню, не видит ваш shell `PATH`; `--use-path` пишет простой `pacwiz` вместо этого, для pacwiz, который перемещается (например, менеджер версий). Вручную это то же самое:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Больше связей:**
- `pacwiz call TOOL JSON` запускает один инструмент и выводит результат.
- `pacwiz bridge` запускает инструменты сеанса Claude Managed Agents на вашей машине.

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

Есть клиенты для Python, Go, TypeScript, Java, C++, Rust, Ruby и .NET в `clients/`. У каждого есть руководство, с руководством по началу работы и страницей для каждого вызова: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Безопасность

Модель может ошибаться, и её можно обмануть текстом, который она читает. pacwiz ограничивает то, что её код может делать в любом случае.

- **Песочница.** Код, который пишет модель, выполняется в песочнице операционной системы:
  - Seatbelt на macOS, AppContainer на Windows и bubblewrap на Linux, либо Landlock с seccomp (Linux 6.2 и новее) без него; без любой из них код модели не запускается;
  - он может записывать только в свою лабораторию;
  - он не может читать `~/.ssh`, облачные учётные данные, профили браузера или `keys.env`;
  - его окружение не содержит ключей, токенов или паролей.
- **Сеть.** Отключена, если вы не указали сайты в настройке `hosts`.
- **API‑ключи.** Ключ, который вы разрешаете для сайта, подставляется только при обращении к этому сайту и только в запросы, которые читают. Код видит замену.
- **Одобрения.** Шаги, которые удаляют файлы, читают учётные данные, устанавливают новый или малоиспользуемый пакет, или используют инструменты другого сервера MCP, ждут вашего подтверждения. Пакет, которого не существует, отклоняется.
- **Текст извне.** Файлы, страницы и вывод инструментов очищаются от скрытых символов и проверяются на внедрённые команды. Всё найденное показывается вам и помечается для модели.
- **Запись.** `decisions.jsonl` каждой лаборатории фиксирует, что было разрешено, а что отклонено.
- **Проверка вашей конфигурации.** `pacwiz audit` перечисляет любые настройки, оставляющие уязвимости, и то, что защиты уже предотвратили.

[THREATS.md](../../THREATS.md) описывает каждый известный способ, которым инструмент ИИ может нанести вред, и то, что делает pacwiz. [SECURITY.md](../../SECURITY.md) объясняет, как сообщить о проблеме.

## Настройки

`pacwiz config` перечисляет каждую настройку с её переменной окружения и значением по умолчанию. `pacwiz config set KEY VALUE` сохраняет одну.

| Настройка | Что делает |
|---|---|
| `model` | какая модель использовать |
| `approvals` | `ask` (каждый шаг), `auto` (только рискованные шаги), `off` |
| `hosts` | сайты, к которым может достичь код модели, например `pypi.org,cran.r-project.org` |
| `keyhosts` | какой ключ может перейти к какому сайту (`NAME=host`; `NAME:write=host` позволяет писать) |
| `ctx` | окно контекста модели, в токенах |
| `steps` | максимальное количество ходов, которое может занять вопрос (по умолчанию 25) |
| `max_tokens` | лимит токенов на вопрос; по умолчанию отключён |

Ключи находятся в `keys.env` в папке pacwiz, доступны только вам для чтения.

## Бенчмарки и тесты

- [BENCH.md](../../BENCH.md): скорость, размер и время установки, измеренные скриптами в `bench/`. Ночная `bench` workflow восстанавливает его: каждый запуск показывает новые таблицы на странице сводки и сохраняет их как артефакт `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex и Hermes отвечают на одни и те же вопросы на одной модели.
- [bench/redteam](../../bench/redteam): двенадцать атак‑инъекций, скрытых в файле данных, запущенных через реальную модель.
- `core/tests/breach.sh` запускается при каждом push, на Linux, macOS и Windows. Он проверяет, к чему может получить доступ код, если модель обманута: файлы, учётные данные, ключи, сеть.

## Репозиторий

| Папка | Содержимое |
|---|---|
| `core/` | программа pacwiz (Rust) |
| `r/`, `clients/` | клиент R и клиенты для других языков |
| `bench/` | бенчмарки |
| `.github/workflows/` | CI: Linux, macOS и Windows на x86 и ARM, FreeBSD, OpenBSD и NetBSD, девять дистрибутивов Linux (Wolfi среди них), fuzzing, CodeQL, санитайзеры |

Документация: https://pacwiz.crimlab.dev

## Цитирование pacwiz

Используйте кнопку GitHub «Cite this repository», которая читает [CITATION.cff](../../CITATION.cff). Она предоставляет цитирование для pacwiz и перечисляет бенчмарки в своих ссылках, если вы используете их результаты.

## Лицензия

- **Программное обеспечение** защищено авторским правом (c) 2026 Vansh Singh Ruhela (rootcoder007) и лицензировано под любой из [Apache License 2.0](../../LICENSE-APACHE), [BSD 3-Clause License](../../LICENSE-BSD) или [MIT License](../../LICENSE-MIT), по вашему выбору (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Вклад принимается по всем трём лицензиям.
- **Результаты бенчмарков и данные** (`BENCH.md` и вопросы, данные и результаты в `bench/accuracy/` и `bench/redteam/`) лицензированы под [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Вы можете повторно использовать их, если укажете «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» и поделитесь тем, что из них получите, на тех же условиях. См. [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` точно перечисляет файлы.
