<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · **Українська** · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Українська: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source ac4a06f0f14ae567 -->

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

pacwiz встановлює та оновлює пакети для семи мов, стежить за копіями ваших git‑репозиторіїв і, якщо ви надасте йому модель, відповідає на дослідницькі питання, виконуючи код у пісочниці.

Менеджер пакетів працює самостійно, без ШІ. За допомогою моделі ви також можете запитати його простими словами: встановити ці пакети, що застаріло, оновити ці менеджери.

## Розростання репозиторіїв і що робить pacwiz

Кодуючі агенти вільно клонують, копіюють і додають worktree, і один і той самий проєкт опиняється у багатьох папках і на кількох машинах. На машині, на якій розробляється pacwiz, `pacwiz repos` знайдено, 2026-12-09:

| | |
|---|---|
| проєкти | 49 |
| копій їх (клони, скопійовані папки, worktree) | 258 |
| worktree | 151 |
| найбільша кількість копій одного проєкту | 60 |
| копії, що містять коміти, які ніколи не були запушені | 104 |
| копії, що відстають від їх remote | 128 |
| зайві копії, без нічого, чого не має головна | 83 |

Робота, виконана в копії, що відстає, може скасувати, при push, роботу, вже на GitHub; робота, залишена в зайвій копії, легко втрачається. pacwiz тримає це під контролем:

- `pacwiz repos` групує кожну копію за її першим комітом, називає головну і вказує для кожної, чи вона актуальна, відстає, містить незапушені коміти або змінені файли, чи є зайвою.
- `pacwiz repos check --push` повертає код 1 у копії, з якої ризиковано пушити, а `pacwiz repos guard` встановлює цю перевірку як pre‑push hook; `pacwiz repos check hook` робить те ж саме для хуку Claude Code, тому агент зупиняється перед тим, як пушити зі застарілої копії.
- `pacwiz repos sync --apply` швидко перемотує головні копії вперед; `pacwiz repos tidy --apply` переміщує зайві копії в атріум і ніколи їх не видаляє.
- `pacwiz repos --on machine1,machine2` робить те ж саме між машинами, через ssh.
- Модель має це як інструмент `repos` і викликає його перед комітом або пушем, коли не впевнена, яка папка є справжнім репозиторієм.

## Використання

