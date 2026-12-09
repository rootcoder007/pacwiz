<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · **Български**</sub>

</div>
<!-- /languages -->

> Български: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 12f4cde8143b8c44 -->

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

pacwiz инсталира и актуализира пакети за седем езика, следи копията на вашите git хранилища и, ако му дадете модел, отговаря на изследователски въпроси, като изпълнява код в пясъчник.

Мениджърът на пакети работи самостоятелно, без AI. С модел можете също да го поискате с обикновени думи: инсталирайте тези пакети, какво е остаряло, актуализирайте тези мениджъри.

## Разпространение на репозитории и какво прави pacwiz

Кодиращите агенти свободно клонират, копират и добавят worktree‑ове, като същият проект се появява в много папки и на няколко машини. На машината, на която се разработва pacwiz, `pacwiz repos` намерен, на 2026-12-09:

| | |
|---|---|
| проекти | 49 |
| копия от тях (клони, копирани папки, worktree‑ове) | 258 |
| worktree‑ове | 151 |
| най‑много копии на един проект | 60 |
| копии, съдържащи комити, които никога не са били изпратени | 104 |
| копии, изоставащи от отдалечения | 128 |
| резервни копии, без нищо, което главната липсва | 83 |

Работата, извършена в копия, които изостават, може при push да отмени работа, вече налична в GitHub; работата, оставена в резервна копия, е лесно да се загуби. pacwiz държи това под контрол:

- `pacwiz repos` групира всяка копия според първия й commit, дава име на главната и указва за всяка дали е актуална, изоставаща, съдържа непратени commit‑ове или променени файлове, или е резервна.
- `pacwiz repos check --push` излиза с код 1 в копия, от които е рисковано да се прави push, а `pacwiz repos guard` инсталира тази проверка като pre‑push hook; `pacwiz repos check hook` е същото за Claude Code hook, така че агентът се спира преди да направи push от остаряла копия.
- `pacwiz repos sync --apply` fast‑forwards главните копии; `pacwiz repos tidy --apply` премества резервните копии в таван и никога не ги изтрива.
- `pacwiz repos --on machine1,machine2` прави същото между машини, чрез ssh.
- Моделът го има като инструмент `repos` и го извиква преди commit или push, когато не е сигурен коя папка е истинското репозитори.

## Употреби

