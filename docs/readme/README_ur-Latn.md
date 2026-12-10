<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Roman Urdu: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz saat zubaano ke liye packages install aur update karta hai, aapke git repositories ki copies ka record rakhta hai, aur agar aap isko koi model dete hain, to sandbox mein code chalakar research ke sawalat ke jawab deta hai.

Package manager apne aap kaam karta hai, bina AI ke. Model ke saath, aap seedhe alfaaz mein bhi is se keh sakte hain: in packages ko install karo, kya outdated hai, in managers ko update karo.

## Repository ka phailao, aur pacwiz is ke baare mein kya karta hai

Coding agents clone, copy aur worktrees azaadi se add karte hain, aur ek hi project kai folders aur kai machines par mil jata hai. Pacwiz jis machine par develop kiya gaya hai, `pacwiz repos` mila, 2026-12-09 ko:

| | |
|---|---|
| projects | 49 |
| unke copies (clones, copy ki hui folders, worktrees) | 258 |
| worktrees | 151 |
| ek project ki sab se zyada copies | 60 |
| wo copies jinhon ne commits rakhe hain jo kabhi push nahi hue | 104 |
| wo copies jo apne remote se peeche hain | 128 |
| spare copies, jismein wo cheez nahi hai jo main copy mein kami hai | 83 |

Ek copy jo peeche hai, usmein ki gayi kaam push karne par GitHub par already maujood kaam ko undo kar sakta hai; spare copy mein chhoda hua kaam asani se kho sakta hai. pacwiz is ko haath mein rakhta hai:

- `pacwiz repos` har copy ko uske pehle commit ke mutabiq group karta hai, main copy ka naam rakhta hai, aur har ek ke liye batata hai ke wo current hai, peeche hai, unpushed commits ya changed files rakhta hai, ya spare hai.
- `pacwiz repos check --push` us copy mein exit 1 karta hai jahan se push karna risky hota hai, aur `pacwiz repos guard` is check ko pre‑push hook ke taur par install karta hai; `pacwiz repos check hook` Claude Code hook ke liye bhi yehi hai, taake agent ko stale copy se push karne se pehle roka ja sake.
- `pacwiz repos sync --apply` main copies ko fast‑forward karta hai; `pacwiz repos tidy --apply` spare copies ko attic mein shift karta hai aur kabhi delete nahi karta.
- `pacwiz repos --on machine1,machine2` yehi kaam machines ke beech, ssh ke zariye karta hai.
- Model is ko `repos` tool ke taur par rakhta hai, aur commit ya push karne se pehle is ko call karta hai jab ye pata na ho ke kaunsa folder asal repository hai.

## Usages