- **Налаштувати проєкт у кількох мовах одночасно.** `pacwiz add fixest pypi:polars npm:typescript` встановлює кожен пакет там, де його очікує відповідна мова, разом із залежностями. Пакет, який вже є, але старіший за найновіший випуск (CRAN, r‑universe, GitHub, PyPI, npm, crates.io, Go, RubyGems), оновлюється, і pacwiz повідомляє про це, замість того щоб залишати стару копію через встановлення чогось іншого. Їхні залежності, у яких є новіший випуск (R і Python), також перелічуються та пропонуються; `pacwiz add --deps` оновлює їх без запиту.
- **Тримати всю машину в актуальному стані.** `pacwiz up` запитує у 24 менеджерів пакетів, які він знає, що застаріло (Homebrew, apt, apk, npm, uv, cargo, R, winget і Scoop серед них), і перевіряє git‑клонування та встановлення з GitHub, які не відстежуються жодним менеджером. `pacwiz up --apply` оновлює їх.
- **Припинити роботу в неправильній копії репозиторію.** При наявності того самого проєкту, клонованого у кількох місцях, `pacwiz repos` вказує, яка копія актуальна, а які відстають або містять неотправлену роботу. `pacwiz repos guard` додає перевірку, що блокує push зі старої копії. `pacwiz repos --on machine1,machine2` порівнює копії на кількох машинах через ssh і повідомляє, яка машина має найновішу.
- **Перевірити статистичне твердження реальним кодом.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` запускає модель, отримує відповідь з числами та кодом, який їх створив. Кожен крок зберігається, а `pacwiz replay` запускає його знову після оновлення пакету, щоб показати, що змінилося.
- **Надати рецензенту середовище, а не лише відповідь.** `pacwiz export LAB` записує, які саме кроки питання завантажувало, з точними версіями (`renv.lock`, `requirements.txt`, `package.json`), самі кроки, `run.sh` і Dockerfile, щоб результат можна було відтворити та запустити без pacwiz.
- **Аналізувати файл даних, не передаючи свою машину моделі.** `pacwiz aye --data survey.csv "..."` виконує код моделі у пісочниці: він записує лише у свою лабораторію, не може читати ваші облікові дані і не звертається до веб‑сайтів, які ви не дозволили.
- **Перевірити назву перед публікацією.** `pacwiz name mylib` одночасно запитує 33 реєстри та дистрибутиви (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda‑forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub тощо) і повідомляє, де назва зайнята, а де вільна. Реєстр, який не відповідає, позначається як такий, а не як вільний.
- **Читати будь‑яку базу даних.** `pacwiz db TARGET` перераховує, описує та запитує SQLite, PostgreSQL, MySQL і MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, файли Parquet/CSV/JSON та ArcticDB, кожен через свій драйвер, лише для читання, у пісочниці; модель отримує те саме, що інструмент БД. DuckDB використовується замість PostgreSQL і MySQL, коли їх драйвери не встановлюються.
- **Використовувати її з вашого редактора.** `pacwiz editor install nvim` додає :Pacwiz (запит, з вибором), :PacwizRun (буфер у пісочній лабораторії) та звіти до Neovim; `pacwiz editor install obsidian VAULT` дозволяє нотатці Obsidian запитувати pacwiz і виконувати її блоки коду, відповіді зберігаються в нотатці.
- **Виправити відомі вразливості перед випуском.** `pacwiz vulns` перевіряє кожну залежність (Rust, npm, R, Python, Ruby, .NET, Go) проти OSV.dev: що зафіксовано у lock‑файлах у папці та всіх підпапках (Cargo.lock, package-lock.json, requirements‑файли, Gemfile.lock, packages.lock.json, go.sum, renv.lock), а не те, що випадково встановлено на машині. OSV.dev збирає рекомендації GitHub, CVE NVD та бази даних кожної екосистеми; кожне виявлення містить CVE, рівень серйозності, CWE, чи дозволяє атакувальнику виконати код (RCE) і версію, що виправляє проблему. `pacwiz vulns --fix` встановлює ці версії власними інструментами проєкту (у середовище проєкту, а не у вашу систему) і перевіряє знову, доки нічого не залишилося. При залишкових вразливостях процес завершується з ненульовим кодом, щоб CI міг зупинити збірку; модель має це як інструмент vulns. `pacwiz vulns --code` читає ваш власний код, використовуючи правила безпеки Semgrep для дев’яти мов і правила pacwiz для коду R, Python і Go, який обгортає C‑криптографічну бібліотеку (неперевірені довжини ключів і буферів, вразливість, знайдена в rmorie); Semgrep лише читає код і не виконує його, а pacwiz встановлює його у власну папку з хеш‑заблокованого списку. “Known” означає опубліковане: вразливість, про яку ніхто не повідомив, не входить у жодну базу даних.
- **Переглянути R‑пакет так, як це роблять рецензенти rOpenSci та CRAN.** `pacwiz review` запускає goodpractice (R CMD check, покриття тестами рядок за рядком, складність, линтери lintr, правопис і рекомендації) і, для пакету, що відповідає статистичним стандартам rOpenSci (`@srrstats` теги), srr перевіряє, чи дотримано кожного стандарту. Інструменти та залежності пакету потрапляють у власну бібліотеку pacwiz, актуальні версії, ніколи не у вашу. При наявності проблем процес завершується з ненульовим кодом, щоб CI міг зупинити збірку. Тести та приклади пакету виконуються, як і у вас: це ваші власні пакети, тому це не інструмент, яким може користуватися модель.
- **Перевірити ліцензії, від яких ви залежите.** `pacwiz license` читає, під якою ліцензією випущена кожна залежність (Rust, npm, R, Python), вказує, які підходять до вашої ліцензії, які переведуть всю програму під GPL, які конфліктують, і які ліцензії ви могли б прийняти; `pacwiz license Apache-2.0 in GPL-2.0-only` відповідає на одне запитання. При конфлікті процес завершується з ненульовим кодом, щоб CI міг зупинити збірку. Читаються лише назви ліцензій, а не їх тексти: інструмент знаходить питання, не дає юридичних порад.
- **Надати іншим агентам ті ж інструменти безпечно.** `pacwiz serve` пропонує інструменти pacwiz Claude Code, Codex, Cursor та будь‑якому MCP‑клієнту, з тією ж пісочницею та тими ж перевірками тексту ззовні. У зворотному напрямку `pacwiz mcp add rea` надає моделі pacwiz [REA](https://github.com/morluto/rea)'s інструменти зворотного інжинірингу, і `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D‑моделювання; будь‑який MCP‑сервер можна додати так само.

