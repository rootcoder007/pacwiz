<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · **Українська** · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Українська: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 4097a604fa9c9b70 -->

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

pacwiz встановлює та оновлює пакети для семи мов, стежить за копіями ваших git‑репозиторіїв і, якщо ви надасте йому модель, відповідає на дослідницькі питання, виконуючи код у пісочниці.

Менеджер пакетів працює самостійно, без ШІ. За допомогою моделі ви також можете запитати його простими словами: встановити ці пакети, що застаріло, оновити ці менеджери.

## Розростання репозиторіїв і що pacwiz робить з цим

Кодуючі агенти вільно клонують, копіюють і додають worktrees, і один і той самий проєкт опиняється у багатьох папках і на кількох машинах. На ноутбуці, на якому розробляється pacwiz, `pacwiz repos` знайдено, 2026-12-09:

| | |
|---|---|
| проєкти | 49 |
| копії їх (клони, скопійовані папки, worktrees) | 258 |
| worktrees | 151 |
| найбільша кількість копій одного проєкту | 60 |
| копії, що містять коміти, які ніколи не були запушені | 104 |
| копії, що відстають від їх remote | 128 |
| запасні копії, які не мають нічого, чого не має головна | 83 |

Робота, виконана в копії, що відстає, може скасувати, при push, роботу, вже на GitHub; робота, залишена в запасній копії, легко втрачається. pacwiz тримає це під контролем:

- `pacwiz repos` групує кожну копію за її першим комітом, називає головну і вказує для кожної, чи вона актуальна, відстає, містить незапушені коміти або змінені файли, чи є запасною.
- `pacwiz repos check --push` повертає код 1 у копії, з якої ризиковано пушити, а `pacwiz repos guard` встановлює цю перевірку як pre‑push hook; `pacwiz repos check hook` робить те ж саме для Claude Code hook, тому агент зупиняється перед тим, як пушити зі застарілої копії.
- `pacwiz repos sync --apply` швидко оновлює головні копії; `pacwiz repos tidy --apply` переміщує запасні копії в атріум і ніколи їх не видаляє.
- `pacwiz repos --on laptop,server` робить те ж саме між машинами, через ssh.
- Модель має це як інструмент `repos` і викликає його перед commit або push, коли не впевнена, яка папка є справжнім репозиторієм.

## Використання

