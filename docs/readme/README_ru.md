<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · **Русский** · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Русский: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 12f4cde8143b8c44 -->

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

pacwiz устанавливает и обновляет пакеты для семи языков, отслеживает копии ваших git‑репозиториев и, если вы предоставите ему модель, отвечает на исследовательские вопросы, выполняя код в песочнице.

Менеджер пакетов работает самостоятельно, без ИИ. С моделью вы также можете задавать ему простые запросы: установить эти пакеты, что устарело, обновить эти менеджеры.

## Репозиторный разброс и что pacwiz делает с этим

Кодирующие агенты свободно клонируют, копируют и добавляют worktree, и один и тот же проект оказывается во множестве папок и на нескольких машинах. На машине, где разрабатывается pacwiz, найдено `pacwiz repos` 2026‑12‑09:

| | |
|---|---|
| проекты | 49 |
| копий их (клоны, скопированные папки, worktree) | 258 |
| worktree | 151 |
| наибольшее количество копий одного проекта | 60 |
| копии, содержащие коммиты, которые никогда не были отправлены | 104 |
| копии, отстающие от удалённого | 128 |
| лишние копии, в которых нет того, чего не хватает основной | 83 |

Работа, выполненная в отстающей копии, может отменить при push уже находящуюся на GitHub работу; работа, оставленная в лишней копии, легко теряется. pacwiz держит это под контролем:

- `pacwiz repos` группирует каждую копию по её первому коммиту, именует основную и указывает для каждой, является ли она текущей, отстающей, содержит непушенные коммиты или изменённые файлы, либо является лишней.
- `pacwiz repos check --push` выходит с кодом 1 в копии, из которой рискованно выполнять push, а `pacwiz repos guard` устанавливает эту проверку как pre‑push hook; `pacwiz repos check hook` делает то же самое для хука Claude Code, поэтому агент останавливается, прежде чем выполнить push из устаревшей копии.
- `pacwiz repos sync --apply` fast‑forward’ит основные копии; `pacwiz repos tidy --apply` перемещает лишние копии в чердак и никогда их не удаляет.
- `pacwiz repos --on machine1,machine2` делает то же самое между машинами через ssh.
- Модель имеет его как инструмент `repos` и вызывает его перед коммитом или push, когда не уверена, какая папка является реальным репозиторием.

## Использования

