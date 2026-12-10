<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · **Български**</sub>

</div>
<!-- /languages -->

> Български: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz инсталира и актуализира пакети за седем езика, следи копията на вашите git хранилища и, ако му предоставите модел, отговаря на изследователски въпроси, като изпълнява код в пясъчник.

Мениджърът на пакети работи самостоятелно, без изкуствен интелект. С модел можете също така да го поискате с обикновени думи: инсталирайте тези пакети, какво е остаряло, актуализирайте тези мениджъри.

## Разпространение на хранилища и какво прави pacwiz

Кодиращите агенти клонират, копират и добавят worktrees свободно, като един и същи проект се появява в множество папки и на няколко машини. На машината, на която се разработва pacwiz, `pacwiz repos` открити, на 2026-12-09:

| | |
|---|---|
| проекти | 49 |
| копия от тях (клони, копирани папки, worktrees) | 258 |
| worktrees | 151 |
| най‑много копия на един проект | 60 |
| копия, съдържащи комити, които никога не са били изпратени | 104 |
| копия, изоставащи от отдалеченото | 128 |
| резервни копия, без нищо, което основното няма | 83 |

Работата, извършена в копие, което е изоставащо, може при push да отмени работа, вече налична в GitHub; работата, оставена в резервно копие, е лесно да се загуби. pacwiz държи това под контрол:

- `pacwiz repos` групира всяко копие по първия му commit, назовава основното и за всяко посочва дали е актуално, изоставащо, съдържа непратени комити или променени файлове, или е резервно.
- `pacwiz repos check --push` излиза с код 1 в копие, от което е рисковано да се прави push, а `pacwiz repos guard` инсталира тази проверка като pre‑push hook; `pacwiz repos check hook` е същото за Claude Code hook, така че агентът се спира преди да направи push от остаряло копие.
- `pacwiz repos sync --apply` бързо преместване (fast‑forward) на основните копия; `pacwiz repos tidy --apply` премества резервните копия в таван и никога не ги изтрива.
- `pacwiz repos --on machine1,machine2` прави същото между машини, чрез ssh.
- Моделът го има като инструмент `repos` и го извиква преди commit или push, когато не е сигурен коя папка е истинското хранилище.

## Употреби

- **Настройте проект на няколко езика едновременно.** `pacwiz add fixest pypi:polars npm:typescript` инсталира всеки пакет там, където съответният език го очаква, заедно с неговите зависимости. Пакет, който вече е наличен, но е по‑стар от най‑новото си издание (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) се актуализира, и pacwiz съобщава за това, вместо старата копия да се запази, защото нещо е инсталирано. Неговите зависимости, които имат по‑нова версия (R и Python), се изброяват и предлагат също; `pacwiz add --deps` ги актуализира без запитване.

- **Поддържайте цялата машина актуална.** `pacwiz up` пита 24‑те пакетни мениджъра, които познава, какво е остаряло (Homebrew, apt, apk, npm, uv, cargo, R, winget и Scoop сред тях), и проверява git клоновете и GitHub инсталациите, които никой мениджър не следи. `pacwiz up --apply` ги актуализира.

- **Престанете да работите в грешната копия на хранилище.** При същия проект, клониран на няколко места, `pacwiz repos` указва коя копия е актуална, а кои са задъхани или съдържат непушнати промени. `pacwiz repos guard` добавя проверка, която спира push от остаряла копия. `pacwiz repos --on machine1,machine2` сравнява копията на няколко машини чрез ssh и казва коя машина има най‑новата.

