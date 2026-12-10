<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Roman Urdu: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 386b294d374bebe5 -->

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

pacwiz saat zubano ke liye packages install aur update karta hai, aapke git repositories ki copies ka record rakhta hai, aur agar aap usay ek model dete hain, to sandbox mein code chalakar research ke sawalat ke jawab deta hai.

Package manager khud se kaam karta hai, bina AI ke. Ek model ke saath, aap seedhe alfaaz mein bhi is se keh sakte hain: in packages ko install karo, kya outdated hai, in managers ko update karo.

## Repository ka phailav, aur pacwiz is ke baare mein kya karta hai

Coding agents aazadi se clone, copy aur worktrees add karte hain, aur ek hi project kai folders aur kai machines par paida ho jata hai. Us machine par jahan pacwiz develop kiya gaya hai, `pacwiz repos` mila, 2026-12-09 ko:

| | |
|---|---|
| projects | 49 |
| unke copies (clones, copied folders, worktrees) | 258 |
| worktrees | 151 |
| ek project ki sab se zyada copies | 60 |
| wo copies jin mein commits hain jo kabhi push nahi hue | 104 |
| wo copies jo apne remote se pichay hain | 128 |
| spare copies, jismein wo cheez nahi hai jo main copy mein kami hai | 83 |

Ek copy jo remote se pichay hai, usmein ki gayi kaam push karne par GitHub par pehle se maujood kaam ko undo kar sakta hai; spare copy mein rehne wala kaam asani se kho jata hai. pacwiz isko haath mein rakhta hai:

- `pacwiz repos` har copy ko uske pehle commit ke mutabiq group karta hai, main copy ka naam rakhta hai, aur har ek ke liye batata hai ke wo current hai, pichay hai, unpushed commits ya changed files rakhta hai, ya spare hai.
- `pacwiz repos check --push` us copy mein exit 1 karta hai jahan se push karna risky hota hai, aur `pacwiz repos guard` is check ko pre‑push hook ke taur par install karta hai; `pacwiz repos check hook` Claude Code hook ke liye bhi yehi karta hai, taake agent ko stale copy se push karne se pehle roka ja sake.
- `pacwiz repos sync --apply` main copies ko fast‑forward karta hai; `pacwiz repos tidy --apply` spare copies ko attic mein le jata hai aur kabhi delete nahi karta.
- `pacwiz repos --on machine1,machine2` machines ke beech, ssh ke zariye, yehi karta hai.
- Model isko `repos` tool ke taur par rakhta hai, aur commit ya push karne se pehle, jab yeh pata na ho ke kaunsa folder asal repository hai, isko call karta hai.

## Usages