- **Настройте проект сразу на нескольких языках.** `pacwiz add fixest pypi:polars npm:typescript` устанавливает каждый пакет там, где его язык ожидает, вместе с зависимостями. Пакет, уже присутствующий, но более старый, чем его последняя версия (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems), обновляется, и pacwiz сообщает об этом, вместо того чтобы оставлять старую копию из‑за того, что что‑то уже установлено. Их зависимости, у которых есть более новая версия (R и Python), также перечисляются и предлагаются; `pacwiz add --deps` обновляет их без запроса.  
- **Поддерживайте всю машину в актуальном состоянии.** `pacwiz up` запрашивает у 24 известных ему менеджеров пакетов, что устарело (Homebrew, apt, apk, npm, uv, cargo, R, winget и Scoop среди прочих), и проверяет git‑клоны и установки с GitHub, которые не отслеживаются менеджером. `pacwiz up --apply` обновляет их.  
- **Перестаньте работать в неправильной копии репозитория.** При наличии одного и того же проекта, клонированного в нескольких местах, `pacwiz repos` указывает, какая копия актуальна, а какие отстают или содержат непушенные изменения. `pacwiz repos guard` добавляет проверку, которая блокирует push из устаревшей копии. `pacwiz repos --on machine1,machine2` сравнивает копии на нескольких машинах через ssh и сообщает, какая машина имеет новейшую версию.  
- **Проверьте статистическое утверждение реальным кодом.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` запускает модель и отвечает цифрами и кодом, который их создал. Каждый шаг сохраняется, а `pacwiz replay` запускает его снова после обновления пакета, чтобы показать, что изменилось.  
- **Передайте рецензенту окружение, а не только ответ.** `pacwiz export LAB` фиксирует, какие шаги вопроса были загружены, с точными версиями (`renv.lock`, `requirements.txt`, `package.json`), сами шаги, `run.sh` и Dockerfile, чтобы результат можно было восстановить и запустить заново без pacwiz.  
- **Анализируйте файл данных, не отдавая свою машину модели.** `pacwiz aye --data survey.csv "..."` запускает код модели в песочнице: он пишет только в свою лабораторию, не может читать ваши учётные данные и не обращается к сайтам, которые вы не разрешили.  
- **Проверьте название перед публикацией.** `pacwiz name mylib` запрашивает сразу 33 реестра и дистрибутива (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub и др.) и сообщает, где имя занято, а где свободно. Реестр, который не отвечает, отмечается как не отвечающий, а не как свободный.  
- **Читайте любую базу данных.** `pacwiz db TARGET` перечисляет, описывает и делает запросы к SQLite, PostgreSQL, MySQL и MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, файлам Parquet/CSV/JSON и ArcticDB, каждый через свой драйвер, только для чтения, в песочнице; модель получает те же результаты, что и инструмент БД. DuckDB заменяет PostgreSQL и MySQL, если их драйвер не устанавливается.  
- **Используйте его из редактора.** `pacwiz editor install nvim` добавляет :Pacwiz (запрос с выбором), :PacwizRun (буфер в изолированной лаборатории) и отчёты в Neovim; `pacwiz editor install obsidian VAULT` позволяет заметке Obsidian задавать pacwiz и выполнять её блоки кода, ответы сохраняются в заметке.  
- **Исправляйте известные уязвимости перед выпуском.** `pacwiz vulns` проверяет каждую зависимость (Rust, npm, R, Python, Ruby, .NET, Go) против OSV.dev: что фиксируют lock‑файлы в текущей папке и во всех подпапках (Cargo.lock, package-lock.json, файлы requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), но не то, что установлено на этой машине. OSV.dev собирает рекомендации GitHub, CVE из NVD и базы данных каждого экосистемы; каждое обнаружение сопровождается CVE, уровнем тяжести, CWE, информацией о возможности выполнения кода атакующим (RCE) и версией, устраняющей проблему. `pacwiz vulns --fix` устанавливает эти версии с помощью собственных инструментов проекта (в окружение проекта, а не в систему) и проверяет снова, пока ничего не останется. При наличии оставшейся уязвимости процесс завершается с ненулевым кодом, чтобы CI могло блокировать сборку; модель использует его как инструмент vulns. «Известные» означают опубликованные: дефект, о котором никто не сообщил, не находится в любой базе данных.  
- **Проводите ревью R‑пакета так, как это делают рецензенты rOpenSci и CRAN.** `pacwiz review` запускает goodpractice (R CMD check, покрытие тестов построчно, сложность, линтеры lintr, проверку орфографии и рекомендации) и, для пакета, соответствующего статистическим стандартам rOpenSci (теги `@srrstats`), srr проверяет, что каждый стандарт учтён. Инструменты и зависимости пакета помещаются в собственную библиотеку pacwiz, актуальные версии, никогда не в вашу. При наличии чего‑то, требующего исправления, процесс завершается с ненулевым кодом, чтобы CI могло блокировать сборку. Тесты и примеры пакета запускаются, как вы: это для ваших собственных пакетов, поэтому модель не может вызвать этот инструмент.  
- **Проверьте лицензии ваших зависимостей.** `pacwiz license` определяет, под какой лицензией находится каждая зависимость (Rust, npm, R, Python), указывает, какие совместимы с вашей лицензией, какие переведут всю программу под GPL, какие конфликтуют, и какие лицензии вы могли бы принять; `pacwiz license Apache-2.0 in GPL-2.0-only` отвечает на один вопрос. При конфликте процесс завершается с ненулевым кодом, чтобы CI могло блокировать сборку. Он читает только названия лицензий, а не тексты: он формулирует вопросы, но не является юридической консультацией.  
- **Предоставляйте другим агентам те же инструменты безопасно.** `pacwiz serve` предлагает инструменты pacwiz для Claude Code, Codex, Cursor и любого клиента MCP, с той же песочницей и теми же проверками внешнего текста. В обратном направлении `pacwiz mcp add rea` дает модели pacwiz инструменты [REA](https://github.com/morluto/rea)'s reverse-engineering tools, и `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; любой сервер MCP можно добавить тем же способом.

