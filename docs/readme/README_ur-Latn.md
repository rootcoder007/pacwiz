<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Roman Urdu: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 4097a604fa9c9b70 -->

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

pacwiz saat zubano ke liye packages install aur update karta hai, aap ke git repositories ki copies ka record rakhta hai, aur agar aap usay ek model dete hain, to sandbox mein code chalakar research ke sawalat ke jawab deta hai.

Package manager apne aap kaam karta hai, bina AI ke. Ek model ke saath, aap seedhe alfaaz mein bhi is se keh sakte hain: in packages ko install karo, kya purana ho gaya hai, in managers ko update karo.

## Repository ka phailav, aur pacwiz is ke baare mein kya karta hai

Coding agents clone, copy aur worktrees azaadi se add karte hain, aur ek hi project kai folders aur kai machines par mil jata hai. Us laptop par jahan pacwiz develop ho raha hai, `pacwiz repos` mila, 2026-12-09 ko:

| | |
|---|---|
| mashrooe | 49 |
| unke copies (clones, copied folders, worktrees) | 258 |
| worktrees | 151 |
| ek project ki sab se zyada copies | 60 |
| aise copies jinmein commits hain jo kabhi push nahi hue | 104 |
| remote ke peeche rehne wali copies | 128 |
| spare copies, jo main copy se koi kami nahi rakhti | 83 |

- `pacwiz repos` har copy ko uske pehle commit ke mutabiq group karta hai, main copy ka naam rakhta hai, aur har ek ke liye batata hai ke woh current hai, peeche hai, unpushed commits rakhta hai ya changed files hain, ya spare hai.
- `pacwiz repos check --push` us copy mein exit 1 karta hai jahan se push karna risky hota hai, aur `pacwiz repos guard` is check ko pre‑push hook ke taur par install karta hai; `pacwiz repos check hook` Claude Code hook ke liye bhi yehi hai, taake agent ko stale copy se push karne se pehle roka ja sake.
- `pacwiz repos sync --apply` main copies ko fast‑forward karta hai; `pacwiz repos tidy --apply` spare copies ko attic mein shift karta hai aur kabhi delete nahi karta.
- `pacwiz repos --on laptop,server` yehi kaam machines ke beech, ssh ke zariye karta hai.
- Model is ke paas `repos` tool ke roop mein hai, aur commit ya push karne se pehle isko call karta hai jab yeh pata na ho ke kaunsa folder asal repository hai.

## Istemaalaat