- **Set up a project in several languages at once.** `pacwiz add fixest pypi:polars npm:typescript` har package ko uski apni zubaan ke mutabiq install karta hai, uski dependencies ke saath. Jo package pehle se maujood hai lekin uski sab se naye release se purana hai (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) usay update kiya jata hai, aur pacwiz yeh batata hai, baghair purane copy ko rakhne ke kyunke koi cheez install hai. Unki dependencies jo naye release (R aur Python) rakhti hain, unko bhi list kiya jata hai aur offer kiya jata hai; `pacwiz add --deps` unhein baghair poochay update karta hai.
- **Keep a whole machine up to date.** `pacwiz up` 24 package managers ko poochta hai ke kya outdated hai (Homebrew, apt, apk, npm, uv, cargo, R, winget aur Scoop waghera), aur git clones aur GitHub installs ko check karta hai jo koi manager track nahi karta. `pacwiz up --apply` unhein update karta hai.
- **Stop working in the wrong copy of a repository.** Agar ek hi project kai jagahon clone kiya gaya ho, `pacwiz repos` batata hai ke kaun si copy current hai aur kaun si peeche hai ya unpushed kaam rakhti hai. `pacwiz repos guard` ek check add karta hai jo stale copy se push karna rokta hai. `pacwiz repos --on machine1,machine2` kai machines par ssh ke zariye copies ka muqabala karta hai aur batata hai ke kaun si machine ke paas sab se nayi copy hai.
- **Check a statistical claim with real code.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ke paas model dono run karta hai aur numbers aur code ke saath jawab deta hai jo unko generate karte hain. Har step preserve hota hai, aur `pacwiz replay` package update ke baad phir se run karta hai taake dikhaya ja sake ke kya badla.
- **Hand a reviewer the environment, not just the answer.** `pacwiz export LAB` likhta hai ke har step kaun se version (`renv.lock`, `requirements.txt`, `package.json`) par load hua, steps khud, `run.sh` aur ek Dockerfile, taake result bina pacwiz ke dobara build aur run kiya ja sake.
- **Analyse a data file without handing your machine to a model.** `pacwiz aye --data survey.csv "..."` model ka code sandbox mein chalata hai: sirf apne lab mein likhta hai, aapke credentials nahi padh sakta, aur koi website access nahi karta jo aap ne allow nahi ki.
- **Check a name before you publish.** `pacwiz name mylib` ek saath 33 registries aur distributions (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub waghera) se poochta hai aur batata hai ke naam kahaan taken hai aur kahaan free. Jo registry jawab nahi deti, usko aise hi report kiya jata hai, kabhi free nahi.
- **Read any database.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL, MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON files aur ArcticDB ko list, describe aur query karta hai, har ek apne driver ke through, read‑only, sandbox mein; model ko wahi milta hai jo db tool deta hai. DuckDB PostgreSQL aur MySQL ki jagah aata hai jab unke driver install nahi hote.
- **Use it from your editor.** `pacwiz editor install nvim` :Pacwiz (ask, with the selection), :PacwizRun (buffer sandboxed lab mein) aur reports Neovim ke liye add karta hai; `pacwiz editor install obsidian VAULT` ek Obsidian note ko pacwiz se poochne aur uske code blocks chalane deta hai, jawab note mein rakhe jate hain.
- **Fix known vulnerabilities before you ship.** `pacwiz vulns` har dependency (Rust, npm, R, Python, Ruby, .NET, Go) ko OSV.dev ke against check karta hai: lockfiles kya pin karte hain, folder aur uske niche (Cargo.lock, package-lock.json, requirements files, Gemfile.lock, packages.lock.json, go.sum, renv.lock) mein, na keval jo is machine par install hai. OSV.dev GitHub advisories, NVD CVEs aur har ecosystem ki apni database ikatha karta hai; har finding ke saath uska CVE, severity, CWE, kya attacker ko code chalane (RCE) ki ijazat milti hai, aur fix version hota hai. `pacwiz vulns --fix` un versions ko project ke apne tools se install karta hai (project ke environment mein, aapke system mein nahi) aur phir se check karta hai jab tak kuch na bache. Agar koi bacha hota hai to non‑zero exit hota hai, taake CI gate kar sake; model ke paas yeh vulns tool ke roop mein hota hai. `pacwiz vulns --code` aapka apna code padhta hai, Semgrep ke security rules (nau zubano ke liye) aur pacwiz ke rules (R, Python, Go code jo C crypto library wrap karta hai – unchecked key aur buffer lengths, rmorie mein mila flaw) ke saath; Semgrep code padhta hai lekin usko run nahi karta, aur pacwiz usko apne folder mein hash‑locked list se install karta hai. Known ka matlab published: koi flaw jo kisi ne report nahi ki, wo kisi database mein nahi hota.
- **Review an R package as rOpenSci and CRAN reviewers do.** `pacwiz review` goodpractice chalata hai (R CMD check, test coverage line by line, complexity, lintr ke linters, spelling aur uski advice) aur rOpenSci ke statistical software standards (`@srrstats` tags) ke liye srr ka check karta hai ke har standard address hua hai. Tools aur package ki dependencies pacwiz ke apne library mein, current versions ke saath, aapke system mein nahi jati. Agar koi cheez fix karni ho to non‑zero exit hota hai, taake CI gate kar sake. Package ke apne tests aur examples run hote hain, jaise aap karte hain: yeh sirf aapke packages ke liye hai, model ke liye koi tool nahi.
- **Check the licences you depend on.** `pacwiz license` padhta hai ke har dependency kis licence ke andar hai (Rust, npm, R, Python), batata hai kaun si aapke licence ke saath compatible hai, kaun si poore program ko GPL ke andar le jayegi, kaun si conflict karti hai, aur kaun si licences aap le sakte hain; `pacwiz license Apache-2.0 in GPL-2.0-only` ek sawal ka jawab deta hai. Conflict par non‑zero exit hota hai, taake CI gate kar sake. Yeh licence ke naam padhta hai, texts nahi: yeh sawalat dhoondta hai, legal advice nahi hai.
- **Give other agents the same tools, safely.** `pacwiz serve` pacwiz ke tools Claude Code, Codex, Cursor aur kisi bhi MCP client ko offer karta hai, same sandbox aur same external text checks ke saath. Ulta, `pacwiz mcp add rea` pacwiz ka model [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, aur `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; koi bhi MCP server ko same tarah se add kiya ja sakta hai.

## Requirements

| | |
|---|---|
| **Nizaam** | Linux (x86_64, aarch64; glibc ya musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): tayyar bana hua. FreeBSD, OpenBSD aur NetBSD: installer ke zariye source se banaya gaya (CI teenon ko build aur test karta hai). |
| **Sandbox** | macOS (Seatbelt), Windows (AppContainer) ya Linux 6.2 aur baad (Landlock aur seccomp) par kuch install karne ki zaroorat nahi. Linux par, pacwiz bubblewrap ka istemal karta hai jab ye installed ho, aur model code ko aapke `hosts` setting ya purane kernel par sites tak pohanchne ke liye iski zaroorat hoti hai. Agar koi kaam karta sandbox na ho, to model code nahi chal sakta (`PACWIZ_SANDBOX=off` isko bina sandbox ke chalata hai). Windows par, allowed sites tak pohanchne ke liye ek martaba loopback exemption chahiye, jo administrator ki darkhwast karta hai. `pacwiz sandbox install` ek mazboot Windows sandbox ko chunata hai, Claude Code ka: ye ek martaba administrator rights mangta hai, dekhein [the sandbox](../../README.md#the-sandbox-on-windows). |
| **Ek model** (only for questions) | Ollama, aapke machine par ya kisi aur par; ya Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Amazon ka open-weight Ergo) ya OpenRouter ke liye API key; ya Claude Code. Package manager, `repos`, `name`, `license`, `vulns` aur `db` ko koi zaroorat nahi. |
| **Zabaanen** (only those you use) | R 4.1+; Python 3.9+ (uv installs ko tez karta hai); Node.js 22.6+ (TypeScript 22.6 se native chalti hai); Go; Rust; Java (ek JDK, proxy agent ke liye); Ruby. `git` for `pacwiz repos`, `ssh` for `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, har ek ke saath pacwiz program `PATH` par. |
| **Source se banane** | Rust 1.89+ (`cargo`), aur `git` ya koi download tool. |

`pacwiz doctor` kehta hai ke usne aapke machine par kya paya.

## Nasb

macOS aur Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Kya curl nahi? Yeh wget ke sath bhi kaam karta hai (busybox ka bhi chalta hai), aur installer phir wget se download karta hai:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd` se, ya jahan scripts pipe se nahi chal sakti (`curl.exe` Windows 10 aur baad mein aata hai):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Haath se, bina kisi download tool ke:** apne system ke liye file [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] browser se lein (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` waghera), uske `.sha256` ke sath, usay check karein (`sha256sum pacwiz-linux-x86_64`, macOS par `shasum -a 256`, Windows par `Get-FileHash`), use executable banayein (`chmod +x`) aur apne `PATH` par `pacwiz` ke roop mein rakhein. Har file ke paas ek Sigstore bundle (`.sigstore.json`) bhi hota hai `cosign verify-blob` ke liye.