- **Налаштуйте проєкт у кількох мовах одночасно.** `pacwiz add fixest pypi:polars npm:typescript` встановлює кожен пакет там, де його очікує відповідна мова, разом із залежностями.
- **Тримайте всю машину в актуальному стані.** `pacwiz up` запитує у 24 відомих менеджерів пакетів, що застаріло (Homebrew, apt, apk, npm, uv, cargo, R, winget та Scoop серед них), і перевіряє git‑клонування та встановлення з GitHub, які не відстежуються жодним менеджером. `pacwiz up --apply` оновлює їх.
- **Припиніть роботу в неправильній копії репозиторію.** При однаковому проєкті, клонованому в кількох місцях, `pacwiz repos` вказує, яка копія актуальна, а які відстають або містять непушені зміни. `pacwiz repos guard` додає перевірку, що блокує push зі старої копії. `pacwiz repos --on laptop,server` порівнює копії на кількох машинах через ssh і повідомляє, яка машина має найновішу.
- **Перевірте статистичне твердження реальним кодом.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` має модель, яка виконує обидва і відповідає числами та кодом, що їх створив. Кожен крок зберігається, і `pacwiz replay` запускає його знову після оновлення пакету, щоб показати, що змінилося.
- **Надайте рецензенту середовище, а не лише відповідь.** `pacwiz export LAB` записує, який кожен крок питання завантажив, з точними версіями (`renv.lock`, `requirements.txt`, `package.json`), самі кроки, `run.sh` та Dockerfile, щоб результат можна було відновити і повторно запустити без pacwiz.
- **Аналізуйте файл даних, не передаючи свою машину моделі.** `pacwiz aye --data survey.csv "..."` запускає код моделі у пісочниці: він записує лише у свою лабораторію, не може читати ваші облікові дані і не звертається до жодного веб‑сайту, який ви не дозволили.
- **Перевірте назву перед публікацією.** `pacwiz name mylib` запитує одночасно 33 реєстри та дистрибутиви (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub тощо) і повідомляє, де назва зайнята, а де вільна. Реєстр, який не відповідає, позначається як такий, а не як вільний.
- **Читайте будь-яку базу даних.** `pacwiz db TARGET` перераховує, описує та виконує запити до SQLite, PostgreSQL, MySQL і MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, файлів Parquet/CSV/JSON та ArcticDB, кожен через свій драйвер, лише для читання, у пісочниці; модель отримує те ж, що і інструмент db. DuckDB використовується замість PostgreSQL і MySQL, коли їх драйвер не встановлюється.
- **Використовуйте його у вашому редакторі.** `pacwiz editor install nvim` додає :Pacwiz (запит, з вибором), :PacwizRun (буфер у пісочній лабораторії) та звіти до Neovim; `pacwiz editor install obsidian VAULT` дозволяє нотатці Obsidian запитувати pacwiz і виконувати її блоки коду, відповіді зберігаються в нотатці.
- **Виправте відомі вразливості перед випуском.** `pacwiz vulns` перевіряє кожну залежність (Rust, npm, R, Python, Go) проти OSV.dev, який збирає рекомендації GitHub, CVE NVD та бази даних кожної екосистеми, і повідомляє кожну з її CVE, серйозністю, CWE, чи дозволяє вона атакувальнику виконати код (RCE), та версію, що виправляє її. `pacwiz vulns --fix` встановлює ці версії за допомогою інструментів проєкту (у середовище проєкту, а не у вашу систему) і перевіряє знову, доки нічого не залишиться. Він завершується з ненульовим кодом, поки залишилася хоча б одна, тож CI може блокувати на цьому; модель має його як інструмент vulns. Відомі означає опубліковані: недокументована вразливість не входить у жодну базу даних.
- **Перевірте ліцензії, від яких ви залежите.** `pacwiz license` читає, під якою ліцензією знаходиться кожна залежність (Rust, npm, R, Python), повідомляє, які підходять до вашої ліцензії, які переведуть всю програму під GPL, які конфліктують, і які ліцензії ви могли б взяти; `pacwiz license Apache-2.0 in GPL-2.0-only` відповідає на одне питання. Він завершується з ненульовим кодом при конфлікті, тож CI може блокувати на цьому. Він читає назви ліцензій, а не тексти: він знаходить питання, це не юридична порада.
- **Надайте іншим агентам ті ж інструменти безпечно.** `pacwiz serve` пропонує інструменти pacwiz для Claude Code, Codex, Cursor та будь‑якого клієнта MCP, з тією ж пісочницею та тими ж перевірками тексту ззовні. У зворотному напрямку, `pacwiz mcp add rea` надає моделі pacwiz інструменти зворотного інжинірингу REA](https://github.com/morluto/rea), а `pacwiz mcp add sculta` інструменти 3D‑моделювання Sculta](https://github.com/wrong-nebula/sculta); будь‑який сервер MCP можна додати таким же способом.

## Вимоги

| | |
|---|---|
| **Системи** | Linux (x86_64, aarch64; glibc або musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): готові збірки. FreeBSD, OpenBSD та NetBSD: збираються з джерела інсталятором (CI збирає та тестує всі три). |
| **Пісочниця** | Нічого не потрібно встановлювати на macOS (Seatbelt), Windows (AppContainer) або Linux 5.13 і новіше (Landlock і seccomp). На Linux також bubblewrap, якщо код моделі має доступ до сайтів у вашому `hosts` налаштуванні, або якщо ядро старіше. На Windows доступ до дозволених сайтів потребує одноразового виключення loopback, яке вимагає прав адміністратора. |
| **Модель** (лише для запитань) | Ollama, на вашому комп'ютері або іншому; або API‑ключ для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse або OpenRouter; або Claude Code. Менеджер пакетів, `repos`, `name`, `license`, `vulns` та `db` нічого не потребує. |
| **Мови** (лише ті, які ви використовуєте) | R 4.1+; Python 3.9+ (uv прискорює встановлення); Node.js 22.6+ (TypeScript працює нативно з 22.6); Go; Rust; Java (JDK, для проксі‑агента); Ruby. `git` для `pacwiz repos`, `ssh` для `--on`. |
| **Клієнти** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, кожен з програмою pacwiz на `PATH`. |
| **Збірка з джерела** | Rust 1.88+ (`cargo`), та `git` або інструмент завантаження. |

`pacwiz doctor` повідомляє, що він знайшов на вашому комп'ютері.

## Встановлення

macOS та Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Немає curl? Те саме з wget (також працює busybox), і інсталятор потім завантажує за допомогою wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

З `cmd`, або коли скрипти не можуть запускатися з конвеєра (`curl.exe` постачається з Windows 10 і новішими):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Вручну, без жодного інструменту завантаження:** візьміть файл для вашої системи з [найновішої збірки](https://github.com/rootcoder007/pacwiz/releases/tag/dev) у браузері (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` тощо), разом із його `.sha256`, перевірте його (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` на macOS, `Get-FileHash` на Windows), зробіть його виконуваним (`chmod +x`) і розмістіть його у вашому `PATH` як `pacwiz`. Кожен файл також має пакет Sigstore (`.sigstore.json`) для `cosign verify-blob`.

**З вихідного коду** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux та Omarchy: PKGBUILD знаходиться в [packaging/community/aur](../../packaging/community/aur). CI збирає його, встановлює та запускає при кожній зміні.

**Що роблять інсталятори.** Кожен завантажує збірку для вашої системи та перевіряє її SHA‑256 перед встановленням:
- macOS та Linux: у `~/.local/bin`;
- Windows: у `%LOCALAPPDATA%\pacwiz\bin`, який додається до вашого PATH.

Поки що немає релізу, тому використовується найновіша збірка головної гілки.

**Пісочниця не потребує нічого встановленого** на macOS, Windows або Linux 5.13 і новіших. У Linux pacwiz використовує власні Landlock та seccomp ядра. Встановіть також bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` або `pacman -S bubblewrap`), якщо код моделі має доступ до сайтів у вашому налаштуванні `hosts`, або якщо ваше ядро старіше.