- **Проверете статистическо твърдение с реален код.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` има модел, който изпълнява и отговаря с числата и кода, който ги е генерирал. Всеки етап се запазва, и `pacwiz replay` го изпълнява отново след актуализация на пакет, за да покаже какво се е променило.

- **Предайте на рецензента средата, а не само отговора.** `pacwiz export LAB` записва каква стъпка от въпрос е заредена, с точните версии (`renv.lock`, `requirements.txt`, `package.json`), самите стъпки, `run.sh` и Dockerfile, така че резултатът да може да се възстанови и изпълни отново без pacwiz.

- **Анализирайте файл с данни без да предавате машината си на модел.** `pacwiz aye --data survey.csv "..."` изпълнява кода на модела в пясъчник: пише само в своя лаб, не може да чете вашите идентификационни данни и не достига до уебсайт, който не сте разрешили.

- **Проверете име преди да публикувате.** `pacwiz name mylib` запитва 33 регистъра и дистрибуции наведнъж (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub и др.) и казва къде името е заето и къде е свободно. Регистър, който не отговори, се докладва като такъв, никога като свободен.

- **Прочетете всяка база данни.** `pacwiz db TARGET` изброява, описва и заявява SQLite, PostgreSQL, MySQL и MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, файлове Parquet/CSV/JSON и ArcticDB, всеки чрез свой драйвер, само за четене, в пясъчника; моделът получава същото като db инструмента. DuckDB замества PostgreSQL и MySQL, където техният драйвер не се инсталира.

- **Използвайте го от вашия редактор.** `pacwiz editor install nvim` добавя :Pacwiz (запитване, с избора), :PacwizRun (буфера в пясъчник) и докладите към Neovim; `pacwiz editor install obsidian VAULT` позволява на бележка в Obsidian да запита pacwiz и да изпълни кодовите блокове, като отговорите се запазват в бележката.

- **Отстранете известни уязвимости преди да пуснете продукта.** `pacwiz vulns` проверява всяка зависимост (Rust, npm, R, Python, Ruby, .NET, Go) спрямо OSV.dev: какво заключват lock‑файловете, в папката и във всяка подпапка (Cargo.lock, package‑lock.json, requirements файлове, Gemfile.lock, packages.lock.json, go.sum, renv.lock), никога какво тази машина случайно има инсталирано. OSV.dev събира съвети от GitHub, CVE‑та от NVD и базата данни на всяка екосистема; всяко откритие идва с CVE‑то, тежестта, CWE, дали позволява изпълнение на код от атакуващ (RCE) и версията, която го поправя. `pacwiz vulns --fix` инсталира тези версии със собствените инструменти на проекта (в средата на проекта, никога в системната) и проверява отново, докато не остане нищо. Излиза с ненулев код, докато има останала уязвимост, така че CI може да я блокира; моделът я има като инструмент за уязвимости. `pacwiz vulns --code` чете вашия собствен код, използвайки правилата за сигурност на Semgrep за девет езика и правилата на pacwiz за R, Python и Go код, който обвива C крипто библиотека (непроверени дължини на ключове и буфери, дефект открит в rmorie); Semgrep чете кода и не го изпълнява, а pacwiz го инсталира в собствена папка от хеш‑заключен списък. Познато означава публикувано: дефект, който никой не е докладвал, не е в никоя база данни.

- **Прегледайте R пакет както правят рецензентите на rOpenSci и CRAN.** `pacwiz review` изпълнява goodpractice (R CMD check, тестово покритие ред по ред, сложност, линтери от lintr, правопис и съвети) и, за пакет под статистическите софтуерни стандарти на rOpenSci (`@srrstats` тагове), srr проверява, че всеки стандарт е отговорен. Инструментите и зависимостите на пакета се поставят в собствената библиотека на pacwiz, текущи версии, никога във вашата. Излиза с ненулев код, докато има нещо за поправка, така че CI може да го блокира. Тестовете и примерите на пакета се изпълняват, както вие: това е за вашите собствени пакети, затова не е инструмент, който моделът може да извика.

- **Проверете лицензите, от които зависите.** `pacwiz license` чете под какъв лиценз е всяка зависимост (Rust, npm, R, Python), казва кои съвпадат с вашия лиценз, кои биха привели целия програ̀м под GPL, кои влизат в конфликт и кои лицензи можете да приемете; `pacwiz license Apache-2.0 in GPL-2.0-only` отговаря на един въпрос. При конфликт излиза с ненулев код, така че CI може да го блокира. Чете имена на лицензи, а не текстове: намира въпросите, не е правен съвет.

- **Дайте на други агенти същите инструменти, безопасно.** `pacwiz serve` предлага инструментите на pacwiz на Claude Code, Codex, Cursor и всеки MCP клиент, със същия пясъчник и същите проверки на външен текст. Обратно, `pacwiz mcp add rea` дава на модела на pacwiz [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, и `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; всеки MCP сървър може да бъде добавен по същия начин.