**Source se** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux aur Omarchy: ek PKGBUILD [packaging/community/aur](../../packaging/community/aur)] mein hai. CI ise build karta hai, install karta hai aur har tabdeeli par chalata hai.

**Installers kya karte hain.** Har ek aapke system ke liye build download karta hai aur install karne se pehle uska SHA-256 check karta hai, aur jab [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) installed ho (`PACWIZ_REQUIRE_SIGNATURE=1` signature ko zaroori banata hai) to uska Sigstore signature bhi check karta hai:
- macOS aur Linux: `~/.local/bin` mein;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` mein, jo aapke PATH mein add hota hai.

Abhi tak koi release nahi hai, is liye woh main branch ka newest build lete hain.

**Sandbox ko kuch bhi install karne ki zaroorat nahi** macOS, Windows ya Linux 6.2 aur baad mein, jahan pacwiz kernel ke apne Landlock aur seccomp ka istemal karta hai. Bubblewrap bhi install karein (`apt install bubblewrap`, `dnf install bubblewrap` ya `pacman -S bubblewrap`): pacwiz Linux par isko tarjeeh deta hai, ye aapke `hosts` setting mein model code ko sites tak pahunchne deta hai, aur purane kernel par ye zaroori hai. Agar working sandbox na ho, to model code nahi chal sakta.

**Yeh dekhne ke liye ke pacwiz aapke machine par kya use kar sakta hai,** `pacwiz doctor` chalayein.

**Uninstall karne ke liye,** binary ko delete karein, aur uska folder bhi agar aap apne labs aur settings ko bhi hataana chahte hain:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Pehli release ke baad

Abhi tak kuch bhi publish nahi hua. Har release in cheezon tak jayegi, is repository ke release workflows se (`release.yml`, `publish.yml`, jo har channel ko pehle dry-run karte hain):

| kahan | kya | kaise aap install karenge |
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
| Scoop, winget | Windows (manifests `publish.yml` dwara banaye gaye hain aur release par bheje jate hain) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (package tayar ki ja rahi hai, noqtis ki tarah, T2 mirrors par crimlab.dev aur noqtis.dev ke liye) | `t2 install pacwiz` |

## Package manager (model ki zaroorat nahi)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** package managers ke apne update commands chalata hai, ek waqt mein ek. Jo managers ko root ki zaroorat hoti hai, woh aap ke liye print hotay hain taake aap chalain, pacwiz kabhi bhi inko nahi chalata.

**`pacwiz repos`** har copy ki branches, worktrees, stashes aur staged, changed aur untracked files ko padhta hai. Yeh kabhi fetch nahi karta jab tak aap na poochain (`pacwiz repos sync --apply`).

### Yeh hi, model ke saath

Model ke paas bhi package manager ke tools hain: `find` (registries ko search karne ke liye), `install`, `updates` (kya outdated hai), `update` aur `repos`. Saaf alfaaz mein poochain:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Where installs go.** Baghair `--here` ke, model installs question ke lab mein hoti hain, aur aap ki apni libraries waisa hi rehti hain. `--here` ke saath, yeh un jagahon par install hoti hain jahan packages aam tor par rehte hain, jaise `pacwiz add` karta hai.
- **What needs your yes.** Yeh sirf `--allow-update` ke saath updates lagata hai, ya phir jab aap haan kehte hain jab yeh poochta hai. Jo package mojood nahi hota usko rad kar diya jata hai, aur naya ya kam istemal hone wala package aap ki haan mangta hai.

## Research questions (model ki zaroorat)

`pacwiz setup` ko aik dafa chalain. Yeh aap ke paas jo already hai usko dhoondta hai aur aap ko chunne deta hai:

- **Ollama aap ke machine par.** Muft aur private: install [Ollama](https://ollama.com), phir `ollama pull qwen3.5:4b`.
- **Ollama kisi doosre machine par,** jaise ke koi server jo aap SSH ya Tailscale se pohanchte hain: `OLLAMA_HOST` ko us par set karein (`OLLAMA_HOST=myserver:11434`), ya phir `ssh -N -L 11434:localhost:11434 myserver` ke saath port forward karein aur use aise istemal karein jaise woh local ho.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **An API key** Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, default tor par Amazon ka open-weight Ergo 1.0 as `global.amazon.ergo-1.0`, `AWS_BEARER_TOKEN_BEDROCK` aur `AWS_REGION` ke saath) ya OpenRouter, ya koi bhi OpenAI‑compatible server ke liye. Ergo ke open weights (`Amazon-FMR/Ergo` on Hugging Face) jo vLLM ya SGLang se serve hote hain, OpenAI‑compatible route ke zariye kaam karte hain. Provider ke naam par model ka naam rakhein, jaise ke `gemini:MODEL` Google ke naye models me se ek ke liye.
- **Claude Code**, agar woh install ho.

Agar aap Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ya Antigravity istemal karte hain, `pacwiz import` ye sab le aata hai:
- unke notes jo aap ke baare mein hain;
- unke MCP servers, jinme wo servers shamil hain jo sirf ek project ke liye rakhe gaye hain, aur phir sirf us project ke andar hi start hote hain;
- unke API keys;
- unka model.

pacwiz ye pehli dafa jab aap ise kholte hain to offer karta hai, aur baad mein koi naya cheez mention karta hai.

Then ask:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** Har sawaal ek lab mein chalti hai: ek folder jisme apni package library hoti hai. Yeh code, output, har qadam aur uske baare mein liye gaye har faisle ko rakhta hai.

**Commands for labs:**
- `pacwiz labs` unko list karta hai.
- `pacwiz replay LAB` ek lab ko dobara chalata hai aur kya badla report karta hai.

**Options:**
- `--allow-install` model ko allow karta hai ke wo packages lab mein install kare.
- `--here` aap ke apne R ya Python, current folder, aur aap ki aam libraries ka istemal karta hai.

**In the interactive screen,** model helpers (subtasks) start kar sakta hai jo ek saath chalti hain, aur aap `/bg` ke saath sawaal background mein bhej sakte hain. `/agents` sab kuch jo chal raha hai list karta hai; arrow keys aur Enter se koi ek khola ja sakta hai.

**Long questions.** Jab koi sawaal kai steps ka hota hai, pacwiz conversation ko model ke context window ke andar rakhta hai, jaise Hermes aur Claude Code karte hain. Window ke 75% par yeh purane tool output ko trim karta hai, phir zaroorat par conversation ke beech ko condense karta hai. Aap ka sawaal aur aakhri steps hamesha rakhe jate hain.

## Dusre agents se

pacwiz bhi ek MCP server hai, is liye dusre agents uske tools (packages ki talaash, documentation parhna, sandboxed lab mein code chalana, updates dhoondna, repositories ka muqabala) istemal kar sakte hain. Har agent ka apna tareeqa isko add karne ka:

| Agent | pacwiz add karein |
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

`pacwiz connect` 38 agents ko janta hai aur har ek apne MCP settings kahan rakhta hai, Linux, macOS aur Windows par: Claude Code aur Claude Desktop, Codex, Cursor, VS Code (aur usmein Copilot), the Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf and Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio and more (the list follows [REA](https://github.com/morluto/rea)'s catalogue). Jab kisi agent ke paas iske liye apna command hota hai (`claude mcp add`, `codex mcp add`, `code --add-mcp`), to use istemal kiya jata hai; warna agent ke settings file mein pacwiz ke liye ek entry us file ke apne form mein daal di jati hai, baqi tamam settings ko barqarar rakhte hue aur purani file ki ek copy uske saath save ki jati hai (`FILE.pacwiz-backup`). Jo settings file mein comments hain, unko chhoda jata hai, aur pacwiz haath se add karne ke liye entry print karta hai. `--dry-run` dikhata hai ke kya tabdeel hoga.

Jo command likhi jati hai wo pacwiz ka absolute path hota hai, kyunke dock ya menu se start hone wali app aapke shell ke `PATH` ko nahi dekh pati; `--use-path` plain `pacwiz` likhta hai, ek aise pacwiz ke liye jo move karta hai (misal ke taur par version manager). Haath se bhi yehi cheez hoti hai:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Zyada connections:**
- `pacwiz call TOOL JSON` ek tool chalata hai aur natija print karta hai.
- `pacwiz bridge` Claude Managed Agents session ke tools aapke machine par chalata hai.

## R se

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Remotes ya pak ke baghair, base R yeh karta hai:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/` mein Python, Go, TypeScript, Java, C++, Rust, Ruby aur .NET ke clients mojood hain. Har ek ka manual hai, jismein ek getting-started guide aur har call ke liye ek page hota hai: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Salamti