- **Ek project ko aik saath kai zubaano mein set up karein.** `pacwiz add fixest pypi:polars npm:typescript` har package ko uski apni zubaan ke mutabiq jahan expect hota hai, uski dependencies ke saath install karta hai.
- **Puri machine ko up-to-date rakhein.** `pacwiz up` 24 package managers se poochta hai ke kya outdated hai (Homebrew, apt, apk, npm, uv, cargo, R, winget aur Scoop inmein se), aur git clones aur GitHub installs ko check karta hai jo koi manager track nahi karta. `pacwiz up --apply` unko update karta hai.
- **Repository ki galat copy mein kaam karna band karein.** Jab ek hi project kai jagahon clone kiya gaya ho, `pacwiz repos` batata hai ke kaunsi copy current hai aur kaunsi pichhe hain ya unpushed kaam rakhti hain. `pacwiz repos guard` ek check add karta hai jo stale copy se push ko rokta hai. `pacwiz repos --on laptop,server` ssh ke zariye kai machines par copies ka muqabla karta hai aur batata hai ke kaunsi machine ke paas sabse nayi copy hai.
- **Statistical claim ko real code ke saath check karein.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ek model ko dono run karta hai aur numbers aur code ke saath jawab deta hai jo unko generate karta hai. Har step rakha jata hai, aur `pacwiz replay` package update ke baad phir se run karta hai taake dikhaye kya badla.
- **Reviewer ko sirf jawab nahi, balki environment bhi dein.** `pacwiz export LAB` likhta hai ke sawaal ke har step ko kaunse exact versions (`renv.lock`, `requirements.txt`, `package.json`) par load kiya gaya, steps khud, `run.sh` aur ek Dockerfile, taake natija bina pacwiz ke dobara banaya aur run kiya ja sake.
- **Data file ka analysis model ko aapki machine dene baghair karein.** `pacwiz aye --data survey.csv "..."` model ka code sandbox mein chalata hai: yeh sirf apne lab mein likhta hai, aapke credentials nahi padh sakta, aur koi aisi website tak nahi pohanchta jo aap ne allow nahi ki.
- **Publish karne se pehle naam check karein.** `pacwiz name mylib` ek saath 33 registries aur distributions se poochta hai (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub aur mazeed) aur batata hai ke naam kahaan liya gaya hai aur kahaan free hai. Jo registry jawab nahi deti, usko aise hi report kiya jata hai, kabhi free nahi.
- **Kisi bhi database ko read karein.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL aur MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON files aur ArcticDB ko list, describe aur query karta hai, har ek apne driver ke through, read-only, sandbox mein; model ko db tool jaisa hi milta hai. DuckDB PostgreSQL aur MySQL ke liye stand karta hai jab unke driver install nahi hote.
- **Isay apne editor se istemal karein.** `pacwiz editor install nvim` Neovim mein :Pacwiz (ask, selection ke saath), :PacwizRun (sandboxed lab ka buffer) aur reports add karta hai; `pacwiz editor install obsidian VAULT` ek Obsidian note ko pacwiz se poochne aur uske code blocks run karne deta hai, jawab note mein rakhe jate hain.
- **Ship karne se pehle known vulnerabilities ko fix karein.** `pacwiz vulns` har dependency (Rust, npm, R, Python, Go) ko OSV.dev ke against check karta hai, jo GitHub ki advisories, NVD ke CVEs aur har ecosystem ke apne database ko ikatha karta hai, aur har ek ko uske CVE, severity, CWE, kya yeh attacker ko code chalane deta hai (RCE), aur jo version isko fix karta hai, ke saath report karta hai. `pacwiz vulns --fix` un versions ko project ke apne tools se install karta hai (project ke environment mein, kabhi aapke system mein nahi) aur phir se check karta hai jab tak kuch na bache. Jab koi bacha hota hai to non-zero exit hota hai, isliye CI is par gate kar sakta hai; model isko vulns tool ke roop mein rakhta hai. Known ka matlab published hai: koi flaw jo kisi ne report nahi ki, wo kisi bhi database mein nahi hota.
- **Aap jo licences par depend karte hain unko check karein.** `pacwiz license` har dependency ke licence ko read karta hai (Rust, npm, R, Python), batata hai kaunse aapke licence ke saath match karte hain, kaunse poore program ko GPL ke andar le jayenge, kaunse conflict karte hain, aur kaunse licences aap le sakte hain; `pacwiz license Apache-2.0 in GPL-2.0-only` ek sawaal ka jawab deta hai. Conflict par non-zero exit hota hai, isliye CI is par gate kar sakta hai. Yeh licence ke naam padhta hai, texts nahi: yeh sawaal dhoondta hai, yeh legal advice nahi hai.
- **Dusre agents ko wahi tools, mehfooz tareeke se dein.** `pacwiz serve` pacwiz ke tools Claude Code, Codex, Cursor aur kisi bhi MCP client ko offer karta hai, same sandbox aur bahar se aane wale text par same checks ke saath. Ulta, `pacwiz mcp add rea` pacwiz ke model [REA](https://github.com/morluto/rea) ke reverse-engineering tools, aur `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) ke 3D modelling deta hai; koi bhi MCP server same tareeke se add kiya ja sakta hai.

## Requirements

| | |
|---|---|
| **نظام** | Linux (x86_64, aarch64; glibc ya musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): ready-built. FreeBSD, OpenBSD aur NetBSD: installer ke zariye source se banaye gaye (CI teenon ko build aur test karta hai). |
| **سینڈ باکس** | macOS (Seatbelt), Windows (AppContainer) ya Linux 5.13 aur baad (Landlock aur seccomp) par kuch install karne ki zaroorat nahi. Linux par, bubblewrap bhi agar model code ko aapke `hosts` setting mein sites tak pohanchna ho, ya agar aapka kernel purana ho. Windows par, allowed sites tak pohanchne ke liye ek martaba loopback exemption chahiye, jo administrator ki darkhwast hoti hai. |
| **ایک ماڈل** (only for questions) | Ollama, aapke machine par ya kisi aur par; ya Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse ya OpenRouter ke liye API key; ya Claude Code. Package manager, `repos`, `name`, `license`, `vulns` aur `db` ko koi zaroorat nahi. |
| **زبانیں** (only those you use) | R 4.1+; Python 3.9+ (uv installs ko tez karta hai); Node.js 22.6+ (TypeScript 22.6 se native chalti hai); Go; Rust; Java (ek JDK, proxy agent ke liye); Ruby. `git` for `pacwiz repos`, `ssh` for `--on`. |
| **کلائنٹس** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, har ek ke saath pacwiz program `PATH` par. |
| **ماخذ سے تعمیر** | Rust 1.88+ (`cargo`), aur `git` ya koi download tool. |

`pacwiz doctor` kehta hai ke usne aapke machine par kya paya.

## Nasb

macOS aur Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Kya curl nahi? Yeh wget ke sath bhi hai (busybox ka bhi kaam karta hai), aur installer phir wget se download karta hai:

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

**Haath se, bilkul bhi download tool ke baghair:** apne system ke liye file lein [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] browser mein (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` waghera), uske `.sha256` ke sath, isay check karein (`sha256sum pacwiz-linux-x86_64`, macOS par `shasum -a 256`, Windows par `Get-FileHash`), ise executable banayein (`chmod +x`) aur ise apne `PATH` par `pacwiz` ke tor par rakhein. Har file ke paas ek Sigstore bundle (`.sigstore.json`) bhi hota hai `cosign verify-blob` ke liye.

**Source se** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux aur Omarchy: ek PKGBUILD [packaging/community/aur](../../packaging/community/aur)] mein hai. CI ise build karta hai, install karta hai aur har tabdeeli par chalata hai.

**Installers kya karte hain.** Har ek aapke system ke liye build download karta hai aur install karne se pehle uska SHA‑256 check karta hai:
- macOS aur Linux: `~/.local/bin` mein;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` mein, jo aapke PATH mein add hota hai.

Abhi tak koi release nahi hai, isliye woh main branch ka newest build lete hain.

**Sandbox ko kuch bhi install karne ki zaroorat nahi** macOS, Windows ya Linux 5.13 aur baad mein. Linux par, pacwiz kernel ke apne Land‑lock aur seccomp ka istemal karta hai. Bubblewrap bhi install karein (`apt install bubblewrap`, `dnf install bubblewrap` ya `pacman -S bubblewrap`) agar model code aapke `hosts` setting ke sites tak pohanchna chahiye, ya agar aapka kernel purana hai.

**Check karne ke liye ke pacwiz aapke machine par kya use kar sakta hai,** `pacwiz doctor` chalayein.

**Uninstall karne ke liye,** binary ko delete karein, aur uska folder bhi agar aap apne labs aur settings bhi hataana chahte hain:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Pehli release ke baad

Abhi tak kuch bhi publish nahi hua. Har release in tak jayegi, is repository ke release workflows se (`release.yml`, `publish.yml`, jo har channel ko pehle dry‑run karte hain):

| kahan | kya | kaise aap install karenge |
|---|---|---|
| GitHub Releases | har system ke liye program, SHA-256, Sigstore signatures, SBOM aur SLSA provenance ke sath | upar ke installers |
| Homebrew | program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | program aur Rust client | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python client | `pip install pacwiz` |
| npm | TypeScript client | `npm install pacwiz` |
| Go | Go client (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java client | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby client | `gem install pacwiz` |
| NuGet | .NET client | `dotnet add package Pacwiz` |
| r-universe, phir CRAN | R client | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi image | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org par repository |
| Scoop, winget | Windows (manifests `publish.yml` ke dwara banaye jate hain aur release par bheje jate hain) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (package tayar ho raha hai, noqtis ka jaise, T2 mirrors par crimlab.dev aur noqtis.dev ke liye) | `t2 install pacwiz` |

## Package manager (model ki zaroorat nahi)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** package managers ke apne update commands chalata hai, ek waqt mein ek. Jo managers ko root ki zaroorat hoti hai, woh aapke liye print kiye jate hain taake aap chalayein, pacwiz kabhi nahi chalata.

**`pacwiz repos`** har copy ki branches, worktrees, stashes aur staged, changed aur untracked files ko read karta hai. Yeh kabhi fetch nahi karta jab tak aap na poochain (`pacwiz repos sync --apply`).

### Yeh hi, model ke saath

Model ke paas bhi package manager ke tools hain: `find` (registries ko search karne ke liye), `install`, `updates` (kya outdated hai), `update` aur `repos`. Seedhe alfaaz mein poochain:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Jahan installs jate hain.** Baghair `--here` ke, model installs ko question ke lab mein karta hai, aur aapki apni libraries jaise ki hain waisi hi rehti hain. `--here` ke saath, yeh installs un jagahon par hoti hain jahan packages aam tor par rehte hain, jaise `pacwiz add` karta hai.
- **Kya aapki haan mangta hai.** Yeh sirf `--allow-update` ke saath updates apply karta hai, ya phir jab aap haan kehte hain jab yeh poochta hai. Jo package maujood nahi hota usse rad kar diya jata hai, aur naya ya kam istemal hone wala package aapki haan mangta hai.

## Tahqiqi Sawalat (model ki zaroorat)

Run `pacwiz setup` ko aik dafa chalain. Yeh dekhta hai ke aap ke paas kya hai aur aap ko intikhab karne deta hai:

- **Ollama aap ke machine par.** Muft aur khaas: install [Ollama](https://ollama.com), phir `ollama pull qwen3.5:4b`.
- **Ollama kisi doosri machine par,** jaise ke koi server jo aap SSH ya Tailscale se pohanchte hain: `OLLAMA_HOST` ko us par set karein (`OLLAMA_HOST=myserver:11434`), ya phir `ssh -N -L 11434:localhost:11434 myserver` ke zariye port forward karein aur use aise istemal karein jaise woh local ho.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) ya OpenRouter ke liye ek API key**, ya koi bhi OpenAI‑compatible server. Provider ke naam par model ka naam rakhein, maslan `gemini:MODEL` Google ke naye models me se ek ke liye.
- **Claude Code**, agar woh install ho.

Agar aap Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ya Antigravity istemal karte hain, `pacwiz import` ye sab le aata hai:
- unke aap ke baare mein notes;
- unke MCP servers, jinme woh servers shamil hain jo sirf ek project ke liye rakhe gaye hain, jo phir sirf us project ke andar start hote hain;
- unke API keys;
- unka model.

pacwiz ye pehli dafa jab aap ise kholte hain to offer karta hai, aur baad mein koi naya cheez mention karta hai.

Phir poochain:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Ek sawal kya paida karta hai.** Har sawal ek lab mein chalti hai: ek folder jisme apni package library hoti hai. Yeh code, output, har qadam aur uske baare mein liye gaye har faisle ko rakhta hai.

**Labs ke liye commands:**
- `pacwiz labs` unko list karta hai.
- `pacwiz replay LAB` lab ko dobara chalata hai aur batata hai kya tabdeeli aayi.

**Intikhabat:**
- `--allow-install` model ko lab mein packages install karne deta hai.
- `--here` aap ke apne R ya Python, maujooda folder, aur aap ki mamooli libraries ka istemal karta hai.

**Interactive screen mein,** model helpers (subtasks) shuru kar sakta hai jo ek saath chalti hain, aur aap `/bg` ke zariye sawal background mein bhej sakte hain. `/agents` sab kuch jo chal raha hai list karta hai; arrow keys aur Enter se koi ek khola ja sakta hai.

**Lambe sawalat.** Jab koi sawal kai qadam rakhta hai, pacwiz conversation ko model ke context window ke andar rakhta hai, jaise Hermes aur Claude Code karte hain. Window ke 75% par yeh purane tool output ko trim karta hai, phir zaroorat parne par conversation ke darmiyan ko condense karta hai. Aap ka sawal aur aakhri qadam hamesha rakhe jate hain.

## Dusre agents se

pacwiz bhi ek MCP server hai, is liye dusre agents uske tools istemal kar sakte hain (packages ki talash, documentation parhna, sandboxed lab mein code chalana, updates dhoondna, repositories ka muqabla):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Zyada connections:**
- `pacwiz call TOOL JSON` aik tool chalata hai aur natija print karta hai.
- `pacwiz bridge` aapke machine par Claude Managed Agents session ke tools chalata hai.

## R se

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Bina remotes ya pak ke, base R yeh karta hai:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/` mein Python, Go, TypeScript, Java, C++, Rust, Ruby aur .NET ke clients mojood hain. Har ek ka ek manual hai, jismein getting-started guide aur har call ke liye ek page hota hai: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## سلامتی

Ek model ghalat ho sakta hai, aur woh padhe hue matn se dhoka kha sakta hai. pacwiz uske code ki karne ki salahiyat ko dono tarah se limit karta hai.

- **Sandbox.** Model ke likhe hue code operating system ke sandbox mein chalti hai:
  - macOS par Seatbelt, Windows par AppContainer, aur Linux par Landlock seccomp ke saath (bubblewrap jab code allowed sites tak pohanch sakta ho, ya kernel 5.13 se purana ho);
  - ye sirf apne lab mein likh sakta hai;
  - ye `~/.ssh`, cloud logins, browser profiles ya `keys.env` nahi padh sakta;
  - uske environment mein koi key, token ya password nahi hota.
- **Network.** Band rehta hai jab tak aap `hosts` setting mein sites list nahi karte.
- **API keys.** Ek key jo aap kisi site ke liye allow karte hain, sirf us site tak jaane ke raaste mein swap hoti hai, aur sirf un requests mein jo read karte hain. Code ek stand-in dekhta hai.
- **Approvals.** Woh steps jo files delete karte hain, credentials read karte hain, naya ya kam istemal hone wala package install karte hain, ya kisi dusre MCP server ke tools use karte hain, aapke haan ka intizar karte hain. Jo package maujood nahi hota, use mana kar diya jata hai.
- **Bahar ka matn.** Files, pages aur tool output ko hidden characters se saaf kiya jata hai aur injected orders ke liye check kiya jata hai. Jo bhi milta hai, aapko dikhaya jata hai aur model ke liye mark kiya jata hai.
- **Record.** Har lab ka `decisions.jsonl` record karta hai ke kya allow hua aur kya mana hua.
- **Apni setup ki checking.** `pacwiz audit` koi bhi setting jo khula chhor deti hai, aur ab tak defences ne kya roka hai, list karta hai.

[THREATS.md](../../THREATS.md) har known tareeke se guzarta hai jisme AI tool nuqsan pohcha sakta hai aur pacwiz iske baare mein kya karta hai. [SECURITY.md](../../SECURITY.md) batata hai ke masla report kaise karein.

## Tartee baat

`pacwiz config` har setting ko uske environment variable aur default ke sath list karta hai. `pacwiz config set KEY VALUE` ek ko save karta hai.

| Setting | Kya karta hai |
|---|---|
| `model` | kaun sa model istemal karna hai |
| `approvals` | `ask` (har qadam), `auto` (sirf risky qadam), `off` |
| `hosts` | sites jahan model code pohanch sakta hai, misaal ke taur par `pypi.org,cran.r-project.org` |
| `keyhosts` | kaun si key kis site par ja sakti hai (`NAME=host`; `NAME:write=host` ise likhne deti hai) |
| `ctx` | model ka context window, tokens mein |
| `steps` | sawal ke liye sab se zyada turns (default 25) |
| `max_tokens` | har sawal ke liye token limit; default off |

Keys `keys.env` mein pacwiz ke folder mein rehte hain, sirf aap ke liye readable.

## Benchmarks and tests

- [BENCH.md](../../BENCH.md): raftaar, size aur install times, jo scripts mein `bench/` se maap liye gaye hain aur har push ke baad main mein update hotay hain.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex aur Hermes ek hi model par ek hi sawalat ke jawab de rahe hain.
- [bench/redteam](../../bench/redteam): barah injection attacks jo ek data file mein chhupe hue hain, ek haqeeqi model ke zariye chalaye gaye.
- `core/tests/breach.sh` har push par, Linux, macOS aur Windows par chalti hai. Yeh check karti hai ke code kya haasil kar sakta hai agar model ko dhoka diya jaye: files, credentials, keys, network.

## Makhzan

| Folder | Mazmun |
|---|---|
| `core/` | ye pacwiz program (Rust) |
| `r/`, `clients/` | R client aur doosri zabano ke clients |
| `bench/` | benchmark |
| `.github/workflows/` | CI: Linux, macOS aur Windows x86 aur ARM par, FreeBSD, OpenBSD aur NetBSD, nau Linux distributions (Wolfi inmein se), fuzzing, CodeQL, sanitizers |

Dastaveezat: https://pacwiz.crimlab.dev

## Citing pacwiz

Use GitHub's "Cite this repository" button, which reads [CITATION.cff](../../CITATION.cff). It gives the citation for pacwiz, and lists the benchmarks under its references if you use their results.

## Licence

- **Software** ka copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) hai aur licensed hai kisi bhi [Apache License 2.0](../../LICENSE-APACHE), [BSD 3-Clause License](../../LICENSE-BSD) ya [MIT License](../../LICENSE-MIT), aapki marzi se (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contributions teenon ke tehat li jati hain.
- **Benchmark results aur data** (`BENCH.md` aur questions, data aur results `bench/accuracy/` aur `bench/redteam/` mein) ka license [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) hai. Aap inhein dobara istemal kar sakte hain agar aap credit dete hain "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" aur jo aap in se banate hain usay bhi isi tarah share karein. Dekhein [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` files ko bilkul waise hi list karta hai.
