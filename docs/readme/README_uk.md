<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · **Українська** · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Українська: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz встановлює та оновлює пакети для семи мов, відстежує копії ваших git‑репозиторіїв і, якщо ви надаєте йому модель, відповідає на дослідницькі питання, виконуючи код у пісочниці.

Менеджер пакетів працює самостійно, без ШІ. За допомогою моделі ви також можете запитати його простими словами: встановити ці пакети, що застаріло, оновити ці менеджери.

## Розростання репозиторіїв і те, що робить pacwiz

Кодуючі агенти вільно клонують, копіюють і додають worktrees, і один і той самий проєкт опиняється в багатьох папках і на кількох машинах. На машині, на якій розробляється pacwiz, `pacwiz repos` знайдено, 9‑12‑2026:

| | |
|---|---|
| проєкти | 49 |
| копії їх (клони, скопійовані папки, worktrees) | 258 |
| worktrees | 151 |
| найбільша кількість копій одного проєкту | 60 |
| копії, що містять коміти, які ніколи не були запушені | 104 |
| копії, що відстають від їх remote | 128 |
| запасні копії, без нічого, чого не має основна | 83 |

Робота, виконана в копії, що відстає, може скасувати, при push, роботу, вже розміщену на GitHub; робота, залишена в запасній копії, легко втрачається. pacwiz тримає це під контролем:

- `pacwiz repos` групує кожну копію за її першим комітом, називає головну і вказує для кожної, чи є вона актуальною, відстає, містить незапушені коміти або змінені файли, чи є запасною.
- `pacwiz repos check --push` завершує роботу з кодом 1 у копії, з якої ризиковано пушити, а `pacwiz repos guard` встановлює цю перевірку як pre‑push hook; `pacwiz repos check hook` робить те ж саме для Claude Code hook, тому агент зупиняється перед тим, як пушити зі застарілої копії.
- `pacwiz repos sync --apply` швидко просуває головні копії; `pacwiz repos tidy --apply` переміщує запасні копії в ател’є і ніколи їх не видаляє.
- `pacwiz repos --on machine1,machine2` робить те ж саме між машинами через ssh.
- Модель має це як інструмент `repos` і викликає його перед commit або push, коли не впевнена, яка папка є справжнім репозиторієм.

## Використання