## Требования

| | |
|---|---|
| **Системы** | Linux (x86_64, aarch64; glibc или musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): готовые сборки. FreeBSD, OpenBSD и NetBSD: собираются из исходного кода установщиком (CI собирает и тестирует все три). |
| **Песочница** | Ничего устанавливать не требуется на macOS (Seatbelt), Windows (AppContainer) или Linux 5.13 и новее (Landlock и seccomp). На Linux также нужен bubblewrap, если код модели должен обращаться к сайтам в вашей `hosts` настройке, или если ваше ядро старее. На Windows доступ к разрешённым сайтам требует одноразового исключения loopback, которое требует прав администратора. |
| **Модель** (только для вопросов) | Ollama, на вашем компьютере или другом; либо API‑ключ для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse или OpenRouter; либо Claude Code. Менеджеру пакетов, `repos`, `name`, `license`, `vulns` и `db` ничего не требуется. |
| **Языки** (только те, которые вы используете) | R 4.1+; Python 3.9+ (uv ускоряет установку); Node.js 22.6+ (TypeScript работает нативно, начиная с 22.6); Go; Rust; Java (JDK, для прокси‑агента); Ruby. `git` для `pacwiz repos`, `ssh` для `--on`. |
| **Клиенты** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, каждый с программой pacwiz на `PATH`. |
| **Сборка из исходного кода** | Rust 1.88+ (`cargo`), и `git` или инструмент загрузки. |

`pacwiz doctor` сообщает, что он нашёл на вашем компьютере.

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

