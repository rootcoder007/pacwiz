<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Roman Urdu: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source ac4a06f0f14ae567 -->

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

pacwiz saat zubano ke liye packages install aur update karta hai, aapke git repositories ki copies ka record rakhta hai, aur agar aap isko ek model dete hain, to sandbox mein code chalakar research ke sawalat ke jawab deta hai.

Package manager apne aap kaam karta hai, bina AI ke. Ek model ke saath, aap seedhe alfaaz mein bhi is se keh sakte hain: in packages ko install karo, kya outdated hai, in managers ko update karo.

## Repository ka phailav, aur pacwiz is ke baare mein kya karta hai

Coding agents clone, copy aur worktrees azaadi se add karte hain, aur ek hi project kai folders aur kai machines par mil jata hai. Us machine par jahan pacwiz develop kiya gaya hai, `pacwiz repos` mila, 2026-12-09 ko:

| | |
|---|---|
| projects | 49 |
| unke copies (clones, copied folders, worktrees) | 258 |
| worktrees | 151 |
| ek project ki sab se zyada copies | 60 |
| wo copies jinmein commits hain jo kabhi push nahi hue | 104 |
| wo copies jo apne remote se peeche hain | 128 |
| spare copies, jismein wo cheez nahi hai jo main copy mein kami hai | 83 |

Ek copy jo peeche hai usmein kiya gaya kaam push karne par GitHub par pehle se maujood kaam ko undo kar sakta hai; spare copy mein chhoda gaya kaam asani se kho sakta hai. pacwiz is ko haath mein rakhta hai:

- `pacwiz repos` har copy ko uske pehle commit ke mutabiq group karta hai, main copy ka naam rakhta hai, aur har ek ke liye batata hai ke wo current hai, peeche hai, unpushed commits ya changed files rakhta hai, ya spare hai.
- `pacwiz repos check --push` us copy mein exit 1 karta hai jahan se push karna risky hota hai, aur `pacwiz repos guard` is check ko pre‑push hook ke taur par install karta hai; `pacwiz repos check hook` Claude Code hook ke liye bhi yehi hai, taake agent ko stale copy se push karne se pehle roka ja sake.
- `pacwiz repos sync --apply` main copies ko fast‑forward karta hai; `pacwiz repos tidy --apply` spare copies ko attic mein shift karta hai aur kabhi delete nahi karta.
- `pacwiz repos --on machine1,machine2` ye kaam machines ke beech, ssh ke zariye, bhi karta hai.
- Model is `repos` tool ke taur par rakhta hai, aur commit ya push karne se pehle isay call karta hai jab ye sure na ho ke kaunsa folder asal repository hai.

## Usages

- **Ek project ko kai zubano mein aik saath set up karein.** `pacwiz add fixest pypi:polars npm:typescript` har package ko uski apni zubaan ke mutabiq install karta hai, uski dependencies ke saath. Jo package pehle se maujood hai lekin uske sab se naye release se purana hai (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) usay update kiya jata hai, aur pacwiz yeh batata hai, baghair purane copy ko rakhne ke jab koi cheez install ho. Unki dependencies jo naye release (R aur Python) rakhti hain, unko bhi list kiya jata hai aur pesh kiya jata hai; `pacwiz add --deps` unhein baghair poochay update karta hai.

- **Puri machine ko up-to-date rakhein.** `pacwiz up` 24 package managers se poochta hai ke kya outdated hai (Homebrew, apt, apk, npm, uv, cargo, R, winget aur Scoop waghera), aur git clones aur GitHub installs ko check karta hai jo koi manager track nahi karta. `pacwiz up --apply` unhein update karta hai.

- **Repository ki galat copy mein kaam karna band karein.** Jab ek hi project kai jagahon par clone kiya gaya ho, `pacwiz repos` batata hai ke kaunsi copy current hai aur kaunsi pichhe hai ya unpushed kaam rakhti hai. `pacwiz repos guard` ek check add karta hai jo stale copy se push ko rokta hai. `pacwiz repos --on machine1,machine2` kai machines par ssh ke zariye copies ka muqabla karta hai aur batata hai ke kaunsi machine ke paas sab se nayi copy hai.

- **Real code ke saath statistical claim ko check karein.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ke paas model dono run karta hai aur numbers aur code ke saath jawab deta hai jo unko generate karta hai. Har step rakha jata hai, aur `pacwiz replay` package update ke baad phir se run karta hai taake dikhaya ja sake kya badla.