Ek model ghalat ho sakta hai, aur woh us matn se dhoka kha sakta hai jo woh padhta hai. pacwiz uske code ki karne ki salahiyat ko dono halat mein limit karta hai.

- **Sandbox.** Model ka likha hua code operating system ke sandbox mein chalta hai:
  - Seatbelt macOS par, Windows par AppContainer (ya, apni marzi se, neeche ka sandbox), aur Linux par bubblewrap, ya Landlock seccomp ke sath (Linux 6.2 aur baad) bina iske; agar koi nahi, to model ka code nahi chal sakta;
  - ye sirf apne lab mein likh sakta hai;
  - ye `~/.ssh`, cloud logins, browser profiles ya `keys.env` ko read nahi kar sakta;
  - uska environment koi key, token ya password nahi rakhta.

  <a id="the-sandbox-on-windows"></a>Windows par, `pacwiz sandbox install` sandbox select karta hai [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), jo Claude Code use karta hai, pacwiz mein built-in hai]. Model ka code phir apne local account ke taur par chalaya jata hai, ek write-restricted token ke neeche, aur Windows Filtering Platform is account ko sirf pacwiz ke proxy tak pohanchne deta hai, is liye network sirf `hosts` ke sites hain aur kuch bhi nahi. Aapka profile is se band rehta hai. Installation machine-wide hoti hai, ek dafa administrator rights mangti hai, aur sandbox-runtime ke sath share hoti hai jab woh bhi install ho jata hai; sandbox-runtime apni Windows support ko alpha kehte hain. `pacwiz sandbox off` wapas AppContainer par jata hai, `pacwiz sandbox uninstall` installation ko hata deta hai, `pacwiz sandbox status` isko dikhata hai.