## Изисквания

| | |
|---|---|
| **Системи** | Linux (x86_64, aarch64; glibc или musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): готови за изтегляне. FreeBSD, OpenBSD и NetBSD: компилирани от изходен код от инсталатора (CI изгражда и тества и трите). |
| **Пясъчник** | Нищо не се налага да се инсталира на macOS (Seatbelt), Windows (AppContainer) или Linux 6.2 и по-нови (Landlock и seccomp). На Linux, pacwiz използва bubblewrap, когато е инсталиран, и го изисква, за да може моделният код да достигне сайтовете във вашата `hosts` настройка или на по-стар kernel. Без работещ пясъчник моделният код не се изпълнява (`PACWIZ_SANDBOX=off` го изпълнява без такъв). На Windows, достъпът до разрешените сайтове изисква еднократно изключение за loopback, което изисква администратор. `pacwiz sandbox install` избира по-силен Windows пясъчник вместо това, Claude Code's: той иска администраторски права веднъж, вижте [the sandbox](../../README.md#the-sandbox-on-windows). |
| **Модел** (само за въпроси) | Ollama, на вашата машина или друга; или API ключ за Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (отворен‑теглов Ergo на Amazon) или OpenRouter; или Claude Code. Мениджърът на пакети, `repos`, `name`, `license`, `vulns` и `db` не се нуждаят от нищо. |
| **Езици** (само тези, които използвате) | R 4.1+; Python 3.9+ (uv ускорява инсталациите); Node.js 22.6+ (TypeScript се изпълнява нативно от 22.6); Go; Rust; Java (JDK, за прокси агента); Ruby. `git` за `pacwiz repos`, `ssh` за `--on`. |
| **Клиенти** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, всеки с програмата pacwiz на `PATH`. |
| **Компилиране от изходен код** | Rust 1.89+ (`cargo`), и `git` или инструмент за изтегляне. |

`pacwiz doctor` казва какво е намерил на вашата машина.

## Инсталиране