- **Ek project ko aik saath kai zubano mein set up karein.** `pacwiz add fixest pypi:polars npm:typescript` har package ko uski apni zubaan ke mutabiq jagah par install karta hai, uski dependencies ke saath. Ek package jo pehle se maujood hai lekin uske sab se naye release se purana hai (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) ko update kiya jata hai, aur pacwiz is baat ko batata hai, taake purani copy ko is liye na rakha jaye ke koi cheez install ho chuki ho. Unki dependencies jo naye release (R aur Python) rakhti hain, unko bhi list kiya jata hai aur offer kiya jata hai; `pacwiz add --deps` bina pooche unko update karta hai.
- **Puri machine ko up-to-date rakhein.** `pacwiz up` 24 package managers se poochta hai ke kya outdated hai (Homebrew, apt, apk, npm, uv, cargo, R, winget aur Scoop waghera), aur git clones aur GitHub installs ko check karta hai jo kisi manager ke nazar se bahar hain. `pacwiz up --apply` unko update karta hai.
- **Repository ki galat copy par kaam karna band karein.** Jab ek hi project kai jagahon par clone kiya gaya ho, `pacwiz repos` batata hai ke kaunsi copy current hai aur kaunsi pichhe hai ya unpushed kaam rakhti hai. `pacwiz repos guard` ek check add karta hai jo stale copy se push karne se rokta hai. `pacwiz repos --on machine1,machine2` kai machines par ssh ke zariye copies ka muqabla karta hai aur batata hai ke kaunsi machine ke paas sab se nayi copy hai.
- **Statistical claim ko real code ke saath check karein.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ke paas ek model hai jo dono run karta hai aur numbers aur code ke saath jawab deta hai jo unko generate karte hain. Har step ko rakha jata hai, aur `pacwiz replay` package update ke baad phir se run karta hai taake dikhaya ja sake kya badla.
- **Reviewer ko sirf jawab nahi, balki environment bhi dein.** `pacwiz export LAB` likhta hai ke har step jo ek sawal ka load hua, bilkul exact versions (`renv.lock`, `requirements.txt`, `package.json`) ke saath, steps khud, `run.sh` aur ek Dockerfile, taake natija bina pacwiz ke dobara banaya aur chalaya ja sake.
- **Data file ka analysis karein bina apni machine ko model ko diye.** `pacwiz aye --data survey.csv "..."` model ka code sandbox mein chalata hai: yeh sirf apne lab mein likhta hai, aapke credentials nahi padh sakta, aur koi aisi website tak nahi pohanchta jo aap ne allow nahi ki.
- **Publish karne se pehle naam check karein.** `pacwiz name mylib` ek saath 33 registries aur distributions se poochta hai (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub aur mazeed) aur batata hai ke naam kahaan liya gaya hai aur kahaan free hai. Jo registry jawab nahi deti, usko aise hi report kiya jata hai, kabhi free nahi.
- **Kisi bhi database ko read karein.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL aur MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON files aur ArcticDB ko list, describe aur query karta hai, har ek apne driver ke through, sirf read‑only, sandbox mein; model ko db tool jaisa hi milta hai. DuckDB PostgreSQL aur MySQL ki jagah aata hai jab unke driver install nahi ho pate.
- **Isay apne editor se istemal karein.** `pacwiz editor install nvim` :Pacwiz (ask, selection ke saath), :PacwizRun (sandboxed lab ka buffer) aur reports ko Neovim mein add karta hai; `pacwiz editor install obsidian VAULT` ek Obsidian note ko pacwiz se poochne aur uske code blocks chalane deta hai, jawab note mein rakhe jate hain.
- **Ship karne se pehle maloom vulnerabilities ko fix karein.** `pacwiz vulns` har dependency (Rust, npm, R, Python, Ruby, .NET, Go) ko OSV.dev ke against check karta hai: lockfiles kya pin karte hain, folder mein aur uske niche har folder (Cargo.lock, package‑lock.json, requirements files, Gemfile.lock, packages.lock.json, go.sum, renv.lock), lekin kabhi bhi is machine par jo installed hai usko nahi. OSV.dev GitHub ki advisories, NVD ke CVEs aur har ecosystem ke apne database ikatha karta hai; har finding ke saath uska CVE, severity, CWE, kya yeh attacker ko code chalane (RCE) ki ijazat deta hai, aur wo version jo isko fix karta hai, hota hai. `pacwiz vulns --fix` un versions ko project ke apne tools se install karta hai (project ke environment mein, kabhi aapke system mein nahi) aur phir se check karta hai jab tak kuch na bache. Jab koi bacha hota hai to non‑zero exit deta hai, taake CI is par gate kar sake; model isko vulns tool ke roop mein rakhta hai. `pacwiz vulns --code` iske bajaye aapka apna code padhta hai, Semgrep ke security rules ke saath jo nau zubano ke liye hain aur pacwiz ke rules jo R, Python aur Go code ke liye hain jo C crypto library ko wrap karta hai (unchecked key aur buffer lengths, rmorie mein milne wali flaw); Semgrep code ko padhta hai lekin usko run nahi karta, aur pacwiz usko apne folder mein hash‑locked list se install karta hai. Known ka matlab published hai: koi flaw jo kisi ne report nahi ki, wo kisi bhi database mein nahi hota.
- **R package ko rOpenSci aur CRAN reviewers ki tarah review karein.** `pacwiz review` goodpractice chalata hai (R CMD check, test coverage line by line, complexity, lintr ke linters, spelling aur uska advice) aur, rOpenSci ke statistical software standards (`@srrstats` tags) ke tehat ek package ke liye, srr check karta hai ke har standard address hua hai. Tools aur package ki dependencies pacwiz ke apne library mein jati hain, current versions, kabhi aapke mein nahi. Jab koi cheez fix karni hoti hai to non‑zero exit deta hai, taake CI is par gate kar sake. Package ke apne tests aur examples chalaye jate hain, jaise aap karte hain: yeh aapke apne packages ke liye hai, is liye yeh model ka tool nahi jo call kiya ja sake.
- **Aapke dependencies ke licences check karein.** `pacwiz license` har dependency ka licence (Rust, npm, R, Python) padhta hai, batata hai ke kaun sa aapke licence ke saath match karta hai, kaun sa poore program ko GPL ke andar le jayega, kaun sa conflict karta hai, aur kaun se licences aap le sakte hain; `pacwiz license Apache-2.0 in GPL-2.0-only` ek sawal ka jawab deta hai. Conflict par non‑zero exit hota hai, taake CI is par gate kar sake. Yeh licence ke naam padhta hai, texts nahi: yeh sawalat dhoondta hai, yeh legal advice nahi hai.
- **Dusre agents ko bhi wahi tools safe tarike se dein.** `pacwiz serve` pacwiz ke tools Claude Code, Codex, Cursor aur kisi bhi MCP client ko offer karta hai, same sandbox aur bahar se aane wale text par same checks ke saath. Ulta, `pacwiz mcp add rea` pacwiz ke model ko [REA](https://github.com/morluto/rea) ke reverse‑engineering tools, aur `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) ke 3D modelling deta hai; koi bhi MCP server ko isi tarah add kiya ja sakta hai.

## Requirements

| | |
|---|---|
| **Nizaam** | Linux (x86_64, aarch64; glibc ya musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): ready-built. FreeBSD, OpenBSD aur NetBSD: installer ke zariye source se banaye gaye (CI teenon ko build aur test karta hai). |
| **Sandbox** | macOS (Seatbelt), Windows (AppContainer) ya Linux 5.13 aur baad (Landlock aur seccomp) par kuch install karne ki zaroorat nahi. Linux par, bubblewrap bhi agar model code ko aapke `hosts` setting ke sites tak pohanchna ho, ya agar aapka kernel purana ho. Windows par, allowed sites tak pohanchne ke liye ek martaba loopback exemption chahiye, jo administrator ki zaroorat hoti hai. |
| **A model** (sirf sawalat ke liye) | Ollama, aapke machine par ya kisi aur par; ya Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Amazon ka open-weight Ergo) ya OpenRouter ke liye API key; ya Claude Code. Package manager, `repos`, `name`, `license`, `vulns` aur `db` ko koi zaroorat nahi. |
| **Languages** (sirf wo jo aap istemal karte hain) | R 4.1+; Python 3.9+ (uv installs ko tez karta hai); Node.js 22.6+ (TypeScript 22.6 se native chalti hai); Go; Rust; Java (ek JDK, proxy agent ke liye); Ruby. `git` for `pacwiz repos`, `ssh` for `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, har ek ke saath pacwiz program `PATH` par. |
| **Building from source** | Rust 1.88+ (`cargo`), aur `git` ya koi download tool. |

`pacwiz doctor` kehta hai ke usne aapke machine par kya paya.

## Nasb

macOS aur Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Kya curl nahi? Yeh hi wget ke saath (busybox ka bhi kaam karta hai), aur installer phir wget se download karta hai:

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

**Haath se, bilkul bhi download tool ke baghair:** apne system ke liye file [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] ko browser mein lein (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` waghera), uske `.sha256` ke saath, isay check karein (`sha256sum pacwiz-linux-x86_64`, macOS par `shasum -a 256`, Windows par `Get-FileHash`), isay executable banayein (`chmod +x`) aur apne `PATH` par `pacwiz` ke roop mein rakhein. Har file ke paas ek Sigstore bundle (`.sigstore.json`) bhi hota hai `cosign verify-blob` ke liye.