- **Network.** Off jab tak aap `hosts` setting mein sites list nahi karte.
- **API keys.** Jo key aap kisi site ke liye allow karte hain, woh sirf us site ki taraf jaate waqt swap hoti hai, aur sirf un requests mein jo read karte hain. Code ek stand‑in dekhta hai.
- **Approvals.** Jo steps files delete karte hain, credentials read karte hain, naya ya kam istemal hone wala package install karte hain, ya kisi aur MCP server ke tools use karte hain, woh aapke haan ka intezar karte hain. Jo package maujood nahi, usko rad kar diya jata hai.
- **Text from outside.** Files, pages aur tool output se hidden characters saaf kiye jate hain aur injected orders ke liye check kiya jata hai. Jo kuch bhi milta hai, woh aapko dikhaya jata hai aur model ke liye mark kiya jata hai.
- **Record.** Har lab ka `decisions.jsonl` record karta hai kya allow hua aur kya refuse hua.
- **Checking your own setup.** `pacwiz audit` koi bhi setting jo khula chhor deti hai, aur ab tak defences ne kya roka hai, list karta hai.

[THREATS.md](../../THREATS.md) har known tareeke se guzarta hai jisse AI tool nuqsan pohcha sakta hai aur pacwiz iske baare mein kya karta hai. [SECURITY.md](../../SECURITY.md) batata hai ke masla kaise report karein.