**Щоб перевірити, що pacwiz може використовувати на вашій машині,** виконайте `pacwiz doctor`.

**Щоб видалити,** видаліть бінарник і його теку, якщо ви також хочете видалити ваші лабораторії та налаштування:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Після першого випуску

Нічого ще не опубліковано. Кожен випуск буде надходити до цих пунктів, згідно з робочими процесами випуску в цьому репозиторії (`release.yml`, `publish.yml`, які виконують dry‑run для кожного каналу перед цим):

| де | що | як ви будете встановлювати |
|---|---|---|
| GitHub Releases | програма для всіх систем, з SHA‑256, підписами Sigstore, SBOM та походженням SLSA | встановлювачі вище |
| Homebrew | програма (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | програма та клієнт Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | клієнт Python | `pip install pacwiz` |
| npm | клієнт TypeScript | `npm install pacwiz` |
| Go | клієнт Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | клієнт Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | клієнт Ruby | `gem install pacwiz` |
| NuGet | клієнт .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | клієнт R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | образ Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | репозиторій на build.opensuse.org |
| Scoop, winget | Windows (маніфести створює `publish.yml` і надсилаються під час випуску) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (пакет готується, як і пакет noqtis, для дзеркал T2 на crimlab.dev та noqtis.dev) | `t2 install pacwiz` |

## Менеджер пакетів (модель не потрібна)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** запускає власні команди оновлення менеджерів пакетів, по одній. Менеджери, які потребують прав root, виводяться для вашого запуску, а pacwiz їх не виконує.

**`pacwiz repos`** читає гілки, робочі дерева, сховища та індексовані, змінені та не відстежувані файли кожної копії. Вона ніколи не виконує fetch, якщо ви не попросите (`pacwiz repos sync --apply`).

### Те саме, з моделлю

У моделі також є інструменти менеджера пакетів: `find` (пошук у реєстрах), `install`, `updates` (що застаріло), `update` та `repos`. Питайте простими словами:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Куди встановлюються пакети.** Без `--here` модель встановлює у лабораторію питання, а ваші власні бібліотеки залишаються як є. З `--here` вона встановлює там, де зазвичай знаходяться пакети, як це робить `pacwiz add`.
- **Що потребує вашого підтвердження.** Вона застосовує оновлення лише за допомогою `--allow-update` або після того, як ви скажете «так», коли вона запитає. Пакет, якого не існує, відхиляється, а новий або мало використовуваний потребує вашого підтвердження.

## Дослідницькі питання (потрібна модель)

Запустіть `pacwiz setup` один раз. Він шукає те, що у вас вже є, і дозволяє вибрати:

- **Ollama на вашому комп'ютері.** Безкоштовно та приватно: встановіть [Ollama](https://ollama.com), потім `ollama pull qwen3.5:4b`.
- **Ollama на іншому комп'ютері,** наприклад на сервері, до якого ви підключаєтеся через SSH або Tailscale: встановіть `OLLAMA_HOST` до нього (`OLLAMA_HOST=myserver:11434`), або переадресуйте порт за допомогою `ssh -N -L 11434:localhost:11434 myserver` і використовуйте його, ніби він локальний.
- **Хмарні моделі Ollama** (`ollama-cloud:NAME`).
- **API‑ключ** для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) або OpenRouter, або будь‑якого сервера, сумісного з OpenAI. Назвіть модель за провайдером, наприклад `gemini:MODEL` для однієї з нових моделей Google.
- **Claude Code**, якщо він встановлений.