- **Reviewer ko sirf answer nahi, balki environment bhi dein.** `pacwiz export LAB` likhta hai ke har step jo sawal ka load hua, bilkul unhi versions (`renv.lock`, `requirements.txt`, `package.json`), steps khud, `run.sh` aur ek Dockerfile, taake natija bina pacwiz ke dobara banaya aur run kiya ja sake.

- **Apni machine ko model ko dene baghair data file ka analysis karein.** `pacwiz aye --data survey.csv "..."` model ka code sandbox mein chalata hai: yeh sirf apne lab mein likhta hai, aapke credentials nahi padh sakta, aur koi website nahi access karta jo aap ne allow nahi ki.

- **Publish karne se pehle naam check karein.** `pacwiz name mylib` ek saath 33 registries aur distributions se poochta hai (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, the AUR, Nixpkgs, Docker Hub, GitHub aur mazeed) aur batata hai ke naam kahaan liya gaya hai aur kahaan free hai. Jo registry jawab nahi deti, usko aise hi report kiya jata hai, kabhi free nahi.

- **Kisi bhi database ko read karein.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL aur MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON files aur ArcticDB ko list, describe aur query karta hai, har ek apne driver ke zariye, read-only, sandbox mein; model ko db tool jaisa hi milta hai. DuckDB PostgreSQL aur MySQL ke liye stand karta hai jab unka driver install nahi hota.

- **Isay apne editor se istemal karein.** `pacwiz editor install nvim` :Pacwiz (ask, selection ke saath), :PacwizRun (sandboxed lab mein buffer) aur reports ko Neovim mein add karta hai; `pacwiz editor install obsidian VAULT` ek Obsidian note ko pacwiz se poochne aur uske code blocks run karne deta hai, jawab note mein rakhe jate hain.

- **Ship karne se pehle known vulnerabilities ko fix karein.** `pacwiz vulns` har dependency (Rust, npm, R, Python, Ruby, .NET, Go) ko OSV.dev ke against check karta hai: lockfiles kya pin karte hain, folder mein aur har subfolder mein (Cargo.lock, package-lock.json, requirements files, Gemfile.lock, packages.lock.json, go.sum, renv.lock), lekin is machine par jo installed hai usko nahi. OSV.dev GitHub ki advisories, NVD ke CVEs aur har ecosystem ke apne database ikatha karta hai; har finding ke saath uska CVE, severity, CWE, kya yeh attacker ko code chalane (RCE) ki ijazat deta hai, aur wo version jo fix karta hai. `pacwiz vulns --fix` un versions ko project ke apne tools se install karta hai (project ke environment mein, aapke system mein nahi) aur dubara check karta hai jab tak kuch na bache. Yeh non-zero exit karta hai jab tak koi bacha ho, is liye CI is par gate kar sakta hai; model isay vulns tool ke taur par rakhta hai. `pacwiz vulns --code` aapka apna code padhta hai, Semgrep ke security rules ke saath nau zubano ke liye aur pacwiz ke rules R, Python aur Go code ke liye jo C crypto library ko wrap karta hai (unchecked key aur buffer lengths, rmorie mein milne wali flaw); Semgrep code ko padhta hai aur koi bhi execute nahi karta, aur pacwiz usay apne folder mein hash‑locked list se install karta hai. Known ka matlab published hai: koi flaw jo kisi ne report nahi ki, wo kisi bhi database mein nahi hota.

- **R package ko rOpenSci aur CRAN reviewers ki tarah review karein.** `pacwiz review` goodpractice chalata hai (R CMD check, test coverage line by line, complexity, lintr ke linters, spelling aur uski advice) aur, rOpenSci ke statistical software standards (`@srrstats` tags) ke tehat package ke liye, srr check karta hai ke har standard address hua hai. Tools aur package ki dependencies pacwiz ke apne library mein jati hain, current versions, kabhi aapke nahi. Yeh non-zero exit karta hai jab tak koi cheez fix honi ho, is liye CI gate kar sakta hai. Package ke apne tests aur examples run hote hain, jaise aap: yeh aapke apne packages ke liye hai, is liye yeh model ka tool nahi jo call kiya ja sake.