## Tanzeemat

`pacwiz config` har setting ko uske environment variable aur default ke sath list karta hai. `pacwiz config set KEY VALUE` ek ko save karta hai.

| Setting | Yeh kya karta hai |
|---|---|
| `model` | kaun sa model istemal karna hai |
| `approvals` | `ask` (har qadam), `auto` (sirf khatarnaak qadam), `off` |
| `hosts` | sites jahan model code pohanch sakta hai, misaal ke taur par `pypi.org,cran.r-project.org` |
| `keyhosts` | kaun si key kis site par ja sakti hai (`NAME=host`; `NAME:write=host` isse likhne deti hai) |
| `ctx` | model ka context window, tokens mein |
| `steps` | sawal ke liye sab se zyada turns (default 25) |
| `max_tokens` | har sawal ke liye token limit; default tor par band |

Keys `keys.env` mein pacwiz ke folder mein rehte hain, sirf aap ke liye readable.

## Benchmarks aur tests

- [BENCH.md](../../BENCH.md): raftaar, size aur install times, jo scripts mein `bench/` se maap liye gaye hain. Nightly `bench` workflow isay dobara banata hai: har run nayi tables ko apne summary page par dikhata hai aur unhein apne `bench` artifact ke tor par rakhta hai.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex aur Hermes ek hi model par ek hi sawalat ke jawab de rahe hain.
- [bench/redteam](../../bench/redteam): barah injection attacks jo ek data file mein chhupe hue hain, real model ke zariye chalaye gaye.
- `core/tests/breach.sh` har push par, Linux, macOS aur Windows par chalti hai. Yeh check karti hai ke code kya haasil kar sakta hai agar model ko dhoka diya jaye: files, credentials, keys, network.