macOS и Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Няма curl? Същото с wget (busybox's works too), а инсталаторът след това изтегля с wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

От `cmd`, или където скриптовете може да не се изпълняват от тръба (`curl.exe` идва с Windows 10 и по-нови):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Ръчно, без никакъв инструмент за изтегляне:** вземете файла за вашата система от [най-новата версия](https://github.com/rootcoder007/pacwiz/releases/tag/dev) в браузър (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` и т.н.), с неговия `.sha256`, проверете го (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` на macOS, `Get-FileHash` на Windows), направете го изпълним (`chmod +x`) и го поставете във вашия `PATH` като `pacwiz`. Всеки файл също има Sigstore пакет (`.sigstore.json`) за `cosign verify-blob`.

**От източник** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux и Omarchy: PKGBUILD е в [packaging/community/aur](../../packaging/community/aur). CI го компилира, инсталира и изпълнява при всяка промяна.

**Какво правят инсталаторите.** Всеки от тях изтегля версията за вашата система и проверява нейния SHA-256 преди инсталиране, както и Sigstore подписа, когато [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) е инсталиран (`PACWIZ_REQUIRE_SIGNATURE=1` прави подписа задължителен):
- macOS и Linux: в `~/.local/bin`;
- Windows: в `%LOCALAPPDATA%\pacwiz\bin`, което се добавя към вашия PATH.

Още няма официално издание, затова се взема най-новата версия от главния клон.

**Пясъчната кутия не изисква нищо инсталирано** на macOS, Windows или Linux 6.2 и по-нови, където pacwiz използва вградените в ядрото Landlock и seccomp. Инсталирайте също bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` или `pacman -S bubblewrap`): pacwiz го предпочита в Linux, позволява на моделния код да достъпи сайтовете във вашата `hosts` настройка и е необходим при по-старо ядро. Без работеща пясъчна кутия моделният код не се изпълнява.

**За да проверите какво може да използва pacwiz на вашата машина,** изпълнете `pacwiz doctor`.

**За деинсталиране,** изтрийте изпълнимия файл и неговата папка, ако искате вашите лаборатории и настройки също да бъдат премахнати:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## След първото издание

Нищо все още не е публикувано. Всяко издание ще бъде достъпно тук, от работните процеси за издания в това хранилище (`release.yml`, `publish.yml`, които правят сухо изпълнение за всеки канал преди това):

| къде | какво | как ще инсталирате |
|---|---|---|
| GitHub Releases | програмата за всяка система, с SHA-256, подписи от Sigstore, SBOM и SLSA provenance | инсталаторите по-горе |
| Homebrew | програмата (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | програмата и Rust клиента | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python клиента | `pip install pacwiz` |
| npm | TypeScript клиента | `npm install pacwiz` |
| Go | Go клиента (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java клиента | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby клиента | `gem install pacwiz` |
| NuGet | .NET клиента | `dotnet add package Pacwiz` |
| r-universe, then CRAN | R клиента | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi образ | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | хранилището на build.opensuse.org |
| Scoop, winget | Windows (манифестите са създадени от `publish.yml` и изпратени при издаване) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (пакетът се подготвя, както е при noqtis, за T2 огледалата на crimlab.dev и noqtis.dev) | `t2 install pacwiz` |

## Мениджърът на пакети (не е необходим модел)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** изпълнява собствените команди за актуализиране на мениджърите на пакети, една по една. Мениджъри, които изискват root, се отпечатват за вас да ги изпълните, никога не се изпълняват от pacwiz.

**`pacwiz repos`** чете клоновете, работните дървета, stash‑овете и индексираните, променени и неотслежвани файлове на всяко копие. Никога не извлича, освен ако не поискате (`pacwiz repos sync --apply`).

### Същото, но с модел

Моделът също има инструментите на мениджъра на пакети: `find` (търсене в регистрите), `install`, `updates` (какво е остаряло), `update` и `repos`. Питайте с обикновени думи:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Къде се инсталират.** Без `--here` моделът инсталира в лабораторията на въпроса, а вашите собствени библиотеки остават както са. С `--here` той инсталира там, където обикновено живеят пакетите, както прави `pacwiz add`.
- **Какво изисква вашето съгласие.** Той прилага актуализации само с `--allow-update`, или след като кажете „да“, когато попита. Пакет, който не съществува, се отказва, а нов или рядко използван пакет изисква вашето съгласие.

## Изследователски въпроси (изисква модел)

Изпълнете `pacwiz setup` веднъж. Той търси какво вече имате и ви позволява да изберете:

- **Ollama на вашата машина.** Безплатно и лично: инсталирайте [Ollama](https://ollama.com), след това `ollama pull qwen3.5:4b`.
- **Ollama на друга машина,** например сървър, до който се достъпва чрез SSH или Tailscale: задайте `OLLAMA_HOST` към него (`OLLAMA_HOST=myserver:11434`), или пренасочете порта с `ssh -N -L 11434:localhost:11434 myserver` и го използвайте като локален.
- **Ollama облачни модели** (`ollama-cloud:NAME`).
- **API ключ** за Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, по подразбиране Amazon's open-weight Ergo 1.0 като `global.amazon.ergo-1.0`, с `AWS_BEARER_TOKEN_BEDROCK` и `AWS_REGION`) или OpenRouter, или който и да е съвместим със OpenAI сървър. Отворените тежести на Ergo (`Amazon-FMR/Ergo` на Hugging Face), обслужвани от vLLM или SGLang, работят през съвместимия с OpenAI маршрут. Именувайте модел след доставчика, например `gemini:MODEL` за един от новите модели на Google.
- **Claude Code**, ако е инсталиран.

Ако използвате Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI или Antigravity, `pacwiz import` пренася:
- техните бележки за вас;
- техните MCP сървъри, включително сървъри, запазени за един проект, които след това се стартират само в рамките на този проект;
- техните API ключове;
- техният модел.

pacwiz предлага това при първото отваряне, и по‑късно споменава всичко ново.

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
- `pacwiz replay LAB` изпълнява лаборатория отново и докладва какво се е променило.

**Опции:**
- `--allow-install` позволява на модела да инсталира пакети в лабораторията.
- `--here` използва вашия собствен R или Python, текущата папка и вашите обичайни библиотеки.

**В интерактивния екран,** моделът може да стартира помощници (подзадачи), които работят едновременно, и можете да изпратите въпрос на заден план с `/bg`. `/agents` изброява всичко, което се изпълнява; клавишите със стрелки и Enter отварят едно.

**Дълги въпроси.** Когато въпросът има много стъпки, pacwiz запазва разговора в рамките на контекстния прозорец на модела, както правят Hermes и Claude Code. При 75 % от прозореца той отрязва стария изход от инструменти, след което компресира средата на разговора, ако е необходимо. Вашият въпрос и последните стъпки винаги се запазват.

## От други агенти

pacwiz е също MCP сървър, така че други агенти могат да използват неговите инструменти (търсене на пакети, четене на документация, изпълнение на код в изолирана лаборатория, намиране на актуализации, сравняване на хранилища). Начинът, по който всеки агент добавя това:

| Агент | Добавете pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, след това `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, след това `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), или разширението в [integrations/vscode](../../integrations/vscode) (една `pacwiz.path` настройка за pacwiz, който не е на `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Всеки от тях изпълнява `pacwiz serve`, затова програмата pacwiz трябва да бъде инсталирана първо.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` знае 38 агенти и къде всеки от тях съхранява своите MCP настройки, на Linux, macOS и Windows: Claude Code и Claude Desktop, Codex, Cursor, VS Code (и Copilot в него), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf и Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio и други (списъкът следва каталога на [REA](https://github.com/morluto/rea)). Когато агент има собствена команда за това (`claude mcp add`, `codex mcp add`, `code --add-mcp`), се използва тя; иначе файлът с настройки на агента получава един запис за pacwiz в собствената форма на този файл, като всички останали настройки се запазват и се съхранява копие на стария файл до него (`FILE.pacwiz-backup`). Файл с настройки, съдържащ коментари, се оставя непроменен, а pacwiz отпечатва записа, който да се добави ръчно. `--dry-run` показва какво би се променило.

Командата, записана, е абсолютният път към pacwiz, защото приложение, стартирано от док или меню, не вижда вашата обвивка `PATH`; `--use-path` записва чист `pacwiz` вместо това, за pacwiz, който се мести (например мениджър на версии). Ръчно е същото:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Повече връзки:**
- `pacwiz call TOOL JSON` изпълнява един инструмент и отпечатва резултата.
- `pacwiz bridge` изпълнява инструментите на сесия Claude Managed Agents на вашата машина.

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

## Безопасност

Моделът може да греши и може да бъде заблуден от текста, който чете. pacwiz ограничава какво може да прави неговият код, независимо от това.

- **Пясъчникът.** Кодът, който моделът пише, се изпълнява в пясъчника на операционната система:
  - Seatbelt на macOS, AppContainer на Windows (или, по избор, пясъчникът по‑долу) и на Linux bubblewrap или Landlock със seccomp (Linux 6.2 и по‑нови) без него; без нищо, кодът на модела не се изпълнява;
  - може да записва само в своята лаборатория;
  - не може да чете `~/.ssh`, облачни входове, профили на браузъри или `keys.env`;
  - неговата среда не съдържа ключ, токен или парола.

  <a id="the-sandbox-on-windows"></a>В Windows, `pacwiz sandbox install` избира пясъчника на [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), този, който използва Claude Code, вграден в pacwiz. Кодът на модела тогава се изпълнява като локален акаунт със собствена идентичност, под токен с ограничено писане, а Windows Filtering Platform позволява на този акаунт да достъпи само прокси сървъра на pacwiz, така че мрежата са сайтовете в `hosts` и нищо друго. Вашият профил остава затворен за него. Инсталацията е за цялата машина, иска администраторски права веднъж и се споделя със sandbox-runtime, когато и той е инсталиран; sandbox-runtime нарича своята Windows поддръжка алфа. `pacwiz sandbox off` се връща към AppContainer, `pacwiz sandbox uninstall` премахва инсталацията, `pacwiz sandbox status` я показва.
- **Мрежата.** Изключена, освен ако не изброите сайтове в настройката `hosts`.
- **API ключове.** Ключ, който разрешите за сайт, се заменя само по пътя към този сайт и само в заявки, които четат. Кодът вижда заместител.
- **Одобрения.** Стъпки, които изтриват файлове, четат идентификационни данни, инсталират нов или рядко използван пакет, или използват инструменти от друг MCP сървър, чакат вашето съгласие. Пакет, който не съществува, се отказва.
- **Текст от външни източници.** Файлове, страници и изход от инструменти се почистват от скрити знаци и се проверяват за вмъкнати команди. Всичко открито се показва на вас и се маркира за модела.
- **Записът.** `decisions.jsonl` на всяка лаборатория записва какво е било разрешено и отказано.
- **Проверка на собствената ви конфигурация.** `pacwiz audit` изброява всяка настройка, която оставя отворен прозорец, и какво са спряли защитите досега.

[THREATS.md](../../THREATS.md) преминава през всеки известен начин, по който AI инструмент може да навреди и какво прави pacwiz по въпроса. [SECURITY.md](../../SECURITY.md) описва как да докладвате проблем.

## Настройки

`pacwiz config` изброява всяка настройка с нейната променлива на средата и стойност по подразбиране. `pacwiz config set KEY VALUE` записва една.

| Настройка | Какво прави |
|---|---|
| `model` | кой модел да се използва |
| `approvals` | `ask` (всеки етап), `auto` (само рискови етапи), `off` |
| `hosts` | сайтове, до които кодът на модела може да стигне, като например `pypi.org,cran.r-project.org` |
| `keyhosts` | кой ключ може да отиде до кой сайт (`NAME=host`; `NAME:write=host` позволява записване) |
| `ctx` | контекстният прозорец на модела, в токени |
| `steps` | най‑много завъртания, които един въпрос може да има (по подразбиране 25) |
| `max_tokens` | лимит на токени за въпрос; изключено по подразбиране |

Ключовете се намират в `keys.env` в папката на pacwiz, достъпни само за вас.

## Бенчмаркове и тестове

- [BENCH.md](../../BENCH.md): скорост, размер и времена за инсталиране, измерени от скриптовете в `bench/`. Нощният `bench` работен процес го регенерира: всяко изпълнение показва новите таблици на страницата със сумиране и ги запазва като артефакт `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex и Hermes отговарят на същите въпроси върху същия модел.
- [bench/redteam](../../bench/redteam): дванадесет инжекционни атаки, скрити в данни файл, изпълнени през реален модел.
- `core/tests/breach.sh` се изпълнява при всяко изпращане, на Linux, macOS и Windows. Той проверява какъв код може да достигне, ако моделът бъде подведен: файлове, идентификационни данни, ключове, мрежата.

## Хранилище

| Папка | Съдържание |
|---|---|
| `core/` | програмата pacwiz (Rust) |
| `r/`, `clients/` | R клиентът и клиентите за други езици |
| `bench/` | бенчмаркове |
| `.github/workflows/` | CI: Linux, macOS и Windows на x86 и ARM, FreeBSD, OpenBSD и NetBSD, девет Linux дистрибуции (включително Wolfi), fuzzing, CodeQL, санитайзъри |

Документация: https://pacwiz.crimlab.dev

## Citing pacwiz

Използвайте бутона „Cite this repository“ на GitHub, който чете [CITATION.cff](../../CITATION.cff). Той предоставя цитиране за pacwiz и изброява тестовете в раздела „References“, ако използвате техните резултати.

## Лиценз

- **Софтуерът** е защитен с авторско право (c) 2026 Vansh Singh Ruhela (rootcoder007) и е лицензирано под който и да е от [Apache License 2.0](../../LICENSE-APACHE), [BSD 3‑Clause License](../../LICENSE-BSD) или [MIT License](../../LICENSE-MIT), по ваш избор (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Приносите се приемат под всичките три.  
- **Резултатите от бенчмарка и данните** (`BENCH.md` и въпросите, данните и резултатите в `bench/accuracy/` и `bench/redteam/`) са лицензирани под [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Можете да ги използвате отново, ако посочите „pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)“ и споделите това, което създадете от тях по същия начин. Вижте [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` изброява файловете точно.