- **Aapki dependencies ke licences ko check karein.** `pacwiz license` padhta hai ke har dependency kis licence ke under hai (Rust, npm, R, Python), batata hai kaunse aapke licence ke saath match karte hain, kaunse poore program ko GPL ke under le jayenge, kaunse conflict karte hain, aur kaunse licences aap le sakte hain; `pacwiz license Apache-2.0 in GPL-2.0-only` ek sawal ka jawab deta hai. Yeh conflict par non-zero exit karta hai, is liye CI gate kar sakta hai. Yeh licence ke naam padhta hai, texts nahi: yeh sawalat dhoondta hai, yeh legal advice nahi hai.

- **Dusre agents ko bhi wahi tools safe tareeke se dein.** `pacwiz serve` pacwiz ke tools Claude Code, Codex, Cursor aur kisi bhi MCP client ko offer karta hai, same sandbox aur bahar se aane wale text par same checks ke saath. Ulta, `pacwiz mcp add rea` pacwiz ke model ko [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, aur `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling deta hai; koi bhi MCP server isi tarah add kiya ja sakta hai.

## ضروریات

| | |
|---|---|
| **نظامات** | Linux (x86_64, aarch64; glibc ya musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): ready-built. FreeBSD, OpenBSD aur NetBSD: installer ke zariye source se banaye gaye (CI teenon ko build aur test karta hai). |
| **سینڈ باکس** | macOS (Seatbelt), Windows (AppContainer) ya Linux 6.2 aur baad (Landlock aur seccomp) par kuch install karne ki zarurat nahi. Linux par, pacwiz bubblewrap ka istemal karta hai jab ye installed ho, aur model code ko aapke `hosts` setting mein sites tak pohanchne ke liye ya purane kernel par iski zarurat hoti hai. Agar koi kaam karta sandbox na ho, to model code nahi chal sakta (`PACWIZ_SANDBOX=off` isko bina sandbox ke chalata hai). Windows par, allowed sites tak pohanchne ke liye ek martaba loopback exemption ki zarurat hoti hai, jo administrator mangta hai. |
| **ایک ماڈل** (صرف سوالات کے لیے) | Ollama, aapke machine par ya kisi aur par; ya Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Amazon ka open-weight Ergo) ya OpenRouter ke liye API key; ya Claude Code. Package manager, `repos`, `name`, `license`, `vulns` aur `db` ko koi zarurat nahi. |
| **زبانیں** (صرف وہ جو aap istemal karte hain) | R 4.1+; Python 3.9+ (uv installs ko tez karta hai); Node.js 22.6+ (TypeScript 22.6 se native chalti hai); Go; Rust; Java (ek JDK, proxy agent ke liye); Ruby. `git` for `pacwiz repos`, `ssh` for `--on`. |
| **کلائنٹس** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, har ek ke paas pacwiz program `PATH` par hai. |
| **سورس سے بنانا** | Rust 1.88+ (`cargo`), aur `git` ya koi download tool. |

`pacwiz doctor` kehta hai ke usne aapke machine par kya paya.

## Install

macOS aur Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Curl nahi? Yeh wget ke saath bhi hai (busybox ka bhi kaam karta hai), aur installer phir wget se download karta hai:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd` se, ya jahan scripts pipe se nahi chal sakti (`curl.exe` Windows 10 aur baad mein aati hai):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Haath se, bilkul bhi koi download tool ke baghair:** apne system ke liye file lein [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] browser mein (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` waghera), uske `.sha256` ke saath, isay check karein (`sha256sum pacwiz-linux-x86_64`, macOS par `shasum -a 256`, Windows par `Get-FileHash`), executable banayein (`chmod +x`) aur isay apne `PATH` par `pacwiz` ke roop mein rakhein. Har file ke paas ek Sigstore bundle (`.sigstore.json`) bhi hota hai `cosign verify-blob` ke liye.

**Source se** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux aur Omarchy: ek PKGBUILD [packaging/community/aur](../../packaging/community/aur)] mein hai. CI isay build karta hai, install karta hai aur har tabdeeli par chalata hai.

**Installers kya karte hain.** Har ek aapke system ke liye build download karta hai aur install karne se pehle uska SHA-256 check karta hai, aur jab [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) installed ho (`PACWIZ_REQUIRE_SIGNATURE=1` signature ko zaroori banata hai) to uska Sigstore signature bhi check karta hai:
- macOS aur Linux: `~/.local/bin` mein;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` mein, jo aapke PATH mein add ho jata hai.

Abhi tak koi release nahi hai, isliye woh main branch ka newest build lete hain.

**Sandbox ko kuch bhi install karne ki zaroorat nahi** macOS, Windows ya Linux 6.2 aur baad mein, jahan pacwiz kernel ke apne Landlock aur seccomp ka istemal karta hai. Bubblewrap bhi install karein (`apt install bubblewrap`, `dnf install bubblewrap` ya `pacman -S bubblewrap`): pacwiz Linux par isko tarjeeh deta hai, yeh aapke `hosts` setting mein model code ko sites tak pahunchne deta hai, aur purane kernel par zaroori hai. Working sandbox ke baghair, model code nahi chal sakta.

**Yeh jaanne ke liye ke pacwiz aapke machine par kya use kar sakta hai,** `pacwiz doctor` chalayein.

**Uninstall karne ke liye,** binary ko delete karein, aur uska folder agar aap apne labs aur settings bhi hataana chahte hain:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Pehli release ke baad

Abhi tak kuch bhi publish nahi hua. Har release in tak jaayegi, is repository ke release workflows se (`release.yml`, `publish.yml`, jo har channel ko pehle dry‑run karte hain):

| kahaan | kya | kaise aap install karenge |
|---|---|---|
| GitHub Releases | har system ke liye program, SHA-256, Sigstore signatures, SBOM aur SLSA provenance ke saath | upar ke installers |
| Homebrew | program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | program aur Rust client | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python client | `pip install pacwiz` |
| npm | TypeScript client | `npm install pacwiz` |
| Go | Go client (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java client | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby client | `gem install pacwiz` |
| NuGet | .NET client | `dotnet add package Pacwiz` |
| r-universe, then CRAN | R client | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | ek Wolfi image | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org par repository |
| Scoop, winget | Windows (manifests `publish.yml` ke dwara banaye gaye hain aur release par bheje jate hain) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (package tayar ki ja rahi hai, noqtis ka jaise, T2 mirrors par crimlab.dev aur noqtis.dev ke liye) | `t2 install pacwiz` |

## Package manager (model ki zaroorat nahi)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** package managers ke apne update commands chalata hai, ek waqt mein ek. Jo managers ko root ki zaroorat hoti hai woh aapke liye print hotay hain taake aap chalayein, pacwiz kabhi bhi inhen nahi chalata.

**`pacwiz repos`** har copy ke branches, worktrees, stashes aur staged, changed aur untracked files ko read karta hai. Yeh kabhi fetch nahi karta jab tak aap na poochain (`pacwiz repos sync --apply`).

### Yeh sab, model ke saath

Model ke paas bhi package manager ke tools hain: `find` (registries ko search karna), `install`, `updates` (kya outdated hai), `update` aur `repos`. Seedhe alfaaz mein poochain:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Where installs go.** Baghair `--here` ke, model installs question ke lab mein hoti hai, aur aapki apni libraries jaisa hai waisa hi rehti hain. `--here` ke saath, yeh un jagahon par install hoti hai jahan packages aam tor par rehte hain, jaise `pacwiz add` karta hai.
- **What needs your yes.** Yeh sirf `--allow-update` ke saath updates apply karta hai, ya phir jab aap haan kehte hain jab yeh poochta hai. Jo package mojood nahi hota usse rad kar diya jata hai, aur koi naya ya kam istemal hone wala package aapki haan mangta hai.

## Research questions (model ki zaroorat hai)

Run `pacwiz setup` once. Yeh aap ke paas jo already hai usko dhoondta hai aur aap ko chunne ka mauka deta hai:

- **Ollama aap ke machine par.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama dusre machine par,** jaise ke koi server jo aap SSH ya Tailscale se reach karte hain: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), ya phir port ko forward with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **Ek API key** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, by default Amazon's open-weight Ergo 1.0 as `global.amazon.ergo-1.0`, with `AWS_BEARER_TOKEN_BEDROCK` and `AWS_REGION`) or OpenRouter, ya koi bhi OpenAI-compatible server. Ergo ke open weights (`Amazon-FMR/Ergo` on Hugging Face) jo vLLM ya SGLang se serve hote hain, OpenAI-compatible route ke through kaam karte hain. Provider ke naam par model ka naam rakhein, jaise `gemini:MODEL` for one of Google's newer models.
- **Claude Code**, agar yeh install ho.

Agar aap Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ya Antigravity istemal karte hain, `pacwiz import` ye sab le aata hai:
- unke notes jo aap ke baare mein hain;
- unke MCP servers, including servers kept for one project, which then start only inside that project;
- unke API keys;
- unka model.

pacwiz offers this the first time you open it, and mentions anything new later.

Phir poochhein:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** Har sawaal ek lab mein chalti hai: ek folder jismein apni package library hoti hai. Yeh code, output, har qadam aur uske baare mein liye gaye har decision ko rakhta hai.

**Commands for labs:**
- `pacwiz labs` lists them.
- `pacwiz replay LAB` runs a lab again and reports what changed.

**Intikhabat:**
- `--allow-install` lets the model install packages into the lab.
- `--here` uses your own R or Python, the current folder, and your usual libraries.

**Interactive screen mein,** model helpers (subtasks) start kar sakta hai jo ek saath chalti hain, aur aap `/bg` ke zariye ek sawaal background mein bhej sakte hain. `/agents` lists everything running; arrow keys and Enter open one.

**Lambe sawaalat.** Jab ek sawaal ke bohat se steps hote hain, pacwiz conversation ko model ke context window ke andar rakhta hai, jaise Hermes aur Claude Code karte hain. Window ke 75% par yeh purane tool output ko trim karta hai, phir zaroorat par conversation ke darmiyan ko condense karta hai. Aap ka sawaal aur aakhri steps hamesha rakhe jate hain.

## Dusre agents se

pacwiz bhi ek MCP server hai, is liye dusre agents uske tools (packages ki talash, documentation parhna, sandboxed lab mein code chalana, updates dhoondna, repositories ka muqabla) istemal kar sakte hain. Har agent ka apna tareeqa hai isko add karne ka:

| Agent | Add pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Inmein se har ek `pacwiz serve` chalata hai, is liye pacwiz program ko pehle install karna zaroori hai.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` 38 agents ko janta hai aur har ek apne MCP settings kahan rakhta hai, Linux, macOS aur Windows par: Claude Code aur Claude Desktop, Codex, Cursor, VS Code (aur usmein Copilot), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf aur Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio aur mazeed (list [REA](https://github.com/morluto/rea)'s catalogue] ke baad aati hai). Jab koi agent ka apna command hota hai is ke liye (`claude mcp add`, `codex mcp add`, `code --add-mcp`), to use istemal kiya jata hai; warna agent ke settings file mein pacwiz ke liye ek entry us file ke apne format mein daali jati hai, baqi tamam settings ko barqarar rakhte hue aur purani file ki ek copy uske saath save ki jati hai (`FILE.pacwiz-backup`). Jo settings file mein comments hain, unko chhoda jata hai, aur pacwiz haath se add karne ke liye entry print karta hai. `--dry-run` dikhata hai ke kya tabdeeli aayegi.

Jo command likhi jati hai wo pacwiz ka absolute path hota hai, kyunke dock ya menu se shuru hone wali app aapke shell ke `PATH` ko nahi dekh pati; `--use-path` seedha `pacwiz` likhta hai, ek aise pacwiz ke liye jo move karta ho (misal ke taur par version manager). Haath se bhi yehi cheez hoti hai:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Zyada connections:**
- `pacwiz call TOOL JSON` ek tool chalata hai aur natija print karta hai.
- `pacwiz bridge` aapke machine par Claude Managed Agents session ke tools chalata hai.

## R se

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Bina remotes ya pak ke, base R ye karta hai:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/` mein Python, Go, TypeScript, Java, C++, Rust, Ruby aur .NET ke clients mojood hain. Har ek ka manual hai, jismein ek getting-started guide aur har call ke liye ek page hota hai: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Salamti

Ek model ghalat ho sakta hai, aur woh us matn se dhoka kha sakta hai jo woh padhta hai. pacwiz har hal mein uske code ki karne ki salahiyat ko mehdood karta hai.

- **Sandbox.** Model ke likhe hue code operating system ke sandbox mein chalti hai:
  - macOS par Seatbelt, Windows par AppContainer, aur Linux par bubblewrap, ya Landlock seccomp ke saath (Linux 6.2 aur baad) bina iske; agar koi nahi, to model ka code nahi chalti;
  - ye sirf apne lab mein likh sakti hai;
  - ye `~/.ssh`, cloud logins, browser profiles ya `keys.env` nahi padh sakti;
  - uska environment koi key, token ya password nahi rakhta.
- **Network.** Band rehta hai jab tak aap `hosts` setting mein sites list nahi karte.
- **API keys.** Ek key jo aap kisi site ke liye allow karte hain, sirf us site tak jaane ke raaste mein badli jati hai, aur sirf un requests mein jo read karte hain. Code ek stand‑in dekhta hai.
- **Manzooriyaan.** Wo steps jo files delete karte hain, credentials read karte hain, naya ya kam istemal hone wala package install karte hain, ya dusre MCP server ke tools istemal karte hain, aapki haan ka intizar karte hain. Jo package mojood nahi hota, use rad kar diya jata hai.
- **Bahar se aane wala matn.** Files, pages aur tool output ko chhupe hue characters se saaf kiya jata hai aur injected orders ke liye check kiya jata hai. Jo kuch bhi milta hai, woh aapko dikhaya jata hai aur model ke liye mark kiya jata hai.
- **Record.** Har lab ka `decisions.jsonl` record karta hai ke kya allow hua aur kya rad hua.
- **Apni setup ki checking.** `pacwiz audit` koi bhi setting jo khula chhor deti hai, aur ab tak defences ne kya roka hai, list karta hai.

[THREATS.md](../../THREATS.md) har ma'aruf tareeke se guzarta hai jismein AI tool nuqsan pohcha sakta hai aur pacwiz iske baare mein kya karta hai. [SECURITY.md](../../SECURITY.md) batata hai ke masla report kaise karna hai.

## Tarteebaat

`pacwiz config` har setting ko uske environment variable aur default ke saath list karta hai. `pacwiz config set KEY VALUE` ek ko save karta hai.

| Setting | Yeh kya karta hai |
|---|---|
| `model` | kaun sa model istemal karna hai |
| `approvals` | `ask` (har qadam), `auto` (sirf risky qadam), `off` |
| `hosts` | sites jahan model code pohanch sakta hai, jaise ke `pypi.org,cran.r-project.org` |
| `keyhosts` | kaun si key kis site par ja sakti hai (`NAME=host`; `NAME:write=host` isko likhne deti hai) |
| `ctx` | model ka context window, tokens mein |
| `steps` | sawaal ke liye sab se zyada turns (default 25) |
| `max_tokens` | har sawaal ke liye token limit; default off |

Keys `keys.env` mein pacwiz ke folder mein rehte hain, sirf aap ke liye readable.

## Benchmarks aur tests

- [BENCH.md](../../BENCH.md): raftaar, size aur install times, jo `bench/` ke scripts se maap liye gaye hain. Nightly `bench` workflow ise dobara banata hai: har run apni summary page par naye tables dikhata hai aur unhein apne `bench` artifact ke taur par rakhta hai.]
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex aur Hermes ek hi model par ek hi sawalat ke jawab de rahe hain.]
- [bench/redteam](../../bench/redteam): barah injection attacks jo ek data file mein chhupe hue hain, real model ke zariye chalaye gaye.]
- `core/tests/breach.sh` har push par, Linux, macOS aur Windows par chalti hai. Yeh check karti hai ke code kya haasil kar sakta hai agar model ko dhoka diya jaye: files, credentials, keys, network.