- **Настройте проект на няколко езика едновременно.** `pacwiz add fixest pypi:polars npm:typescript` инсталира всеки пакет там, където съответният език го очаква, заедно с неговите зависимости. Пакет, който вече е наличен, но е по-стар от най-новото издание (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) се актуализира, и pacwiz съобщава за това, вместо старата копия да се задържи, защото нещо е инсталирано. Техните зависимости, които имат по-нова версия (R и Python), също се изброяват и предлагат; `pacwiz add --deps` ги актуализира без запитване.
- **Поддържайте цялата машина актуална.** `pacwiz up` пита 24‑те пакетни мениджъра, които познава, какво е остаряло (Homebrew, apt, apk, npm, uv, cargo, R, winget и Scoop сред тях) и проверява git клонинги и GitHub инсталации, които никой мениджър не следи. `pacwiz up --apply` ги актуализира.
- **Престанете да работите в грешната копия на хранилище.** При същия проект, клониран на няколко места, `pacwiz repos` показва коя копия е актуална и кои са задъхани или съдържат непушнати промени. `pacwiz repos guard` добавя проверка, която спира push от остаряла копия. `pacwiz repos --on machine1,machine2` сравнява копията на няколко машини чрез ssh и казва коя машина има най-новата.
- **Проверете статистическо твърдение с реален код.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` има модел, който изпълнява и отговаря с числата и кода, който ги е генерирал. Всеки етап се запазва, и `pacwiz replay` го изпълнява отново след актуализация на пакет, за да покаже какво се е променило.
- **Предайте на рецензента средата, а не само отговора.** `pacwiz export LAB` записва каква стъпка от въпрос е заредена, с точните версии (`renv.lock`, `requirements.txt`, `package.json`), самите стъпки, `run.sh` и Dockerfile, така че резултатът да може да се възстанови и изпълни отново без pacwiz.
- **Анализирайте файл с данни без да предавате машината си на модел.** `pacwiz aye --data survey.csv "..."` изпълнява кода на модела в пясъчник: записва само в своя лаборатория, не може да чете вашите идентификационни данни и не достига до уебсайт, който не сте разрешили.
- **Проверете име преди да публикувате.** `pacwiz name mylib` запитва 33 регистъра и дистрибуции наведнъж (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub и други) и казва къде името е заето и къде е свободно. Регистър, който не отговаря, се докладва като такъв, никога като свободен.
- **Прочетете всяка база данни.** `pacwiz db TARGET` изброява, описва и заявява SQLite, PostgreSQL, MySQL и MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, файлове Parquet/CSV/JSON и ArcticDB, всеки чрез свой драйвер, само за четене, в пясъчника; моделът получава същото като db инструмента. DuckDB замества PostgreSQL и MySQL, където техният драйвер не може да се инсталира.
- **Използвайте го от вашия редактор.** `pacwiz editor install nvim` добавя :Pacwiz (запитване, с избор), :PacwizRun (буфер в пясъчната лаборатория) и докладите към Neovim; `pacwiz editor install obsidian VAULT` позволява на бележка в Obsidian да запита pacwiz и да изпълни кодовите блокове, като отговорите се запазват в бележката.
- **Отстранете известни уязвимости преди да пуснете.** `pacwiz vulns` проверява всяка зависимост (Rust, npm, R, Python, Ruby, .NET, Go) спрямо OSV.dev: какво заключват lock‑файловете, в папката и във всяка подпапка (Cargo.lock, package-lock.json, requirements файлове, Gemfile.lock, packages.lock.json, go.sum, renv.lock), никога какво тази машина случайно има инсталирано. OSV.dev събира съвети от GitHub, CVE‑та от NVD и базите данни на всяка екосистема; всяко откритие идва с CVE‑то, тежестта, CWE‑то, дали позволява изпълнение на код от нападател (RCE) и версията, която го поправя. `pacwiz vulns --fix` инсталира тези версии със собствените инструменти на проекта (в средата на проекта, никога в системната) и проверява отново, докато не остане нищо. Излиза с ненулев код, докато има останала, така че CI може да го блокира; моделът я има като инструмент за уязвимости. "Known" означава публикувано: дефект, който никой не е докладвал, не е в никоя база данни.
- **Прегледайте R пакет както правят рецензентите на rOpenSci и CRAN.** `pacwiz review` изпълнява goodpractice (R CMD check, покритие на тестовете ред по ред, сложност, линтери от lintr, правопис и съветите му) и, за пакет под статистическите софтуерни стандарти на rOpenSci (`@srrstats` тагове), srr проверява, че всеки стандарт е отразен. Инструментите и зависимостите на пакета се поставят в собствената библиотека на pacwiz, актуални версии, никога във вашата. Излиза с ненулев код, докато има нещо за поправка, така че CI може да го блокира. Тестовете и примерите на пакета се изпълняват, както вие: това е за вашите собствени пакети, затова не е инструмент, който моделът може да извика.
- **Проверете лицензите, от които зависят вашите зависимости.** `pacwiz license` чете под какъв лиценз е всяка зависимост (Rust, npm, R, Python), казва кои съвпадат с вашия лиценз, кои биха поставили цялата програма под GPL, кои са в конфликт и кои лицензи можете да приемете; `pacwiz license Apache-2.0 in GPL-2.0-only` отговаря на един въпрос. Излиза с ненулев код при конфликт, така че CI може да го блокира. Чете имена на лицензи, а не текстове: намира въпросите, но не е правен съвет.
- **Дайте на други агенти същите инструменти, безопасно.** `pacwiz serve` предлага инструментите на pacwiz на Claude Code, Codex, Cursor и всеки MCP клиент, със същия пясъчник и същите проверки върху външен текст. Обратно, `pacwiz mcp add rea` дава на модела на pacwiz [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, и `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; всеки MCP сървър може да се добави по същия начин.

## Requirements

| | |
|---|---|
| **Системи** | Linux (x86_64, aarch64; glibc или musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): готови за изтегляне. FreeBSD, OpenBSD и NetBSD: компилирани от изходен код от инсталатора (CI компилира и тества всички три). |
| **Пясъчник** | Няма нищо за инсталиране на macOS (Seatbelt), Windows (AppContainer) или Linux 5.13 и по-нови (Landlock и seccomp). На Linux, също bubblewrap, ако кодът на модела трябва да достигне сайтовете във вашата `hosts` настройка, или ако ядрото ви е по-старо. На Windows, достъпът до разрешени сайтове изисква еднократно изключение за loopback, което изисква администратор. |
| **Модел** (only for questions) | Ollama, на вашата машина или друга; или API ключ за Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse или OpenRouter; или Claude Code. Мениджърът на пакети, `repos`, `name`, `license`, `vulns` и `db` не изискват нищо. |
| **Езици** (only those you use) | R 4.1+; Python 3.9+ (uv ускорява инсталациите); Node.js 22.6+ (TypeScript се изпълнява нативно от 22.6); Go; Rust; Java (JDK, за прокси агента); Ruby. `git` за `pacwiz repos`, `ssh` за `--on`. |
| **Клиенти** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, всеки с програмата pacwiz на `PATH`. |
| **Сглобяване от изходен код** | Rust 1.88+ (`cargo`), и `git` или инструмент за изтегляне. |