## Вимоги

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc або musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): готові збірки. FreeBSD, OpenBSD та NetBSD: збираються з джерел інсталятором (CI збірки та тестування всіх трьох). |
| **Sandbox** | Нічого не потрібно встановлювати на macOS (Seatbelt), Windows (AppContainer) або Linux 6.2 і новіших (Landlock і seccomp). На Linux pacwiz використовує bubblewrap, якщо він встановлений, і потребує його, щоб модельний код міг досягати сайтів у вашому налаштуванні `hosts` або на старішому ядрі. Без працюючого sandbox модельний код не запускається (`PACWIZ_SANDBOX=off` запускає його без sandbox). На Windows доступ до дозволених сайтів потребує одноразового виключення loopback, яке вимагає прав адміністратора. |
| **A model** (only for questions) | Ollama, на вашій машині або іншій; або API‑ключ для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (відкритий ваговий Ergo від Amazon) або OpenRouter; або Claude Code. Менеджеру пакетів, `repos`, `name`, `license`, `vulns` та `db` нічого не потрібно. |
| **Languages** (only those you use) | R 4.1+; Python 3.9+ (uv прискорює встановлення); Node.js 22.6+ (TypeScript працює нативно з 22.6); Go; Rust; Java (JDK, для проксі‑агента); Ruby. `git` для `pacwiz repos`, `ssh` для `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, кожен з pacwiz‑програмою на `PATH`. |
| **Building from source** | Rust 1.88+ (`cargo`), та `git` або інструмент завантаження. |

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

**З вихідного коду** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux та Omarchy: PKGBUILD знаходиться в [packaging/community/aur](../../packaging/community/aur). CI збирає його, встановлює і запускає при кожній зміні.

**Що роблять інсталятори.** Кожен завантажує збірку для вашої системи і перевіряє її SHA‑256 перед встановленням, а також її підпис Sigstore, коли встановлено [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) (`PACWIZ_REQUIRE_SIGNATURE=1` робить підпис обов’язковим):
- macOS та Linux: у `~/.local/bin`;
- Windows: у `%LOCALAPPDATA%\pacwiz\bin`, який додається до вашого PATH.

Поки що релізу немає, тому використовується найновіша збірка головної гілки.

**Пісочниця не потребує нічого встановленого** на macOS, Windows або Linux 6.2 і новіших, де pacwiz використовує вбудовані в ядро Landlock і seccomp. Встановіть також bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` або `pacman -S bubblewrap`): pacwiz віддає перевагу йому на Linux, він дозволяє модельному коду доступати до сайтів у вашому налаштуванні `hosts` і потрібен на старішому ядрі. Без працюючої пісочниці модельний код не запускається.

**Щоб перевірити, що pacwiz може використовувати на вашій машині,** запустіть `pacwiz doctor`.

**Щоб видалити,** видаліть бінарник і його теку, якщо ви також хочете видалити ваші лабораторії та налаштування:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Після першого випуску

Нічого ще не опубліковано. Кожен випуск буде доступний у цих місцях, згідно з робочими процесами випуску в цьому репозиторії (`release.yml`, `publish.yml`, які виконують сухий запуск кожного каналу перед цим):

| де | що | як ви встановите |
|---|---|---|
| GitHub Releases | програма для будь‑якої системи, з SHA-256, підписами Sigstore, SBOM та походженням SLSA | встановлювачі вище |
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
| Scoop, winget | Windows (манифести створює `publish.yml` і надсилаються під час випуску) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (пакет готується, як і пакет noqtis, для дзеркал T2 на crimlab.dev та noqtis.dev) | `t2 install pacwiz` |

## Менеджер пакетів (модель не потрібна)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** запускає власні команди оновлення менеджерів пакетів, по одній за раз. Менеджери, які потребують прав root, виводяться для вас, щоб ви їх виконали, і ніколи не запускаються pacwiz.

**`pacwiz repos`** читає гілки, робочі дерева, сховища та індексовані, змінені та не відстежувані файли кожної копії. Він ніколи не виконує fetch, якщо ви не попросите (`pacwiz repos sync --apply`).

### Те саме, з моделлю

Модель також має інструменти менеджера пакетів: `find` (пошук у реєстрах), `install`, `updates` (що застаріло), `update` і `repos`. Запитайте простими словами:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Куди встановлюються пакети.** Без `--here` модель встановлює у лабораторію питання, і ваші власні бібліотеки залишаються без змін. З `--here` вона встановлює там, де зазвичай розташовані пакети, як це робить `pacwiz add`.
- **Що потребує вашого підтвердження.** Він застосовує оновлення лише за допомогою `--allow-update` або після вашого підтвердження, коли він запитує. Пакет, якого не існує, відхиляється, а новий або мало використовуваний пакет потребує вашого підтвердження.