**Source se** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux aur Omarchy: ek PKGBUILD [packaging/community/aur](../../packaging/community/aur)] mein hai. CI ise build karta hai, install karta hai aur har tabdeeli par chalata hai.

**Installers kya karte hain.** Har ek aapke system ke liye build download karta hai aur install karne se pehle uska SHA-256 check karta hai:
- macOS aur Linux: `~/.local/bin` mein;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` mein, jo aapke PATH mein add hota hai.

Abhi tak koi release nahi hai, isliye woh main branch ka newest build lete hain.

**Sandbox ko koi cheez install karne ki zaroorat nahi** macOS, Windows ya Linux 5.13 aur baad mein. Linux par, pacwiz kernel ka apna Landlock aur seccomp istemal karta hai. Bubblewrap bhi install karein (`apt install bubblewrap`, `dnf install bubblewrap` ya `pacman -S bubblewrap`) agar model code aapke `hosts` setting ke sites tak pohanchna chahiye, ya agar aapka kernel purana hai.

**Yeh dekhne ke liye ke pacwiz aapke machine par kya use kar sakta hai,** `pacwiz doctor` chalayein.

**Uninstall karne ke liye,** binary ko delete karein, aur uska folder bhi agar aap apne labs aur settings bhi hataana chahte hain:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Pehli release ke baad

Abhi tak kuch bhi publish nahi hua. Har release in tak jayegi, is repository ke release workflows se (`release.yml`, `publish.yml`, jo har channel ko dry-run karte hain us se pehle):

| kahan | kya | aap kaise install karenge |
|---|---|---|
| GitHub Releases | har system ke liye program, SHA-256, Sigstore signatures, SBOM aur SLSA provenance ke saath | upar diye gaye installers |
| Homebrew | program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | program aur Rust client | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python client | `pip install pacwiz` |
| npm | TypeScript client | `npm install pacwiz` |
| Go | Go client (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java client | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby client | `gem install pacwiz` |
| NuGet | .NET client | `dotnet add package Pacwiz` |
| r-universe, then CRAN | R client | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi image | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org par repository |
| Scoop, winget | Windows (manifests `publish.yml` ke dwara banaye jate hain aur release par bheje jate hain) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (package tayar ki ja rahi hai, noqtis ka jaise, T2 mirrors ke liye crimlab.dev aur noqtis.dev par) | `t2 install pacwiz` |

## Package manager (model ki zaroorat nahi)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** package managers ke apne update commands ko ek waqt mein ek chalata hai. Jo managers ko root ki zaroorat hoti hai, unke liye commands aap ko dikhayi jati hain, lekin pacwiz kabhi inhen nahi chalata.

**`pacwiz repos`** har copy ki branches, worktrees, stashes aur staged, changed aur untracked files ko padhta hai. Yeh kabhi fetch nahi karta jab tak aap na poochain (`pacwiz repos sync --apply`).

### Yeh sab, model ke saath

Model ke paas bhi package manager ke tools hain: `find` (registries ko search karne ke liye), `install`, `updates` (kya outdated hai), `update` aur `repos`. Seedha seedha alfaaz mein poochain:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Jahan installs jate hain.** Agar `--here` na ho, to model installs question ke lab mein karta hai, aur aap ki apni libraries waisa hi rehti hain. Agar `--here` ho, to yeh un jagahon par install karta hai jahan packages aam tor par rehte hain, jaise `pacwiz add` karta hai.
- **Kya aap ki haan mangta hai.** Yeh updates sirf `--allow-update` ke saath lagata hai, ya phir jab aap haan kahen jab yeh poochta hai. Jo package mojood nahi hai usko rad kar diya jata hai, aur koi naya ya kam istemal hone wala package aap ki haan mangta hai.

## Research questions (model ki zaroorat)

Run `pacwiz setup` once. Yeh aap ke paas jo already hai usko dhoondta hai aur aap ko chunne ka mauka deta hai:

- **Ollama aap ke machine par.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama dusre machine par,** jaise ke koi server jo aap SSH ya Tailscale se pohanchte hain: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), ya port ko forward karein with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **An API key** Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, by default Amazon's open-weight Ergo 1.0 as `global.amazon.ergo-1.0`, with `AWS_BEARER_TOKEN_BEDROCK` and `AWS_REGION`) ya OpenRouter, ya koi bhi OpenAI-compatible server. Ergo ke open weights (`Amazon-FMR/Ergo` on Hugging Face) jo vLLM ya SGLang se serve hote hain, OpenAI-compatible route ke through kaam karte hain. Provider ke naam par model ka naam rakhein, jaise `gemini:MODEL` for one of Google's newer models.
- **Claude Code**, agar yeh install ho.

Agar aap Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ya Antigravity istemal karte hain, `pacwiz import` le aata hai:
- unke notes aap ke baare mein;
- unke MCP servers, jismein ek project ke liye rakhe gaye servers shamil hain, jo sirf us project ke andar hi start hote hain;
- unke API keys;
- unka model.

pacwiz yeh pehli dafa jab aap ise kholte hain to offer karta hai, aur baad me koi naya cheez mention karta hai.

Phir poochhain:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** Har sawaal ek lab mein chalti hai: ek folder jismein apni package library hoti hai. Yeh code, output, har qadam aur uske baare mein liye gaye har faisle ko rakhta hai.

**Commands for labs:**
- `pacwiz labs` unko list karta hai.
- `pacwiz replay LAB` lab ko dobara chalata hai aur batata hai kya badla.

**Options:**
- `--allow-install` model ko allow karta hai ke woh packages lab mein install kare.
- `--here` aap ke apne R ya Python, current folder, aur aap ki mamooli libraries ka istemal karta hai.

**In the interactive screen,** model helpers (subtasks) shuru kar sakta hai jo ek saath chalti hain, aur aap `/bg` ke zariye background mein ek sawaal bhej sakte hain. `/agents` sab kuch jo chal raha hai list karta hai; arrow keys aur Enter se koi ek khola ja sakta hai.

**Long questions.** Jab koi sawaal kai qadam rakhta hai, pacwiz conversation ko model ke context window ke andar rakhta hai, jaise Hermes aur Claude Code karte hain. Window ke 75% tak pohanchne par yeh purane tool output ko trim karta hai, phir zarurat par conversation ke beech ko condense karta hai. Aap ka sawaal aur latest steps hamesha rakhe jate hain.

## Dusre agents se

| Agent | pacwiz shamil karein |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Cursor mein shamil karein](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [VS Code mein shamil karein](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), ya extension in [integrations/vscode](../../integrations/vscode) (ek `pacwiz.path` setting jo pacwiz ke liye nahi hai `PATH`) |
| Every agent found here | Yahan milne wale har agent | `pacwiz connect all` (neeche) |

Inmein se har ek `pacwiz serve` chalata hai, is liye pacwiz program ko pehle install karna zaroori hai.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` ko 38 agents ka pata hai aur har ek apni MCP settings kahan rakhta hai, Linux, macOS aur Windows par: Claude Code and Claude Desktop, Codex, Cursor, VS Code (and Copilot in it), the Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf and Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio and more (the list follows [REA](https://github.com/morluto/rea)'s catalogue). Jahan koi agent ka is ke liye apna command hota hai (`claude mcp add`, `codex mcp add`, `code --add-mcp`), to use istemal kiya jata hai; warna agent ka settings file us file ki apni form mein pacwiz ke liye ek entry le leta hai, baqi tamam settings ko barqarar rakhte hue aur purane file ki ek copy uske saath save ki jati hai (`FILE.pacwiz-backup`). Ek settings file jismein comments hain use waise hi rehne diya jata hai, aur pacwiz haath se shamil karne ke liye entry print karta hai. `--dry-run` dikhata hai ke kya tabdeel hoga.

Jo command likhi gayi hai wo pacwiz ka absolute path hai, kyunke dock ya menu se shuru hone wali app aapke shell ke `PATH` ko nahi dekh sakti; `--use-path` ke bajaye seedha `pacwiz` likhta hai, ek aise pacwiz ke liye jo move karta hai (misal ke taur par version manager). Haath se yehi cheez hai:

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

Baghair remotes ya pak ke, base R yeh karta hai:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/` mein Python, Go, TypeScript, Java, C++, Rust, Ruby aur .NET ke clients mojood hain. Har ek ka ek manual hai, jismein ek getting-started guide aur har call ke liye ek page hota hai: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## salaamti

- **sandbox.** Model ke likhe hue code operating system ke sandbox mein chalti hai:
  - macOS par seatbelt, Windows par AppContainer, aur Linux par seccomp ke saath Landlock (bubblewrap jab code allowed sites tak pohanch sakta ho, ya kernel 5.13 se purana ho);
  - ye sirf apne lab mein likh sakta hai;
  - ye `~/.ssh`, cloud logins, browser profiles ya `keys.env` nahi padh sakta;
  - uske environment mein koi key, token ya password nahi hota.
- **network.** Band jab tak aap `hosts` setting mein sites list nahi karte.
- **API keys.** Ek key jo aap kisi site ke liye allow karte hain, sirf us site tak jaane ke raaste mein swap hoti hai, aur sirf un requests mein jo read karte hain. Code ek stand‑in dekhta hai.
- **approvals.** Wo steps jo files delete karte hain, credentials read karte hain, naya ya kam istemal hone wala package install karte hain, ya doosre MCP server ke tools use karte hain, aapke haan ka intezar karte hain. Jo package mojood nahi hota, use rad kar diya jata hai.
- **text from outside.** Files, pages aur tool output ko hidden characters se saaf kiya jata hai aur injected orders ke liye check kiya jata hai. Jo bhi milta hai, aapko dikhaya jata hai aur model ke liye mark kiya jata hai.
- **record.** Har lab ka `decisions.jsonl` record karta hai ke kya allow hua aur kya rad hua.
- **checking your own setup.** `pacwiz audit` koi bhi setting jo khula chhor deti hai, aur ab tak defences ne kya roka hai, list karta hai.

[THREATS.md](../../THREATS.md) har ma'aruf tareeke se guzarta hai jismein AI tool nuqsan pohcha sakta hai aur pacwiz iske baare mein kya karta hai. [SECURITY.md](../../SECURITY.md) batata hai ke masla kaise report karein.

## Tarteebaat

`pacwiz config` har setting ko uske environment variable aur default ke saath list karta hai. `pacwiz config set KEY VALUE` aik ko save karta hai.

| Setting | What it does |
|---|---|
| `model` | kaun sa model istemal karna hai |
| `approvals` | `ask` (har qadam), `auto` (sirf khatarnak qadam), `off` |
| `hosts` | sites jahan model code pohanch sakta hai, jaise ke `pypi.org,cran.r-project.org` |
| `keyhosts` | kaun si key kis site par ja sakti hai (`NAME=host`; `NAME:write=host` ise likhne deti hai) |
| `ctx` | model ka context window, tokens mein |
| `steps` | sawal ke liye sab se zyada turns (25 by default) |
| `max_tokens` | har sawal ke liye token limit; default tor par band |

Keys `keys.env` mein pacwiz ke folder mein rehte hain, sirf aap ke liye readable.

## Benchmarks aur tests

- [BENCH.md](../../BENCH.md): raftaar, size aur install times, jo `bench/` ke scripts se maap liye gaye hain. Nightly `bench` workflow isay dobara banata hai: har run apni summary page par naye tables dikhata hai aur unhein apne `bench` artifact ke taur par rakhta hai.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex aur Hermes ek hi model par ek hi sawalat ke jawab de rahe hain.
- [bench/redteam](../../bench/redteam): barah injection attacks jo ek data file mein chhupe hue hain, real model ke zariye chalaye gaye.
- `core/tests/breach.sh` har push par, Linux, macOS aur Windows par chalti hai. Yeh check karti hai ke code kya haasil kar sakta hai agar model ko dhoka diya jaye: files, credentials, keys, network.

## Repository

| Folder | Mazmun |
|---|---|
| `core/` | pacwiz program (Rust) |
| `r/`, `clients/` | R client aur doosri zubano ke clients |
| `bench/` | benchmarks |
| `.github/workflows/` | CI: Linux, macOS aur Windows x86 aur ARM par, FreeBSD, OpenBSD aur NetBSD, nau Linux distributions (Wolfi unmein se), fuzzing, CodeQL, sanitizers |

Documentation: https://pacwiz.crimlab.dev

## Citing pacwiz

GitHub ka "Cite this repository" button istemal karein, jo ke [CITATION.cff](../../CITATION.cff) padhta hai. Yeh pacwiz ke liye citation deta hai, aur agar aap unke natayij istemal karte hain to references ke neeche benchmarks ki list deta hai.

## Licence

- **The software** copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) ka hai aur aap ke pasand ke mutabiq [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), at your option (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contributions teenon ke tehat li jati hain.
- **The benchmark results and data** (`BENCH.md` aur sawalat, data aur natayij jo `bench/accuracy/` aur `bench/redteam/` mein hain) licensed hain under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Aap inhen dobara istemal kar sakte hain agar aap "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" ka credit dein aur jo aap in se banate hain usay bhi waisa hi share karein. See [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` lists the files exactly.