- **Налаштуйте проєкт у кількох мовах одночасно.** `pacwiz add fixest pypi:polars npm:typescript` встановлює кожен пакет там, де його мова очікує, разом із залежностями. Пакет, який вже є, але старіший за найновіший випуск (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems), оновлюється, і pacwiz повідомляє про це, замість того, щоб залишати стару копію через встановлення чогось. Їхні залежності, які мають новіший випуск (R і Python), також перераховуються та пропонуються; `pacwiz add --deps` оновлює їх без запиту.
- **Тримайте всю машину в актуальному стані.** `pacwiz up` запитує у 24 менеджерів пакетів, які він знає, що застаріло (Homebrew, apt, apk, npm, uv, cargo, R, winget та Scoop серед них), і перевіряє git‑клонування та встановлення з GitHub, які не відстежуються жодним менеджером. `pacwiz up --apply` оновлює їх.
- **Припиніть роботу в неправильній копії репозиторію.** При однаковому проєкті, клонованому в кількох місцях, `pacwiz repos` вказує, яка копія актуальна, а які відстають або містять непушені зміни. `pacwiz repos guard` додає перевірку, що зупиняє push зі старої копії. `pacwiz repos --on machine1,machine2` порівнює копії на кількох машинах через ssh і повідомляє, яка машина має найновішу.
- **Перевірте статистичне твердження реальним кодом.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` має модель, яка запускає обидва і відповідає числами та кодом, що їх створив. Кожен крок зберігається, і `pacwiz replay` запускає його знову після оновлення пакету, щоб показати, що змінилося.
- **Надайте рецензенту середовище, а не лише відповідь.** `pacwiz export LAB` записує, який кожен крок питання завантажив, у точних версіях (`renv.lock`, `requirements.txt`, `package.json`), самі кроки, `run.sh` та Dockerfile, щоб результат можна було відновити і запустити знову без pacwiz.
- **Аналізуйте файл даних, не передаючи свою машину моделі.** `pacwiz aye --data survey.csv "..."` запускає код моделі у пісочниці: він записує лише у свою лабораторію, не може читати ваші облікові дані і не звертається до жодного веб‑сайту, який ви не дозволили.
- **Перевірте назву перед публікацією.** `pacwiz name mylib` запитує одночасно 33 реєстри та дистрибутиви (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub та інші) і повідомляє, де назва зайнята, а де вільна. Реєстр, який не відповідає, повідомляється як такий, а не як вільний.
- **Читайте будь-яку базу даних.** `pacwiz db TARGET` перераховує, описує та запитує SQLite, PostgreSQL, MySQL і MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, файли Parquet/CSV/JSON та ArcticDB, кожен через свій драйвер, лише для читання, у пісочниці; модель отримує те ж, що інструмент db. DuckDB замінює PostgreSQL і MySQL, коли їх драйвер не встановлюється.
- **Використовуйте його у вашому редакторі.** `pacwiz editor install nvim` додає :Pacwiz (запит, з вибором), :PacwizRun (буфер у пісочничій лабораторії) та звіти до Neovim; `pacwiz editor install obsidian VAULT` дозволяє нотатці Obsidian запитувати pacwiz і запускати її блоки коду, відповіді зберігаються в нотатці.
- **Виправте відомі вразливості перед випуском.** `pacwiz vulns` перевіряє кожну залежність (Rust, npm, R, Python, Ruby, .NET, Go) проти OSV.dev: що закріплене у lock‑файлах, у папці та всіх підпапках (Cargo.lock, package-lock.json, requirements files, Gemfile.lock, packages.lock.json, go.sum, renv.lock), а не те, що ця машина випадково має встановленим. OSV.dev збирає рекомендації GitHub, CVE NVD та бази даних кожної екосистеми; кожне знаходження містить CVE, рівень серйозності, CWE, чи дозволяє атакувальнику виконати код (RCE) і версію, що виправляє проблему. `pacwiz vulns --fix` встановлює ці версії власними інструментами проєкту (у середовище проєкту, а не у вашу систему) і перевіряє знову, доки нічого не залишиться. Він завершується з ненульовим кодом, доки щось залишилося, щоб CI міг блокувати; модель має його як інструмент vulns. `pacwiz vulns --code` читає ваш власний код, використовуючи правила безпеки Semgrep для дев’яти мов і правила pacwiz для коду R, Python і Go, що обгортає C‑криптографічну бібліотеку (неперевірені довжини ключа та буфера, вразливість, знайдена в rmorie); Semgrep читає код і не виконує його, а pacwiz встановлює його у свою папку зі списку, захищеного хешем. Відоме означає опубліковане: вразливість, про яку ніхто не повідомив, не входить у жодну базу даних.
- **Перегляньте пакет R так, як це роблять рецензенти rOpenSci та CRAN.** `pacwiz review` запускає goodpractice (R CMD check, покриття тестами рядок за рядком, складність, линтери lintr, правопис і його поради) і, для пакету згідно зі стандартами статистичного програмного забезпечення rOpenSci (теги `@srrstats`), srr перевіряє, чи дотримано кожен стандарт. Інструменти та залежності пакету потрапляють у власну бібліотеку pacwiz, актуальні версії, ніколи не у вашу. Він завершується з ненульовим кодом, доки щось треба виправити, щоб CI міг блокувати. Тести та приклади пакету виконуються, як ви: це для ваших власних пакетів, тому це не інструмент, який модель може викликати.
- **Перевірте ліцензії, від яких ви залежите.** `pacwiz license` читає, під якою ліцензією знаходиться кожна залежність (Rust, npm, R, Python), каже, які підходять до вашої ліцензії, які переведуть всю програму під GPL, які конфліктують, і які ліцензії ви могли б взяти; `pacwiz license Apache-2.0 in GPL-2.0-only` відповідає на одне питання. Він завершується з ненульовим кодом при конфлікті, щоб CI міг блокувати. Він читає назви ліцензій, а не тексти: він знаходить питання, це не юридична консультація.
- **Надайте іншим агентам ті ж інструменти безпечно.** `pacwiz serve` пропонує інструменти pacwiz Claude Code, Codex, Cursor та будь‑якому клієнту MCP, з тією ж пісочницею та тими ж перевірками тексту ззовні. У зворотному напрямку, `pacwiz mcp add rea` надає моделі pacwiz інструменти зворотного інжинірингу [REA](https://github.com/morluto/rea)'s reverse-engineering tools, і `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; будь‑який сервер MCP можна додати так само.