Якщо ви використовуєте Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI або Antigravity, `pacwiz import` переносить:
- їхні нотатки про вас;
- їхні MCP‑сервери, включаючи сервери, збережені для одного проєкту, які потім запускаються лише в межах цього проєкту;
- їхні API‑ключі;
- їхню модель.

pacwiz пропонує це під час першого відкриття і пізніше повідомляє про будь‑які новинки.

Потім запитайте:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Що створює питання.** Кожне питання виконується в лабораторії: папці зі своєю бібліотекою пакетів. Вона зберігає код, вивід, кожен крок і кожне рішення, прийняте щодо нього.

**Команди для лабораторій:**
- `pacwiz labs` перелічує їх.
- `pacwiz replay LAB` запускає лабораторію знову і повідомляє, що змінилося.

**Опції:**
- `--allow-install` дозволяє моделі встановлювати пакети в лабораторію.
- `--here` використовує ваш власний R або Python, поточну папку та ваші звичні бібліотеки.

**На інтерактивному екрані,** модель може запускати помічники (підзадачі), які працюють одночасно, і ви можете відправити питання у фон за допомогою `/bg`. `/agents` перелічує все, що працює; клавіші зі стрілками та Enter відкривають один.

**Довгі питання.** Коли питання має багато кроків, pacwiz зберігає розмову всередині вікна контексту моделі, як це роблять Hermes і Claude Code. При 75 % заповнення вікна він обрізає старий вивід інструментів, а потім стискає середину розмови, якщо потрібно. Ваше питання та останні кроки завжди зберігаються.

## Від інших агентів

pacwiz також є сервером MCP, тому інші агенти можуть користуватися його інструментами (шукати пакети, читати документацію, запускати код у пісочничій лабораторії, знаходити оновлення, порівнювати репозиторії):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Більше з’єднань:**
- `pacwiz call TOOL JSON` запускає один інструмент і виводить результат.
- `pacwiz bridge` запускає інструменти сесії Claude Managed Agents на вашому комп'ютері.

## З R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Без remotes або pak, базовий R це робить:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

У `clients/` є клієнти для Python, Go, TypeScript, Java, C++, Rust, Ruby та .NET. Кожен має посібник, з керівництвом для початку роботи та сторінкою для кожного виклику: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Безпека

Модель може помилятись і її можна обдурити текстом, який вона читає. pacwiz обмежує те, що її код може робити в будь‑якому випадку.

- **Пісочниця.** Код, який пише модель, виконується у пісочниці операційної системи:
  - Seatbelt на macOS, AppContainer на Windows та Landlock з seccomp на Linux (bubblewrap, коли код може досягати дозволених сайтів, або ядро старіше 5.13);
  - він може записувати лише у свою лабораторію;
  - він не може читати `~/.ssh`, хмарні логіни, профілі браузера або `keys.env`;
  - його середовище не містить жодного ключа, токену чи пароля.