Из `cmd`, или где скрипты могут не запускаться из конвейера (`curl.exe` поставляется с Windows 10 и новее):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Вручную, без какого-либо инструмента загрузки:** возьмите файл для вашей системы из [самой новой сборки](https://github.com/rootcoder007/pacwiz/releases/tag/dev) в браузере (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` и т.д.), вместе с его `.sha256`, проверьте его (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` на macOS, `Get-FileHash` на Windows), сделайте его исполняемым (`chmod +x`) и поместите его в ваш `PATH` как `pacwiz`. Каждый файл также имеет пакет Sigstore (`.sigstore.json`) для `cosign verify-blob`.

**Из исходного кода** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux и Omarchy: PKGBUILD находится в [packaging/community/aur](../../packaging/community/aur). CI собирает его, устанавливает и запускает при каждом изменении.

**Что делают установщики.** Каждый из них загружает сборку для вашей системы и проверяет её SHA‑256 перед установкой:
- macOS и Linux: в `~/.local/bin`;
- Windows: в `%LOCALAPPDATA%\pacwiz\bin`, который добавляется в ваш PATH.

Пока нет релиза, поэтому они берут самую новую сборку основной ветки.

**Песочнице ничего не требуется** на macOS, Windows или Linux 5.13 и новее. На Linux pacwiz использует собственные Landlock и seccomp ядра. Установите также bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` или `pacman -S bubblewrap`), если модельный код должен достичь сайтов в вашей настройке `hosts`, или если ваше ядро старее.

**Чтобы проверить, что pacwiz может использовать на вашей машине,** выполните `pacwiz doctor`.

**Чтобы удалить,** удалите бинарный файл и его папку, если вы хотите также избавиться от ваших лабораторий и настроек:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## После первого релиза

Ничего ещё не опубликовано. Каждый релиз будет доступен здесь, из рабочих процессов релиза в этом репозитории (`release.yml`, `publish.yml`, которые делают dry‑run для каждого канала перед этим):

| где | что | как вы установите |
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

**`pacwiz up --apply`** запускает собственные команды обновления менеджеров пакетов, по одной. Менеджеры, требующие root, выводятся для вашего запуска, но pacwiz их не запускает.

**`pacwiz repos`** читает ветки, рабочие деревья, stash‑и и файлы, находящиеся в staged, изменённые и неотслеживаемые. Он никогда не делает fetch, если вы не попросите (`pacwiz repos sync --apply`).

### То же самое, но с моделью

У модели тоже есть инструменты менеджера пакетов: `find` (поиск в реестрах), `install`, `updates` (что устарело), `update` и `repos`. Спросите простыми словами:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Куда устанавливаются пакеты.** Без `--here` модель устанавливает в лабораторию вопроса, а ваши собственные библиотеки остаются как есть. С `--here` она устанавливает туда, где обычно находятся пакеты, как делает `pacwiz add`.
- **Что требует вашего подтверждения.** Обновления применяются только с `--allow-update`, либо после вашего согласия, когда она спрашивает. Пакет, которого нет, отклоняется, а новый или редко используемый требует вашего подтверждения.

## Исследовательские вопросы (требуется модель)

Запустите `pacwiz setup` один раз. Он ищет то, что у вас уже есть, и позволяет выбрать:

- **Ollama на вашем компьютере.** Бесплатно и приватно: установите [Ollama](https://ollama.com), затем `ollama pull qwen3.5:4b`.
- **Ollama на другом компьютере,** например на сервере, к которому вы подключаетесь по SSH или Tailscale: задайте `OLLAMA_HOST` к нему (`OLLAMA_HOST=myserver:11434`), либо пробросьте порт с помощью `ssh -N -L 11434:localhost:11434 myserver` и используйте его как локальный.
- **Облачные модели Ollama** (`ollama-cloud:NAME`).
- **API‑ключ** для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) или OpenRouter, либо любого сервера, совместимого с OpenAI. Назовите модель по провайдеру, например `gemini:MODEL` для одной из новых моделей Google.
- **Claude Code**, если он установлен.

Если вы используете Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI или Antigravity, `pacwiz import` перенесёт:
- их заметки о вас;
- их MCP‑серверы, включая серверы, хранящиеся для одного проекта и запускающиеся только внутри этого проекта;
- их API‑ключи;
- их модель.

pacwiz предлагает это при первом открытии и позже упоминает любые нововведения.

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

**В интерактивном экране** модель может запускать помощников (подзадачи), которые работают одновременно, и вы можете отправить вопрос в фон с помощью `/bg`. `/agents` выводит всё запущенное; клавиши со стрелками и Enter открывают элемент.

**Длинные вопросы.** Когда вопрос содержит много шагов, pacwiz сохраняет разговор внутри окна контекста модели, как делают Hermes и Claude Code. При достижении 75 % окна он обрезает старый вывод инструментов, а затем сжимает середину разговора, если необходимо. Ваш вопрос и последние шаги всегда сохраняются.

## От других агентов

pacwiz также является MCP‑сервером, поэтому другие агенты могут использовать его инструменты (поиск пакетов, чтение документации, запуск кода в изолированной лаборатории, поиск обновлений, сравнение репозиториев):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` знает 38 агентов и где каждый хранит свои настройки MCP, на Linux, macOS и Windows: Claude Code и Claude Desktop, Codex, Cursor, VS Code (и Copilot в нём), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf и Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio и другие (список следует за [REA](https://github.com/morluto/rea)'s catalogue). Где у агента есть собственная команда для этого (`claude mcp add`, `codex mcp add`, `code --add-mcp`), она используется; иначе файл настроек агента получает одну запись для pacwiz в собственном формате этого файла, при этом все остальные настройки сохраняются, а копия старого файла сохраняется рядом (`FILE.pacwiz-backup`). Файл настроек с комментариями оставляется без изменений, и pacwiz выводит запись, которую нужно добавить вручную. `--dry-run` показывает, что изменилось.

Записанная команда — абсолютный путь к pacwiz, потому что приложение, запущенное из дока или меню, не видит ваш `PATH`; `--use-path` вместо этого записывает простой `pacwiz`, для pacwiz, который перемещается (например, менеджер версий). Вручную это то же самое:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Больше связей:**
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

Без remotes или pak базовый R справляется с этим:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

В `clients/` есть клиенты для Python, Go, TypeScript, Java, C++, Rust, Ruby и .NET. У каждого есть руководство, включающее руководство по началу работы и страницу для каждого вызова: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Безопасность

Модель может ошибаться, и её можно обмануть текстом, который она читает. pacwiz ограничивает то, что её код может делать в любом случае.

- **Песочница.** Код, который пишет модель, выполняется в песочнице операционной системы:
  - Seatbelt на macOS, AppContainer на Windows и Landlock с seccomp на Linux (bubblewrap, когда код может достичь разрешённых сайтов, или ядро старше 5.13);
  - может записывать только в свою лабораторию;
  - не может читать `~/.ssh`, облачные логины, профили браузера или `keys.env`;
  - его окружение не содержит ключей, токенов или паролей.
- **Сеть.** Отключена, если только вы не укажете сайты в настройке `hosts`.
- **API‑ключи.** Ключ, который вы разрешаете для сайта, подменяется только при обращении к этому сайту и только в запросах, которые читают. Код видит замену.
- **Одобрения.** Шаги, которые удаляют файлы, читают учётные данные, устанавливают новый или малоиспользуемый пакет, или используют инструменты другого сервера MCP, ждут вашего подтверждения. Пакет, которого не существует, отклоняется.
- **Текст извне.** Файлы, страницы и вывод инструментов очищаются от скрытых символов и проверяются на внедрённые команды. Всё найденное показывается вам и помечается для модели.
- **Запись.** `decisions.jsonl` каждой лаборатории фиксирует, что было разрешено, а что отклонено.
- **Проверка вашей конфигурации.** `pacwiz audit` перечисляет любые настройки, оставляющие уязвимости, и то, что защиты уже остановили.

[THREATS.md](../../THREATS.md) описывает каждый известный способ, которым AI‑инструмент может нанести вред, и то, что делает pacwiz. [SECURITY.md](../../SECURITY.md) объясняет, как сообщить о проблеме.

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

Ключи находятся в `keys.env` в папке pacwiz, доступные только вам.

## Бенчмарки и тесты

- [BENCH.md](../../BENCH.md): скорость, размер и время установки, измеренные скриптами в `bench/` и обновляемые после каждого пуша в main.  
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex и Hermes отвечают на одни и те же вопросы на одной модели.  
- [bench/redteam](../../bench/redteam): двенадцать атак‑инъекций, скрытых в файле данных, запускаемых через реальную модель.  
- `core/tests/breach.sh` запускается при каждом пуше, на Linux, macOS и Windows. Он проверяет, к чему может получить доступ код, если модель обманута: файлы, учётные данные, ключи, сеть.

## Репозиторий

| Папка | Содержимое |
|---|---|
| `core/` | программа pacwiz (Rust) |
| `r/`, `clients/` | клиент R и клиенты для других языков |
| `bench/` | бенчмарки |
| `.github/workflows/` | CI: Linux, macOS и Windows на x86 и ARM, FreeBSD, OpenBSD и NetBSD, девять дистрибутивов Linux (в том числе Wolfi), fuzzing, CodeQL, санитайзеры |

Документация: https://pacwiz.crimlab.dev

## Citing pacwiz

Use GitHub's "Cite this repository" button, which reads [CITATION.cff](../../CITATION.cff). It gives the citation for pacwiz, and lists the benchmarks under its references if you use their results.

## Лицензия

- **Программное обеспечение** защищено авторским правом (c) 2026 Vansh Singh Ruhela (rootcoder007) и лицензировано под любой из [Apache License 2.0](../../LICENSE-APACHE), [BSD 3‑Clause License](../../LICENSE-BSD) или [MIT License](../../LICENSE-MIT), на ваш выбор (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Вклад принимается под всеми тремя лицензиями.
- **Результаты и данные бенчмарков** (`BENCH.md` и вопросы, данные и результаты в `bench/accuracy/` и `bench/redteam/`) лицензированы под [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Вы можете повторно использовать их, если укажете «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» и поделитесь тем, что создали на их основе. См. [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` перечисляет файлы точно.