## Makhzan

| Folder | Mazmun |
|---|---|
| `core/` | pacwiz program (Rust) |
| `r/`, `clients/` | R client aur doosri zubano ke clients |
| `bench/` | benchmarks |
| `.github/workflows/` | CI: Linux, macOS aur Windows x86 aur ARM par, FreeBSD, OpenBSD aur NetBSD, nau Linux distributions (Wolfi unmein se), fuzzing, CodeQL, sanitizers |

Dastavez: https://pacwiz.crimlab.dev

## pacwiz ka hawala dena

GitHub ka "Cite this repository" button istemal karein, jo ke [CITATION.cff](../../CITATION.cff) padhta hai. Yeh pacwiz ka citation deta hai, aur agar aap unke nateejon ka istemal karte hain to references ke neeche benchmarks ki list deta hai.

## Licence

- **The software** ka copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) hai aur yeh kisi bhi [Apache License 2.0](../../LICENSE-APACHE), [BSD 3-Clause License](../../LICENSE-BSD) ya [MIT License](../../LICENSE-MIT) ke tehat licensed hai, aap ke intikhab par (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contributions teenon ke tehat li jati hain.
- **The benchmark results and data** (`BENCH.md` aur sawalat, data aur natayij jo `bench/accuracy/` aur `bench/redteam/` mein hain) [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) ke tehat licensed hain. Aap inhen dobara istemal kar sakte hain agar aap credit dein "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" aur jo aap in se banate hain usay bhi waisa hi share karein. Dekhein [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` files ko bilkul waise hi list karta hai.