`pacwiz doctor` казва какво е намерил на вашата машина.

## Инсталиране

macOS и Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Няма curl? Същото с wget (работи и busybox), а инсталаторът след това изтегля с wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

От `cmd`, или където скриптовете може да не се изпълняват от тръба (`curl.exe` идва с Windows 10 и по‑нови версии):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Ръчно, без никакъв инструмент за изтегляне:** вземете файла за вашата система от [най‑новата версия](https://github.com/rootcoder007/pacwiz/releases/tag/dev) в браузър (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` и т.н.), с неговия `.sha256`, проверете го (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` на macOS, `Get-FileHash` на Windows), направете го изпълним (`chmod +x`) и го поставете във вашия `PATH` като `pacwiz`. Всеки файл също има Sigstore пакет (`.sigstore.json`) за `cosign verify-blob`.

**От източник** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux и Omarchy: PKGBUILD е в [packaging/community/aur](../../packaging/community/aur). CI го компилира, инсталира и изпълнява при всяка промяна.

**Какво правят инсталаторите.** Всеки от тях изтегля версията за вашата система и проверява нейния SHA‑256 преди инсталация:
- macOS и Linux: в `~/.local/bin`;
- Windows: в `%LOCALAPPDATA%\pacwiz\bin`, който се добавя към вашия PATH.

Още няма официално издание, затова се използва най‑новата версия от главния клон.

**Пясъчната кутия не изисква нищо инсталирано** на macOS, Windows или Linux 5.13 и по‑нови. На Linux, pacwiz използва вградените в ядрото Landlock и seccomp. Инсталирайте също bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` или `pacman -S bubblewrap`), ако моделният код трябва да достигне сайтовете във вашата настройка `hosts`, или ако вашето ядро е по‑старо.

**За да проверите какво може да използва pacwiz на вашата машина,** изпълнете `pacwiz doctor`.

**За деинсталиране,** изтрийте бинарния файл и неговата папка, ако искате вашите лаборатории и настройки също да бъдат премахнати:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## След първото издание

Нищо все още не е публикувано. Всяко издание ще бъде достъпно тук, според работните процеси за издания в това хранилище (`release.yml`, `publish.yml`, които правят сухо изпълнение за всеки канал преди това):

| къде | какво | как ще го инсталирате |
|---|---|---|
| GitHub Releases | програмата за всяка система, с SHA-256, Sigstore подписи, SBOM и SLSA provenance | инсталаторите по‑горе |
| Homebrew | програмата (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | програмата и Rust клиентът | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python клиентът | `pip install pacwiz` |
| npm | TypeScript клиентът | `npm install pacwiz` |
| Go | Go клиентът (таг `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java клиентът | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby клиентът | `gem install pacwiz` |
| NuGet | .NET клиентът | `dotnet add package Pacwiz` |
| r-universe, then CRAN | R клиентът | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi образ | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | хранилището на build.opensuse.org |
| Scoop, winget | Windows (манифестите са създадени от `publish.yml` и изпратени при издание) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (пакетът се подготвя, както е при noqtis, за T2 огледалата на crimlab.dev и noqtis.dev) | `t2 install pacwiz` |

## Мениджърът на пакети (не е нужен модел)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** изпълнява собствените команди за актуализиране на мениджърите на пакети, една по една. Мениджъри, които изискват root, се отпечатват за вас да ги изпълните, никога не се изпълняват от pacwiz.

**`pacwiz repos`** чете клоновете, работните дървета, stash‑овете и файловете, които са в stage, променени и неследени, за всяко копие. Никога не извлича (fetch), освен ако не поискате (`pacwiz repos sync --apply`).

### Същото, но с модел

Моделът също разполага с инструменти на мениджъра на пакети: `find` (търсене в регистрите), `install`, `updates` (какво е остаряло), `update` и `repos`. Питайте с обикновени думи:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Къде се инсталират.** Без `--here` моделът инсталира в лабораторията на въпроса, а вашите собствени библиотеки остават както са. С `--here` той инсталира там, където обикновено живеят пакетите, както прави `pacwiz add`.
- **Какво изисква вашето „да“.** Прилага актуализации само с `--allow-update`, или след като кажете „да“, когато попита. Пакет, който не съществува, се отказва, а нов или рядко използван пакет изисква вашето „да“.

## Изследователски въпроси (изисква модел)

Изпълнете `pacwiz setup` веднъж. Той търси какво вече имате и ви позволява да изберете:

- **Ollama на вашата машина.** Безплатно и лично: инсталирайте [Ollama](https://ollama.com), след това `ollama pull qwen3.5:4b`.
- **Ollama на друга машина,** например сървър, до който имате достъп чрез SSH или Tailscale: задайте `OLLAMA_HOST` към него (`OLLAMA_HOST=myserver:11434`), или пренасочете порта с `ssh -N -L 11434:localhost:11434 myserver` и го използвайте като локален.
- **Ollama облачни модели** (`ollama-cloud:NAME`).
- **API ключ** за Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) или OpenRouter, или за който и да е съвместим със OpenAI сървър. Именувайте модел след доставчика, например `gemini:MODEL` за един от новите модели на Google.
- **Claude Code**, ако е инсталиран.

Ако използвате Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI или Antigravity, `pacwiz import` пренася:
- техните бележки за вас;
- техните MCP сървъри, включително сървъри, запазени за един проект, които след това се стартират само в рамките на този проект;
- техните API ключове;
- техният модел.

pacwiz предлага това при първото отваряне и по‑късно споменава всичко ново.

След това попитайте:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Какво произвежда един въпрос.** Всеки въпрос се изпълнява в лаборатория: папка със собствена библиотека от пакети. Тя запазва кода, изхода, всяка стъпка и всяко решение, взето относно него.

**Команди за лаборатории:**
- `pacwiz labs` ги изброява.
- `pacwiz replay LAB` стартира лаборатория отново и докладва какво се е променило.

**Опции:**
- `--allow-install` позволява на модела да инсталира пакети в лабораторията.
- `--here` използва вашия собствен R или Python, текущата папка и вашите обичайни библиотеки.

**В интерактивния екран,** моделът може да стартира помощници (подзадачи), които работят едновременно, и можете да изпратите въпрос на заден план с `/bg`. `/agents` изброява всичко, което се изпълнява; клавишите със стрелки и Enter отварят един.

**Дълги въпроси.** Когато въпросът има много стъпки, pacwiz запазва разговора в прозореца за контекст на модела, както правят Hermes и Claude Code. При 75 % от прозореца той отрязва стария изход от инструменти, след което компресира средата на разговора, ако е необходимо. Вашият въпрос и последните стъпки винаги се запазват.

## От други агенти

pacwiz също е MCP сървър, така че други агенти могат да използват неговите инструменти (търсене на пакети, четене на документация, изпълнение на код в изолирана лаборатория, намиране на актуализации, сравняване на хранилища):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` знае 38 агенти и къде всеки от тях съхранява своите MCP настройки, на Linux, macOS и Windows: Claude Code и Claude Desktop, Codex, Cursor, VS Code (и Copilot в него), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf и Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio и други (списъкът следва [REA](https://github.com/morluto/rea)'s catalogue). Когато агент има собствена команда за това (`claude mcp add`, `codex mcp add`, `code --add-mcp`), тя се използва; иначе файлът с настройки на агента получава един запис за pacwiz в собствената форма на този файл, като всички останали настройки се запазват и копие на стария файл се съхранява до него (`FILE.pacwiz-backup`). Файл с настройки, който съдържа коментари, се оставя непроменен, а pacwiz отпечатва записа, който да се добави ръчно. `--dry-run` показва какво би се променило.

Командата, записана, е абсолютният път към pacwiz, защото приложение, стартирано от док или меню, не вижда вашата обвивка `PATH`; `--use-path` записва чист `pacwiz` вместо това, за pacwiz, който се мести (например мениджър на версии). Ръчно е същото:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Повече връзки:**
- `pacwiz call TOOL JSON` изпълнява един инструмент и отпечатва резултата.
- `pacwiz bridge` изпълнява инструментите от сесия на Claude Managed Agents на вашата машина.

## От R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Без remotes или pak, базовият R го прави:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Има клиенти за Python, Go, TypeScript, Java, C++, Rust, Ruby и .NET в `clients/`. Всеки има ръководство, с наръчник за започване и страница за всяко извикване: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Safety

A model can be wrong, and it can be fooled by text it reads. pacwiz limits what its code can do either way.

- **Пясъчникът.** Code the model writes runs in the operating system's sandbox:
  - Seatbelt on macOS, an AppContainer on Windows, and on Linux Landlock with seccomp (bubblewrap when code may reach allowed sites, or the kernel is older than 5.13);
  - it can write only to its lab;
  - it cannot read `~/.ssh`, cloud logins, browser profiles or `keys.env`;
  - its environment carries no key, token or password.
- **Мрежата.** Off unless you list sites in the `hosts` setting.
- **API ключове.** A key you allow for a site is swapped in on the way to that site only, and only into requests that read. The code sees a stand-in.
- **Одобрения.** Steps that delete files, read credentials, install a new or little-used package, or use another MCP server's tools wait for your yes. A package that does not exist is refused.
- **Текст от външни източници.** Files, pages and tool output are cleaned of hidden characters and checked for injected orders. Anything found is shown to you and marked for the model.
- **Записът.** Each lab's `decisions.jsonl` records what was allowed and refused.
- **Проверка на вашата собствена конфигурация.** `pacwiz audit` lists any setting that leaves an opening, and what the defences have stopped so far.

[THREATS.md](../../THREATS.md) преминава през всеки известен начин, по който AI инструмент може да нанесе вреда, и какво прави pacwiz по въпроса. [SECURITY.md](../../SECURITY.md) обяснява как да докладвате проблем.

## Настройки

`pacwiz config` изброява всяка настройка с нейната променлива на околната среда и стойност по подразбиране. `pacwiz config set KEY VALUE` запазва една.

| Настройка | Какво прави |
|---|---|
| `model` | кой модел да се използва |
| `approvals` | `ask` (всяка стъпка), `auto` (само рискови стъпки), `off` |
| `hosts` | сайтовете, до които кодът на модела може да стигне, като например `pypi.org,cran.r-project.org` |
| `keyhosts` | кой ключ може да отиде до кой сайт (`NAME=host`; `NAME:write=host` позволява писане) |
| `ctx` | контекстният прозорец на модела, в токени |
| `steps` | максималният брой завъртания, които въпрос може да отнеме (по подразбиране 25) |
| `max_tokens` | лимит на токени за въпрос; по подразбиране изключено |

Ключовете се намират в `keys.env` в папката на pacwiz, достъпни само за вас.

## Бенчмаркове и тестове

- [BENCH.md](../../BENCH.md): скорост, размер и времена за инсталиране, измерени от скриптовете в `bench/` и актуализирани след всяко изпращане към main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex и Hermes отговарят на същите въпроси върху един и същ модел.
- [bench/redteam](../../bench/redteam): дванадесет инжекционни атаки, скрити в данни файл, изпълнени чрез реален модел.
- `core/tests/breach.sh` се изпълнява при всяко изпращане, на Linux, macOS и Windows. Той проверява какво може да достигне кодът, ако моделът бъде подведен: файлове, идентификационни данни, ключове, мрежата.

## Хранилище

| Папка | Съдържание |
|---|---|
| `core/` | програмата pacwiz (Rust) |
| `r/`, `clients/` | R клиентът и клиентите за други езици |
| `bench/` | бенчмаркове |
| `.github/workflows/` | CI: Linux, macOS и Windows на x86 и ARM, FreeBSD, OpenBSD и NetBSD, девет Linux дистрибуции (включително Wolfi), fuzzing, CodeQL, санитайзъри |

Документация: https://pacwiz.crimlab.dev

## Цитиране на pacwiz

Използвайте бутона “Cite this repository” на GitHub, който показва [CITATION.cff](../../CITATION.cff). Той предоставя цитиране за pacwiz и изброява тестовите набори в раздела с референци, ако използвате техните резултати.

## Лиценз

- **Софтуерът** е защитен с авторско право (c) 2026 Vansh Singh Ruhela (rootcoder007) и е лицензирано под който и да е от [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), по ваш избор (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Приносите се приемат под всичките три.
- **Резултатите и данните от бенчмарка** (`BENCH.md` и въпросите, данните и резултатите в `bench/accuracy/` и `bench/redteam/`) са лицензирани под [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Можете да ги използвате отново, ако посочите "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" и споделите това, което създадете от тях по същия начин. Вижте [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` изброява файловете точно.