## Дослідницькі питання (потрібна модель)

Запустіть `pacwiz setup` один раз. Він шукає те, що вже є, і дозволяє вам вибрати:

- **Ollama на вашому комп'ютері.** Безкоштовно та приватно: встановіть [Ollama](https://ollama.com), потім `ollama pull qwen3.5:4b`.
- **Ollama на іншому комп'ютері,** наприклад на сервері, до якого ви підключаєтеся через SSH або Tailscale: налаштуйте `OLLAMA_HOST` на нього (`OLLAMA_HOST=myserver:11434`), або пробросьте порт за допомогою `ssh -N -L 11434:localhost:11434 myserver` і використовуйте його так, ніби він локальний.
- **Моделі Ollama в хмарі** (`ollama-cloud:NAME`).
- **API‑ключ** для Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, за замовчуванням відкриті ваги Amazon Ergo 1.0 як `global.amazon.ergo-1.0`, з `AWS_BEARER_TOKEN_BEDROCK` та `AWS_REGION`) або OpenRouter, чи будь‑якого сервера, сумісного з OpenAI. Відкриті ваги Ergo (`Amazon-FMR/Ergo` на Hugging Face), що обслуговуються vLLM або SGLang, працюють через сумісний з OpenAI шлях. Назвіть модель за провайдером, наприклад `gemini:MODEL` для однієї з новіших моделей Google.
- **Claude Code**, якщо він встановлений.

Якщо ви користуєтеся Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI або Antigravity, `pacwiz import` переносить:
- їхні нотатки про вас;
- їхні MCP‑сервери, включаючи сервери, збережені для одного проєкту, які потім запускаються лише в межах цього проєкту;
- їхні API‑ключі;
- їхню модель.

pacwiz пропонує це під час першого відкриття і пізніше повідомляє про будь‑які нововведення.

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

**В інтерактивному вікні** модель може запускати помічники (підзадачі), які працюють одночасно, і ви можете відправити питання у фон за допомогою `/bg`. `/agents` перераховує все, що працює; клавіші зі стрілками та Enter відкривають один.

**Довгі питання.** Коли питання має багато кроків, pacwiz зберігає розмову всередині контекстного вікна моделі, як це роблять Hermes і Claude Code. При досягненні 75 % вікна він обрізає старий вивід інструменту, а потім стискає середину розмови, якщо це потрібно. Ваше питання та останні кроки завжди залишаються.

## From other agents

pacwiz також є сервером MCP, тому інші агенти можуть користуватися його інструментами (пошук пакетів, читання документації, запуск коду у пісочниці, пошук оновлень, порівняння репозиторіїв). Кожен агент має свій спосіб додати його:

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