- **Мережа.** Вимкнено, якщо ви не вкажете сайти у налаштуванні `hosts`.
- **API‑ключі.** Ключ, який ви дозволяєте для сайту, підміняється лише під час запиту до цього сайту і лише у запитах, що читають. Код бачить лише замінник.
- **Згоди.** Кроки, які видаляють файли, читають облікові дані, встановлюють новий або мало використовуваний пакет, або використовують інструменти іншого сервера MCP, чекають вашого підтвердження. Пакет, якого не існує, відхиляється.
- **Текст зовні.** Файли, сторінки та вивід інструментів очищуються від прихованих символів і перевіряються на наявність ін’єкованих команд. Все знайдене показується вам і позначається для моделі.
- **Запис.** `decisions.jsonl` кожної лабораторії записує, що було дозволено, а що відхилено.
- **Перевірка вашої конфігурації.** `pacwiz audit` перелічує будь‑яке налаштування, яке залишає вразливість, і що захисти вже зупинили.

[THREATS.md](../../THREATS.md) проходить кожен відомий спосіб, яким інструмент ШІ може завдати шкоди, і що pacwiz робить у цьому випадку. [SECURITY.md](../../SECURITY.md) пояснює, як повідомити про проблему.

## Налаштування

`pacwiz config` перераховує кожне налаштування з його змінною середовища та значенням за замовчуванням. `pacwiz config set KEY VALUE` зберігає одне.

| Налаштування | Що робить |
|---|---|
| `model` | яка модель використовується |
| `approvals` | `ask` (кожен крок), `auto` (лише ризиковані кроки), `off` |
| `hosts` | сайти, до яких може дістатися код моделі, наприклад `pypi.org,cran.r-project.org` |
| `keyhosts` | який ключ може перейти до якого сайту (`NAME=host`; `NAME:write=host` дозволяє записувати) |
| `ctx` | вікно контексту моделі, у токенах |
| `steps` | максимальна кількість ходів, яку може зайняти питання (за замовчуванням 25) |
| `max_tokens` | обмеження токенів на питання; вимкнено за замовчуванням |

Ключі зберігаються у `keys.env` у папці pacwiz, доступні лише вам.

## Бенчмарки та тести

- [BENCH.md](../../BENCH.md): швидкість, розмір та час встановлення, виміряні скриптами у `bench/` і оновлюються після кожного пуша в main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex та Hermes відповідають на ті ж питання в тій же моделі.
- [bench/redteam](../../bench/redteam): дванадцять ін’єкційних атак, схованих у файлі даних, запущених через реальну модель.
- `core/tests/breach.sh` запускається при кожному пуші, на Linux, macOS та Windows. Він перевіряє, до чого може дістатися код, якщо модель обдурена: файли, облікові дані, ключі, мережа.

## Репозиторій

| Папка | Вміст |
|---|---|
| `core/` | програма pacwiz (Rust) |
| `r/`, `clients/` | клієнт R та клієнти для інших мов |
| `bench/` | бенчмарки |
| `.github/workflows/` | CI: Linux, macOS і Windows на x86 та ARM, FreeBSD, OpenBSD і NetBSD, дев'ять дистрибутивів Linux (серед них Wolfi), fuzzing, CodeQL, санітайзери |

Документація: https://pacwiz.crimlab.dev

## Citing pacwiz

Використайте кнопку GitHub «Cite this repository», яка читає [CITATION.cff](../../CITATION.cff). Вона надає бібліографічне посилання для pacwiz і, якщо ви використовуєте їх результати, перелічує бенчмарки у своїх посиланнях.

## Ліцензія

- **Програмне забезпечення** захищене авторським правом (c) 2026 Vansh Singh Ruhela (rootcoder007) і ліцензоване за будь‑якою з [Apache License 2.0](../../LICENSE-APACHE), [BSD 3‑Clause License](../../LICENSE-BSD) або [MIT License](../../LICENSE-MIT), на ваш вибір (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Внески приймаються за всіма трьома.
- **Результати бенчмарків та дані** (`BENCH.md` і питання, дані та результати у `bench/accuracy/` і `bench/redteam/`) ліцензовані під [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Ви можете повторно їх використовувати, якщо вкажете «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» і поділитесь створеним вами матеріалом на тих самих умовах. Дивіться [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` перераховує файли точно.