## Makhzan

| Folder | Mazmun |
|---|---|
| `core/` | pacwiz program (Rust) |
| `r/`, `clients/` | R client aur doosri zabano ke clients |
| `bench/` | benchmarks |
| `.github/workflows/` | CI: Linux, macOS aur Windows x86 aur ARM par, FreeBSD, OpenBSD aur NetBSD, nau Linux distributions (Wolfi unmein se), fuzzing, CodeQL, sanitizers |

Dastavez: https://pacwiz.crimlab.dev

## pacwiz ka hawala dena

GitHub ka "Cite this repository" button istemal karein, jo ke [CITATION.cff](../../CITATION.cff). Yeh pacwiz ke liye citation deta hai, aur agar aap unke natayij istemal karte hain to references ke neeche benchmarks ki list deta hai.

## Licence

- **The software** copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) hai aur kisi bhi [Apache License 2.0](../../LICENSE-APACHE), [BSD 3-Clause License](../../LICENSE-BSD) ya [MIT License](../../LICENSE-MIT) ke tehat licensed hai (aapki marzi se) (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contributions teenon ke tehat li jati hain.
- **The benchmark results and data** (`BENCH.md` aur sawalat, data aur natayij jo `bench/accuracy/` aur `bench/redteam/` mein hain) [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) ke tehat licensed hain. Aap inhen dubara istemal kar sakte hain agar aap credit dein "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" aur jo aap in se banate hain usko bhi waisa hi share karein. Dekhein [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` files ko bilkul waise hi list karta hai.