## Вимоги

| | |
|---|---|
| **Системи** | Linux (x86_64, aarch64; glibc або musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): готові збірки. FreeBSD, OpenBSD і NetBSD: збираються з джерела інсталятором (CI збирає та тестує всі три). |
| **Пісочниця** | Нічого не потрібно встановлювати на macOS (Seatbelt), Windows (AppContainer) або Linux 6.2 і новіше (Landlock і seccomp). У Linux pacwiz використовує bubblewrap, коли він встановлений, і потребує його, щоб код моделі міг досягати сайтів у вашому `hosts` налаштуванні або на старішому ядрі. Без працюючої пісочниці код моделі не запускається (`PACWIZ_SANDBOX=off` запускає його без неї). У Windows доступ до дозволених сайтів потребує одноразового виключення loopback, що вимагає адміністратора. `pacwiz sandbox install` обирає більш сильну пісочницю Windows, Claude Code's: вона запитує права адміністратора один раз, дивіться [the sandbox](../../README.md#the-sandbox-on-windows). |
| **Модель** (лише для запитань) | Ollama, на вашій машині або іншій; або API‑ключ для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (відкритий ваговий Ergo від Amazon) або OpenRouter; або Claude Code. Менеджер пакетів, `repos`, `name`, `license`, `vulns` і `db` нічого не потребують. |
| **Мови** (лише ті, які ви використовуєте) | R 4.1+; Python 3.9+ (uv прискорює встановлення); Node.js 22.6+ (TypeScript працює нативно з 22.6); Go; Rust; Java (JDK, для проксі‑агента); Ruby. `git` для `pacwiz repos`, `ssh` для `--on`. |
| **Клієнти** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, кожен з програмою pacwiz на `PATH`. |
| **Збірка з джерела** | Rust 1.89+ (`cargo`), та `git` або інструмент завантаження. |

`pacwiz doctor` повідомляє, що він знайшов на вашій машині.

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