`pacwiz connect` знає 38 агентів і те, де кожен зберігає свої налаштування MCP на Linux, macOS та Windows: Claude Code і Claude Desktop, Codex, Cursor, VS Code (і Copilot у ньому), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf і Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio та інші (список слідує за [REA](https://github.com/morluto/rea)'s catalogue). Якщо у агента є власна команда для цього (`claude mcp add`, `codex mcp add`, `code --add-mcp`), вона використовується; інакше файл налаштувань агента отримує один запис для pacwiz у власному форматі цього файлу, при цьому зберігаються всі інші налаштування і копія старого файлу зберігається поруч (`FILE.pacwiz-backup`). Файл налаштувань з коментарями залишаються без змін, а pacwiz виводить запис, який треба додати вручну. `--dry-run` показує, що б змінилося.

Записана команда – це абсолютний шлях до pacwiz, оскільки програма, запущена з доку або меню, не бачить вашого shell'а `PATH`; `--use-path` записує простий `pacwiz` замість цього, для pacwiz, який переміщується (наприклад, менеджер версій). Вручну це те саме:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Більше зв’язків:**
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

У `clients/` є клієнти для Python, Go, TypeScript, Java, C++, Rust, Ruby та .NET. Кожен має посібник, з посібником для початку роботи та сторінкою для кожного виклику: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Безпека

Модель може помилитися, і її можна обдурити текстом, який вона читає. pacwiz обмежує, що її код може робити в будь-якому випадку.

- **Пісочниця.** Код, який пише модель, виконується у пісочниці операційної системи:
  - Seatbelt на macOS, AppContainer на Windows та bubblewrap на Linux, або Landlock з seccomp (Linux 6.2 і новіше) без нього; без жодного, код моделі не виконується;
  - він може записувати лише у свою лабораторію;
  - він не може читати `~/.ssh`, хмарні логіни, профілі браузера або `keys.env`;
  - його середовище не містить жодного ключа, токену чи пароля.
- **Мережа.** Вимкнено, якщо ви не вкажете сайти у налаштуванні `hosts`.
- **API‑ключі.** Ключ, який ви дозволяєте для сайту, підміняється лише під час запиту до цього сайту і лише у запитах, що читаються. Код бачить лише замінник.
- **Згоди.** Кроки, які видаляють файли, читають облікові дані, встановлюють новий або мало використовуваний пакет, або використовують інструменти іншого сервера MCP, чекають вашого підтвердження. Пакет, якого не існує, відхиляється.
- **Текст ззовні.** Файли, сторінки та вивід інструментів очищаються від прихованих символів і перевіряються на наявність ін’єкованих команд. Все знайдене показується вам і позначається для моделі.
- **Запис.** `decisions.jsonl` кожної лабораторії записує, що було дозволено, а що відхилено.
- **Перевірка вашої конфігурації.** `pacwiz audit` перелічує будь‑яке налаштування, яке залишає вразливість, і що захисти вже зупинили.

[THREATS.md](../../THREATS.md) проходить кожен відомий спосіб, яким інструмент ШІ може завдати шкоди, і що pacwiz робить у цьому випадку. [SECURITY.md](../../SECURITY.md) пояснює, як повідомити про проблему.

## Налаштування

`pacwiz config` перелічує всі налаштування з їх змінними середовища та значенням за замовчуванням. `pacwiz config set KEY VALUE` зберігає одне.

| Налаштування | Що робить |
|---|---|
| `model` | яку модель використовувати |
| `approvals` | `ask` (кожен крок), `auto` (лише ризиковані кроки), `off` |
| `hosts` | сайти, до яких може дістатися код моделі, наприклад `pypi.org,cran.r-project.org` |
| `keyhosts` | який ключ може перейти до якого сайту (`NAME=host`; `NAME:write=host` дозволяє запис) |
| `ctx` | вікно контексту моделі, у токенах |
| `steps` | максимальна кількість ходів, які може зайняти питання (за замовчуванням 25) |
| `max_tokens` | обмеження токенів на питання; вимкнено за замовчуванням |

Ключі зберігаються у `keys.env` у папці pacwiz, доступні лише вам для читання.

## Бенчмарки та тести

- [BENCH.md](../../BENCH.md): швидкість, розмір та часи встановлення, виміряні скриптами у `bench/`. Нічний робочий процес `bench` регенерує його: кожен запуск показує нові таблиці на його сторінці підсумків і зберігає їх як артефакт `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex та Hermes відповідають на ті ж питання на тому ж моделі.
- [bench/redteam](../../bench/redteam): дванадцять ін’єкційних атак, схованих у файлі даних, запущених через реальну модель.
- `core/tests/breach.sh` запускається при кожному push, на Linux, macOS та Windows. Він перевіряє, до чого може дістатися код, якщо модель обдурена: файли, облікові дані, ключі, мережа.

## Repository

| Folder | Contents |
|---|---|
| `core/` | програма pacwiz (Rust) |
| `r/`, `clients/` | клієнт R та клієнти для інших мов |
| `bench/` | бенчмарки |
| `.github/workflows/` | CI: Linux, macOS та Windows на x86 і ARM, FreeBSD, OpenBSD і NetBSD, дев'ять дистрибутивів Linux (серед них Wolfi), fuzzing, CodeQL, санітайзери |

Документація: https://pacwiz.crimlab.dev

## Цитування pacwiz

Використайте кнопку GitHub «Cite this repository», яка читає [CITATION.cff](../../CITATION.cff). Вона надає цитату для pacwiz і перелічує бенчмарки у своїх посиланнях, якщо ви використовуєте їхні результати.

## Ліцензія

- **Програмне забезпечення** є авторським правом (c) 2026 Vansh Singh Ruhela (rootcoder007) і ліцензовано під будь‑якою з [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), на ваш вибір (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Внески приймаються за всіма трьома.
- **Результати та дані бенчмарку** (`BENCH.md` і питання, дані та результати у `bench/accuracy/` і `bench/redteam/`) ліцензовані під [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Ви можете повторно їх використовувати, якщо вкажете «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» і поділитесь створеним вами подібно. Дивіться [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` точно перелічує файли.