З `cmd`, або коли скрипти не можуть запускатися з конвеєра (`curl.exe` постачається з Windows 10 і новішими):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Вручну, без жодного інструменту завантаження:** візьміть файл для вашої системи з [найновішої збірки](https://github.com/rootcoder007/pacwiz/releases/tag/dev) у браузері (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` тощо), разом із його `.sha256`, перевірте його (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` на macOS, `Get-FileHash` на Windows), зробіть його виконуваним (`chmod +x`) і розмістіть у вашому `PATH` як `pacwiz`. Кожен файл також має пакет Sigstore (`.sigstore.json`) для `cosign verify-blob`.

**З вихідного коду** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux та Omarchy: PKGBUILD знаходиться у [packaging/community/aur](../../packaging/community/aur). CI збирає його, встановлює та запускає при кожній зміні.

**Що роблять інсталятори.** Кожен завантажує збірку для вашої системи та перевіряє її SHA-256 перед встановленням, а також її підпис Sigstore, коли [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) встановлений (`PACWIZ_REQUIRE_SIGNATURE=1` робить підпис обов’язковим):
- macOS та Linux: у `~/.local/bin`;
- Windows: у `%LOCALAPPDATA%\pacwiz\bin`, який додається до вашого PATH.

Поки що немає релізу, тому використовується найновіша збірка головної гілки.

**Пісочниця не потребує нічого встановленого** на macOS, Windows або Linux 6.2 і новіших, де pacwiz використовує вбудовані в ядро Landlock та seccomp. Також встановіть bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` або `pacman -S bubblewrap`): pacwiz віддає перевагу йому на Linux, він дозволяє коду моделі досягати сайтів у вашому налаштуванні `hosts`, і потрібен на старішому ядрі. Без працюючої пісочниці код моделі не запускається.

**Щоб перевірити, що pacwiz може використовувати на вашій машині,** запустіть `pacwiz doctor`.

**Щоб видалити,** видаліть бінарник і його теку, якщо ви хочете також видалити ваші лабораторії та налаштування:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Після першого випуску

Нічого ще не опубліковано. Кожен випуск буде доступний у цих місцях, згідно з робочими процесами випуску в цьому репозиторії (`release.yml`, `publish.yml`, які спочатку виконують dry‑run для кожного каналу):

| де | що | як ви встановите |
|---|---|---|
| GitHub Releases | програма для кожної системи, з SHA‑256, підписами Sigstore, SBOM та провенансом SLSA | установники вище |
| Homebrew | програма (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | програма та клієнт Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | клієнт Python | `pip install pacwiz` |
| npm | клієнт TypeScript | `npm install pacwiz` |
| Go | клієнт Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | клієнт Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | клієнт Ruby | `gem install pacwiz` |
| NuGet | клієнт .NET | `dotnet add package Pacwiz` |
| r‑universe, then CRAN | клієнт R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | зображення Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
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

**`pacwiz up --apply`** запускає власні команди оновлення менеджерів пакетів, по одній за раз. Менеджери, які потребують root, виводяться для вас, щоб ви їх запустили, і ніколи не запускаються pacwiz.

**`pacwiz repos`** читає гілки, робочі дерева, сховища та індексовані, змінені та не відстежувані файли кожної копії. Він ніколи не виконує fetch, якщо ви не попросите (`pacwiz repos sync --apply`).

### Те саме, з моделлю

Модель також має інструменти менеджера пакетів: `find` (пошук у реєстрах), `install`, `updates` (що застаріло), `update` та `repos`. Питайте простими словами:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Куди встановлюються.** Без `--here` модель встановлює у лабораторію питання, а ваші власні бібліотеки залишаються як є. З `--here` вона встановлює там, де зазвичай живуть пакети, як це робить `pacwiz add`.
- **Що потребує вашого підтвердження.** Вона застосовує оновлення лише з `--allow-update`, або після того, як ви скажете «так», коли вона запитає. Пакет, якого не існує, відхиляється, а новий або мало використовуваний потребує вашого «так».

## Дослідницькі питання (потрібна модель)

Запустіть `pacwiz setup` один раз. Він шукає те, що у вас вже є, і дозволяє вибрати:

- **Ollama на вашому комп'ютері.** Безкоштовно та приватно: встановіть [Ollama](https://ollama.com), потім `ollama pull qwen3.5:4b`.
- **Ollama на іншому комп'ютері,** наприклад на сервері, до якого ви підключаєтеся через SSH або Tailscale: встановіть `OLLAMA_HOST` до нього (`OLLAMA_HOST=myserver:11434`), або перенаправте порт за допомогою `ssh -N -L 11434:localhost:11434 myserver` і використовуйте його так, ніби він локальний.
- **Моделі Ollama у хмарі** (`ollama-cloud:NAME`).
- **API‑ключ** для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, за замовчуванням відкриті ваги Amazon Ergo 1.0 як `global.amazon.ergo-1.0`, з `AWS_BEARER_TOKEN_BEDROCK` та `AWS_REGION`) або OpenRouter, чи будь‑якого сервера, сумісного з OpenAI. Відкриті ваги Ergo (`Amazon-FMR/Ergo` на Hugging Face), що обслуговуються vLLM або SGLang, працюють через сумісний з OpenAI шлях. Назвіть модель за провайдером, наприклад `gemini:MODEL` для однієї з новіших моделей Google.
- **Claude Code**, якщо він встановлений.

Якщо ви використовуєте Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI або Antigravity, `pacwiz import` переносить:
- їхні нотатки про вас;
- їхні MCP‑сервери, включаючи сервери, збережені для одного проєкту, які потім запускаються лише всередині цього проєкту;
- їхні API‑ключі;
- їхню модель.

pacwiz пропонує це під час першого відкриття, а пізніше повідомляє про будь‑які новинки.

Потім запитайте:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Що створює питання.** Кожне питання виконується в лабораторії: папці зі своєю бібліотекою пакетів. Вона зберігає код, вивід, кожен крок і кожне рішення, прийняте щодо нього.

**Команди для лабораторій:**
- `pacwiz labs` перераховує їх.
- `pacwiz replay LAB` запускає лабораторію знову і повідомляє, що змінилося.

**Опції:**
- `--allow-install` дозволяє моделі встановлювати пакети в лабораторію.
- `--here` використовує ваш власний R або Python, поточну папку та ваші звичні бібліотеки.

**В інтерактивному екрані,** модель може запускати помічники (підзадачі), які працюють одночасно, і ви можете відправити питання у фон за допомогою `/bg`. `/agents` перераховує все, що запущено; клавіші зі стрілками та Enter відкривають один.

**Довгі питання.** Коли питання має багато кроків, pacwiz зберігає розмову всередині вікна контексту моделі, як це роблять Hermes і Claude Code. При досягненні 75 % вікна воно обрізає старий вивід інструментів, а потім стискає середину розмови, якщо потрібно. Ваше питання та останні кроки завжди зберігаються.

## Від інших агентів

pacwiz також є сервером MCP, тому інші агенти можуть користуватися його інструментами (пошук пакетів, читання документації, запуск коду у пісочниці, пошук оновлень, порівняння репозиторіїв). Кожен агент додає його по‑своєму:

| Агент | Додати pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Кожен з них запускає `pacwiz serve`, тому спочатку потрібно встановити програму pacwiz.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` знає 38 агентів і де кожен зберігає свої налаштування MCP на Linux, macOS і Windows: Claude Code і Claude Desktop, Codex, Cursor, VS Code (і Copilot у ньому), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf і Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio і інші (список слідує за каталогом [REA](https://github.com/morluto/rea)). Якщо у агента є власна команда для цього (`claude mcp add`, `codex mcp add`, `code --add-mcp`), вона використовується; інакше файл налаштувань агента отримує один запис для pacwiz у власному форматі цього файлу, при цьому зберігаються всі інші налаштування і копія старого файлу зберігається поруч (`FILE.pacwiz-backup`). Файл налаштувань з коментарями залишаються без змін, а pacwiz виводить запис, який треба додати вручну. `--dry-run` показує, що зміниться.

Записана команда – це абсолютний шлях до pacwiz, бо програма, запущена з доку або меню, не бачить вашого shell‑а `PATH`; `--use-path` записує простий `pacwiz` замість цього, для pacwiz, який переміщується (наприклад, менеджер версій). Вручну це те саме:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Більше зв’язків:**
- `pacwiz call TOOL JSON` запускає один інструмент і виводить результат.
- `pacwiz bridge` запускає інструменти сеансу Claude Managed Agents на вашому комп'ютері.

## З R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Без remotes чи pak, базовий R це робить:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

У `clients/` є клієнти для Python, Go, TypeScript, Java, C++, Rust, Ruby та .NET. Кожен має посібник, з посібником для початку роботи та сторінкою для кожного виклику: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Безпека

Модель може помилятись і її можна обдурити текстом, який вона читає. pacwiz обмежує, що її код може робити в будь‑якому випадку.

- **Пісочниця.** Код, який пише модель, виконується у пісочниці операційної системи:
  - Seatbelt на macOS, AppContainer на Windows (або, за вибором, нижче зазначена пісочниця), а на Linux — bubblewrap або Landlock з seccomp (Linux 6.2 і новіше) без нього; без жодної пісочниці код моделі не виконується;
  - вона може записувати лише у свою лабораторію;
  - вона не може читати `~/.ssh`, хмарні логіни, профілі браузера або `keys.env`;
  - її середовище не містить жодного ключа, токену чи пароля.

<a id="the-sandbox-on-windows"></a>У Windows, `pacwiz sandbox install` обирає пісочницю [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), яку використовує Claude Code, вбудовану в pacwiz. Код моделі тоді виконується як локальний обліковий запис, під токеном з обмеженням запису, і Windows Filtering Platform дозволяє цьому обліковому запису доступати лише до проксі pacwiz, тому мережа — це сайти у `hosts` і нічого більше. Ваш профіль залишається закритим для нього. Встановлення поширюється на всю машину, один раз запитує права адміністратора і ділиться з sandbox-runtime, коли він також встановлений; sandbox-runtime називає свою підтримку Windows альфа‑версією. `pacwiz sandbox off` повертається до AppContainer, `pacwiz sandbox uninstall` видаляє встановлення, `pacwiz sandbox status` показує це.
- **Мережа.** Вимкнено, якщо ви не вкажете сайти у налаштуванні `hosts`.
- **API‑ключі.** Ключ, який ви дозволяєте для сайту, підміняється лише під час запиту до цього сайту і лише у запитах, що читаються. Код бачить лише замінник.
- **Згоди.** Кроки, які видаляють файли, читають облікові дані, встановлюють новий або мало використовуваний пакет, або використовують інструменти іншого сервера MCP, чекають вашого підтвердження. Пакет, якого не існує, відхиляється.
- **Текст зовні.** Файли, сторінки та вивід інструментів очищуються від прихованих символів і перевіряються на ін’єкції команд. Все знайдене показується вам і позначається для моделі.
- **Запис.** `decisions.jsonl` кожної лабораторії записує, що було дозволено, а що відхилено.
- **Перевірка вашої конфігурації.** `pacwiz audit` перераховує будь‑яке налаштування, яке залишає вразливість, і що до цього захист зупинив.

[THREATS.md](../../THREATS.md) проходить кожен відомий спосіб, яким інструмент ШІ може завдати шкоди, і що pacwiz робить у відповідь. [SECURITY.md](../../SECURITY.md) описує, як повідомити про проблему.

## Налаштування

`pacwiz config` перераховує кожне налаштування з його змінною середовища та значенням за замовчуванням. `pacwiz config set KEY VALUE` зберігає одне.

| Налаштування | Що воно робить |
|---|---|
| `model` | яку модель використовувати |
| `approvals` | `ask` (кожен крок), `auto` (лише ризиковані кроки), `off` |
| `hosts` | сайти, до яких може дістатися код моделі, наприклад `pypi.org,cran.r-project.org` |
| `keyhosts` | який ключ може перейти до якого сайту (`NAME=host`; `NAME:write=host` дозволяє запис) |
| `ctx` | вікно контексту моделі, у токенах |
| `steps` | максимальна кількість ходів, які може зайняти питання (за замовчуванням 25) |
| `max_tokens` | ліміт токенів на питання; вимкнено за замовчуванням |

Ключі зберігаються у `keys.env` у папці pacwiz, доступні лише вам.

## Бенчмарки та тести

- [BENCH.md](../../BENCH.md): швидкість, розмір та час встановлення, виміряні скриптами у `bench/`. Нічний `bench` workflow відтворює його: кожен запуск показує нові таблиці на його сторінці підсумків і зберігає їх як артефакт `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex і Hermes відповідають на ті ж питання в одному і тому ж моделі.
- [bench/redteam](../../bench/redteam): дванадцять ін’єкційних атак, схованих у файлі даних, запущених через реальну модель.
- `core/tests/breach.sh` запускається при кожному push, на Linux, macOS і Windows. Він перевіряє, до чого може дістатися код, якщо модель обдурена: файли, облікові дані, ключі, мережа.

## Репозиторій

| Папка | Вміст |
|---|---|
| `core/` | програма pacwiz (Rust) |
| `r/`, `clients/` | клієнт R та клієнти для інших мов |
| `bench/` | бенчмарки |
| `.github/workflows/` | CI: Linux, macOS і Windows на x86 та ARM, FreeBSD, OpenBSD і NetBSD, дев'ять дистрибутивів Linux (серед них Wolfi), fuzzing, CodeQL, санітайзери |

Документація: https://pacwiz.crimlab.dev

## Цитування pacwiz

Використовуйте кнопку GitHub «Cite this repository», яка читає [CITATION.cff](../../CITATION.cff). Вона надає цитату для pacwiz і перелічує бенчмарки у своїх посиланнях, якщо ви використовуєте їх результати.

## Ліцензія

- **Програмне забезпечення** захищене авторським правом (c) 2026 Vansh Singh Ruhela (rootcoder007) і ліцензовано за будь‑якою з [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), на ваш вибір (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Внески приймаються за всіма трьома.
- **Результати бенчмарків та дані** (`BENCH.md` і питання, дані та результати у `bench/accuracy/` і `bench/redteam/`) ліцензовані під [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Ви можете повторно використовувати їх, якщо вкажете «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» і поділитеся створеним вами матеріалом на тих самих умовах. Дивіться [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` перераховує файли точно.
