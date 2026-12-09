<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Roman Urdu: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 12f4cde8143b8c44 -->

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

pacwiz saat zubano ke liye packages install aur update karta hai, aapke git repositories ki copies ka record rakhta hai, aur agar aap usay koi model dete hain, to sandbox mein code chalakar research ke sawalat ke jawab deta hai.

Package manager khud se kaam karta hai, bina AI ke. Agar aapke paas model ho, to aap seedhe alfaaz mein bhi is se keh sakte hain: in packages ko install karo, kya outdated hai, in managers ko update karo.

## Repository ka phailav, aur pacwiz is ke baare mein kya karta hai

Coding agents bar bar clone, copy aur worktrees add karte rehte hain, aur ek hi project kai folders aur kai machines par paida ho jata hai. Us machine par jahan pacwiz develop kiya gaya hai, `pacwiz repos` mila, 2026-12-09 ko:

| | |
|---|---|
| projects | 49 |
| unke copies (clones, copy ki hui folders, worktrees) | 258 |
| worktrees | 151 |
| ek project ki sab se zyada copies | 60 |
| aise copies jinmein commits hain jo kabhi push nahi hue | 104 |
| remote se peeche rehne wali copies | 128 |
| spare copies, jo main copy se koi kami nahi rakhti | 83 |

Ek copy jo remote se peeche hai, usmein ki gayi kaam push karne par GitHub par pehle se maujood kaam ko undo kar sakta hai; spare copy mein rehne wala kaam asani se kho jata hai. pacwiz isko control mein rakhta hai:

- `pacwiz repos` har copy ko uske pehle commit ke mutabiq group karta hai, main copy ka naam rakhta hai, aur har ek ke liye batata hai ke woh current hai, peeche hai, unpushed commits ya changed files rakhta hai, ya spare hai.
- `pacwiz repos check --push` us copy mein exit 1 karta hai jahan se push karna risky hota hai, aur `pacwiz repos guard` is check ko pre‑push hook ke taur par install karta hai; `pacwiz repos check hook` Claude Code hook ke liye bhi yehi karta hai, taake agent ko stale copy se push karne se pehle roka ja sake.
- `pacwiz repos sync --apply` main copies ko fast‑forward karta hai; `pacwiz repos tidy --apply` spare copies ko attic (storage) mein shift karta hai aur kabhi delete nahi karta.
- `pacwiz repos --on machine1,machine2` ye kaam machines ke beech, ssh ke zariye, bhi karta hai.
- Model ke paas ye `repos` tool ke roop mein hai, aur commit ya push karne se pehle isko call karta hai jab ye pata na ho ke kaunsa folder asal repository hai.

## Istemaal

- **Ek project ko ek saath kai zubaano mein set up karein.** `pacwiz add fixest pypi:polars npm:typescript` har package ko uski apni zubaan ke mutabiq install karta hai, uski dependencies ke saath. Jo package pehle se maujood hai lekin uske sab se naye release se purana hai (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) usko update kiya jata hai, aur pacwiz yeh batata hai, baghair purane copy ko rakhne ke jab koi cheez install ho. Unki dependencies jo naye release (R aur Python) rakhti hain, unko list kiya jata hai aur offer kiya jata hai; `pacwiz add --deps` unko baghair pooche update karta hai.
- **Puri machine ko up-to-date rakhein.** `pacwiz up` 24 package managers ko poochta hai ke kya outdated hai (Homebrew, apt, apk, npm, uv, cargo, R, winget aur Scoop waghera), aur git clones aur GitHub installs ko check karta hai jo koi manager track nahi karta. `pacwiz up --apply` unko update karta hai.
- **Galat repository copy mein kaam karna band karein.** Jab ek hi project kai jagahon par cloned ho, `pacwiz repos` batata hai kaunsi copy current hai aur kaunsi peeche hai ya unpushed kaam rakhti hai. `pacwiz repos guard` ek check add karta hai jo stale copy se push ko rokta hai. `pacwiz repos --on machine1,machine2` kai machines par ssh ke zariye copies ka muqabla karta hai aur batata hai kaunsi machine ke paas sab se naya version hai.
- **Real code ke saath statistical claim ko check karein.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ke paas ek model hai jo dono chalata hai aur numbers aur code ke saath jawab deta hai jo unko generate kiya. Har step rakha jata hai, aur `pacwiz replay` package update ke baad phir se chalata hai taake dikhaya ja sake kya badla.
- **Reviewer ko sirf answer nahi, balki environment bhi dein.** `pacwiz export LAB` likhta hai har step jo ek sawaal load karta hai, bilkul exact versions (`renv.lock`, `requirements.txt`, `package.json`), steps khud, `run.sh` aur ek Dockerfile, taake natija bina pacwiz ke dobara banaya aur chalaya ja sake.
- **Apni machine ko model ko diye baghair data file ka analysis karein.** `pacwiz aye --data survey.csv "..."` model ka code sandbox mein chalata hai: sirf apne lab mein likhta hai, aapke credentials nahi padh sakta, aur koi website tak nahi pohanchta jo aap ne allow nahi ki.
- **Publish karne se pehle naam check karein.** `pacwiz name mylib` ek saath 33 registries aur distributions se poochta hai (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub aur mazeed) aur batata hai kaha naam liya gaya hai aur kaha free hai. Jo registry jawab nahi deti, usko aise hi report kiya jata hai, kabhi free nahi.
- **Kisi bhi database ko read karein.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL aur MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON files aur ArcticDB ko list, describe aur query karta hai, har ek apne driver ke through, sirf read-only, sandbox mein; model ko db tool jaisa hi milta hai. DuckDB PostgreSQL aur MySQL ki jagah aata hai jab unka driver install nahi hota.
- **Isay apne editor se istemal karein.** `pacwiz editor install nvim` :Pacwiz (ask, selection ke saath), :PacwizRun (sandboxed lab mein buffer) aur reports ko Neovim mein add karta hai; `pacwiz editor install obsidian VAULT` ek Obsidian note ko pacwiz se poochne aur uske code blocks chalane deta hai, jawab note mein rakhe jate hain.
- **Ship karne se pehle known vulnerabilities ko fix karein.** `pacwiz vulns` har dependency (Rust, npm, R, Python, Ruby, .NET, Go) ko OSV.dev ke against check karta hai: lockfiles kya pin karte hain, folder aur uske niche har folder mein (Cargo.lock, package-lock.json, requirements files, Gemfile.lock, packages.lock.json, go.sum, renv.lock), lekin is machine par jo installed hai usko nahi. OSV.dev GitHub ki advisories, NVD ke CVEs aur har ecosystem ke apne database ikatha karta hai; har finding ke saath uska CVE, severity, CWE, kya yeh attacker ko code chalane deta hai (RCE), aur wo version jo fix karta hai, hota hai. `pacwiz vulns --fix` un versions ko project ke apne tools se install karta hai (project ke environment mein, aapke system mein nahi) aur phir se check karta hai jab tak kuch na bache. Jab koi bacha hota hai to non-zero exit hota hai, isliye CI is par gate kar sakta hai; model is ko vulns tool ke roop mein rakhta hai. Known ka matlab published: koi flaw jo kisi ne report nahi ki, wo kisi database mein nahi hota.
- **R package ko rOpenSci aur CRAN reviewers ki tarah review karein.** `pacwiz review` goodpractice chalata hai (R CMD check, test coverage line by line, complexity, lintr ke linters, spelling aur uska advice) aur, rOpenSci ke statistical software standards (`@srrstats` tags) ke andar ek package ke liye, srr check karta hai ke har standard address hua hai. Tools aur package ki dependencies pacwiz ke apne library mein jati hain, current versions, kabhi aapke nahi. Jab koi cheez fix karni hoti hai to non-zero exit hota hai, isliye CI is par gate kar sakta hai. Package ke apne tests aur examples chalaye jate hain, jaise aap: yeh aapke khud ke packages ke liye hai, isliye yeh model ka tool nahi jo call kiya ja sake.
- **Aapki dependencies ke licences ko check karein.** `pacwiz license` har dependency ka licence (Rust, npm, R, Python) padhta hai, batata hai kaun sa aapke licence ke saath match karta hai, kaun sa poore program ko GPL ke andar le jayega, kaun sa conflict karta hai, aur kaun se licences aap le sakte hain; `pacwiz license Apache-2.0 in GPL-2.0-only` ek sawaal ka jawab deta hai. Conflict par non-zero exit hota hai, isliye CI is par gate kar sakta hai. Yeh licence ke naam padhta hai, texts nahi: yeh sawaal dhoondta hai, yeh legal advice nahi hai.
- **Dusre agents ko bhi wahi tools safe tareeke se dein.** `pacwiz serve` pacwiz ke tools Claude Code, Codex, Cursor aur kisi bhi MCP client ko offer karta hai, same sandbox aur bahar se aane wale text par same checks ke saath. Ulta, `pacwiz mcp add rea` pacwiz ka model [REA](https://github.com/morluto/rea) ke reverse‑engineering tools, aur `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) ke 3D modelling deta hai; koi bhi MCP server isi tarah add kiya ja sakta hai.

## Zarooriyat

| | |
|---|---|
| **Nizaam** | Linux (x86_64, aarch64; glibc ya musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): pehle se bana hua. FreeBSD, OpenBSD aur NetBSD: installer ke zariye source se banaya gaya (CI teenon ko build aur test karta hai). |
| **Sandbox** | macOS (Seatbelt), Windows (AppContainer) ya Linux 5.13 aur baad (Landlock aur seccomp) par kuch bhi install karne ki zaroorat nahi. Linux par, bubblewrap bhi agar model code ko aapke `hosts` setting mein sites tak pohanchna ho, ya agar aapka kernel purana ho. Windows par, allowed sites tak pohanchne ke liye ek martaba loopback exemption chahiye, jo administrator ki darkhwast karta hai. |
| **Ek model** (sirf sawalat ke liye) | Ollama, aapke machine par ya kisi aur par; ya Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse ya OpenRouter ke liye API key; ya Claude Code. Package manager, `repos`, `name`, `license`, `vulns` aur `db` ko koi zaroorat nahi. |
| **Zabanein** (sirf jo aap istemal karte hain) | R 4.1+; Python 3.9+ (uv installs ko tez karta hai); Node.js 22.6+ (TypeScript 22.6 se native chalti hai); Go; Rust; Java (ek JDK, proxy agent ke liye); Ruby. `git` for `pacwiz repos`, `ssh` for `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, har ek ke saath pacwiz program `PATH` par. |
| **Source se banane** | Rust 1.88+ (`cargo`), aur `git` ya koi download tool. |

`pacwiz doctor` kehta hai ke usne aapke machine par kya paya.

## Nasb

macOS aur Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Curl nahi? Wget ke sath bhi yehi (busybox ka bhi kaam karta hai), aur installer phir wget se download karta hai:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

From `cmd`, ya jahan scripts pipe se nahi chal sakti (`curl.exe` Windows 10 aur baad mein aati hai):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Haath se, bilkul bhi download tool ke baghair:** apne system ke liye file [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) browser mein (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` etc) se lein, uske `.sha256` ke sath, ise check karein (`sha256sum pacwiz-linux-x86_64`, macOS par `shasum -a 256`, Windows par `Get-FileHash`), ise executable banayein (`chmod +x`) aur ise apne `PATH` par `pacwiz` ke roop mein rakhein. Har file ke paas ek Sigstore bundle (`.sigstore.json`) bhi hota hai `cosign verify-blob` ke liye.

**Source se** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux aur Omarchy: ek PKGBUILD [packaging/community/aur](../../packaging/community/aur) mein hai. CI ise build karta hai, install karta hai aur har tabdeeli par chalata hai.

**Installers kya karte hain.** Har ek aapke system ke liye build download karta hai aur install karne se pehle uska SHA-256 check karta hai:
- macOS aur Linux: `~/.local/bin` mein;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` mein, jo aapke PATH mein add hota hai.

Abhi tak koi release nahi hai, isliye woh main branch ka newest build lete hain.

**Sandbox ko kuch bhi install karne ki zaroorat nahi** macOS, Windows ya Linux 5.13 aur baad mein. Linux par, pacwiz kernel ke apne Landlock aur seccomp ka istemal karta hai. Bubblewrap bhi install karein (`apt install bubblewrap`, `dnf install bubblewrap` ya `pacman -S bubblewrap`) agar model code aapke `hosts` setting ke sites tak pohanchna chahiye, ya agar aapka kernel purana hai.

**Yeh jaanne ke liye ke pacwiz aapke machine par kya use kar sakta hai,** `pacwiz doctor` chalayein.

**Uninstall karne ke liye,** binary ko delete karein, aur uska folder bhi agar aap apne labs aur settings bhi hatana chahte hain:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Pehli release ke baad

Abhi tak kuch bhi publish nahi hua. Har release in tak jayegi, is repository ke release workflows se (`release.yml`, `publish.yml`, jo har channel ko pehle dry‑run karte hain):

| kahan | kya | aap kaise install karenge |
|---|---|---|
| GitHub Releases | har system ke liye program, SHA‑256, Sigstore signatures, SBOM aur SLSA provenance ke sath | upar diye gaye installers |
| Homebrew | program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | program aur Rust client | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python client | `pip install pacwiz` |
| npm | TypeScript client | `npm install pacwiz` |
| Go | Go client (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java client | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby client | `gem install pacwiz` |
| NuGet | .NET client | `dotnet add package Pacwiz` |
| r‑universe, then CRAN | R client | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi image | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org par repository |
| Scoop, winget | Windows (manifests `publish.yml` dwara banaye gaye hain aur release par bheje jate hain) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (package tayar ki ja rahi hai, noqtis ki tarah, T2 mirrors ke liye crimlab.dev aur noqtis.dev par) | `t2 install pacwiz` |

## Package manager (model ki zaroorat nahi)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** package managers ke apne update commands chalata hai, ek waqt mein ek. Jo managers ko root ki zaroorat hoti hai, woh aap ke liye print hotay hain taake aap chalayein, pacwiz kabhi bhi unko nahi chalata.

**`pacwiz repos`** har copy ke branches, worktrees, stashes aur staged, changed aur untracked files ko padhta hai. Yeh kabhi fetch nahi karta jab tak aap na poochain (`pacwiz repos sync --apply`).

### Wohi, model ke saath

Model ke paas bhi package manager ke tools hain: `find` (registries ko search karne ke liye), `install`, `updates` (kya outdated hai), `update` aur `repos`. Seedhe alfaaz mein poochain:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Where installs go.** Baghair `--here` ke, model installs question ke lab mein hoti hain, aur aapki apni libraries jaisa hain waisa hi rehti hain. `--here` ke saath, yeh installs un jagahon par hoti hain jahan packages aam tor par rehte hain, jaise `pacwiz add` karta hai.
- **What needs your yes.** Yeh sirf `--allow-update` ke saath updates lagata hai, ya phir jab aap haan kehte hain jab yeh poochta hai. Jo package maujood nahi hota usko rad kar diya jata hai, aur naya ya kam istemal hone wala package aapki haan mangta hai.

## Tahqiqi sawalat (model ki zaroorat)

Run `pacwiz setup` once. Yeh aap ke paas jo already hai usko dhoondta hai aur aap ko intikhab karne deta hai:

- **Ollama aap ke machine par.** Muft aur private: install [Ollama](https://ollama.com), phir `ollama pull qwen3.5:4b`.
- **Ollama kisi doosre machine par,** jaise ke koi server jo aap SSH ya Tailscale se pohanchte hain: `OLLAMA_HOST` ko us par set karein (`OLLAMA_HOST=myserver:11434`), ya phir port ko `ssh -N -L 11434:localhost:11434 myserver` ke zariye forward karein aur use aise istemal karein jaise wo local ho.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) ya OpenRouter ke liye ek API key** ya koi bhi OpenAI-compatible server. Provider ke naam par model ka naam rakhein, jaise ke `gemini:MODEL` Google ke naye models me se ek ke liye.
- **Claude Code**, agar ye install ho.

Agar aap Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ya Antigravity istemal karte hain, `pacwiz import` le aata hai:
- unke notes aap ke baare mein;
- unke MCP servers, jinme ek project ke liye rakhe gaye servers shamil hain, jo sirf us project ke andar hi start hote hain;
- unke API keys;
- unka model.

pacwiz ye pehli dafa jab aap ise kholte hain to offer karta hai, aur baad me koi naya cheez mention karta hai.

Phir poochain:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Ek sawal kya paida karta hai.** Har sawal ek lab mein chalti hai: ek folder jisme apni package library hoti hai. Ye code, output, har qadam aur uske baare mein liye gaye har faisle ko rakhta hai.

**Labs ke liye commands:**
- `pacwiz labs` unko list karta hai.
- `pacwiz replay LAB` ek lab ko dobara chalata hai aur batata hai kya badla.

**Intikhabat:**
- `--allow-install` model ko lab mein packages install karne deta hai.
- `--here` aap ka apna R ya Python, current folder, aur aap ki mamooli libraries istemal karta hai.

**Interactive screen mein,** model helpers (subtasks) start kar sakta hai jo ek saath chalti hain, aur aap `/bg` ke zariye background mein ek sawal bhej sakte hain. `/agents` sab kuch jo chal raha hai list karta hai; arrow keys aur Enter se ek khol sakte hain.

**Lambe sawalat.** Jab ek sawal ke bohat se qadam hote hain, pacwiz conversation ko model ke context window ke andar rakhta hai, jaise Hermes aur Claude Code karte hain. Window ke 75% par ye purane tool output ko trim karta hai, phir zaroorat par conversation ke darmiyan ko condense karta hai. Aap ka sawal aur aakhri qadam hamesha rakhe jate hain.

## Dusre agents se

pacwiz bhi ek MCP server hai, is liye dusre agents uske tools (packages ki talash, documentation parhna, sandboxed lab mein code chalana, updates dhoondna, repositories ka muqabla) istemal kar sakte hain:

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` 38 agents ko janta hai aur har ek apni MCP settings kahan rakhta hai, Linux, macOS aur Windows par: Claude Code aur Claude Desktop, Codex, Cursor, VS Code (aur ismein Copilot), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf aur Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio aur mazeed (list follows [REA](https://github.com/morluto/rea)'s catalogue). Jahan koi agent is ke liye apna khud ka command rakhta hai (`claude mcp add`, `codex mcp add`, `code --add-mcp`), to use istemal kiya jata hai; warna agent ki settings file mein pacwiz ke liye ek entry us file ke apne format mein daal di jati hai, baqi tamam settings ko barqarar rakhte hue aur purani file ki ek copy uske saath save ki jati hai (`FILE.pacwiz-backup`). Ek settings file jismein comments hain, usko waise hi rehne diya jata hai, aur pacwiz wo entry print karta hai jo haath se add karni hoti hai. `--dry-run` dikhata hai ke kya tabdeel hoga.

Jo command likha gaya hai wo pacwiz ka absolute path hota hai, kyunke dock ya menu se shuru hone wali app aapke shell ke `PATH` ko nahi dekh pati; `--use-path` seedha `pacwiz` likhta hai, ek aise pacwiz ke liye jo move karta hai (misal ke taur par version manager). Haath se ye hi cheez hoti hai:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**More connections:**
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

`clients/` mein Python, Go, TypeScript, Java, C++, Rust, Ruby aur .NET ke clients mojood hain. Har ek ka ek manual hai, jismein getting-started guide aur har call ke liye ek page hota hai: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## سلامتی

Ek model ghalat ho sakta hai, aur woh us matn se dhoka kha sakta hai jo woh padhta hai. pacwiz uske code ki karne ki salahiyat ko dono tarah se limit karta hai.

- **Sandbox.** Model ke likhe hue code operating system ke sandbox mein chalti hai:
  - macOS par Seatbelt, Windows par AppContainer, aur Linux par Landlock seccomp ke saath (bubblewrap jab code allowed sites tak pohanch sakta ho, ya kernel 5.13 se purana ho);
  - yeh sirf apne lab mein likh sakta hai;
  - yeh `~/.ssh`, cloud logins, browser profiles ya `keys.env` nahi padh sakta;
  - uska environment koi key, token ya password nahi rakhta.
- **Network.** Jab tak aap `hosts` setting mein sites list nahi karte, off rahegi.
- **API keys.** Jo key aap kisi site ke liye allow karte hain, woh sirf us site tak jaane ke raaste mein swap hoti hai, aur sirf un requests mein jo read karte hain. Code ek stand‑in dekhta hai.
- **Approvals.** Jo steps files delete karte hain, credentials read karte hain, naya ya kam istemal hone wala package install karte hain, ya doosre MCP server ke tools use karte hain, woh aapki haan ka intezar karte hain. Jo package mojood nahi hai, usko mana kar diya jata hai.
- **Text from outside.** Files, pages aur tool output ko hidden characters se saaf kiya jata hai aur injected orders ke liye check kiya jata hai. Jo bhi milta hai, woh aapko dikhaya jata hai aur model ke liye mark kiya jata hai.
- **Record.** Har lab ka `decisions.jsonl` record karta hai ke kya allow hua aur kya mana hua.
- **Checking your own setup.** `pacwiz audit` koi bhi setting jo khula chhor deti hai, aur ab tak defences ne kya roka hai, list karta hai.

[THREATS.md](../../THREATS.md) AI tool ke har known tareeke se nuqsan pohanchane ke baare mein jaata hai aur pacwiz iske baare mein kya karta hai. [SECURITY.md](../../SECURITY.md) batata hai ke masla report kaise karein.

## Tanzeemat

`pacwiz config` har setting ko uske environment variable aur default ke saath list karta hai. `pacwiz config set KEY VALUE` ek ko save karta hai.

| Setting | Yeh kya karta hai |
|---|---|
| `model` | kaun sa model istemal karna hai |
| `approvals` | `ask` (har qadam), `auto` (sirf risky qadam), `off` |
| `hosts` | sites jahan model code pohanch sakta hai, misaal ke taur par `pypi.org,cran.r-project.org` |
| `keyhosts` | kaun si key kaun se site par ja sakti hai (`NAME=host`; `NAME:write=host` isko likhne deti hai) |
| `ctx` | model ka context window, tokens mein |
| `steps` | sawal ke liye sab se zyada turns (default 25) |
| `max_tokens` | har sawal ke liye token limit; default tor par band |

Keys `keys.env` mein pacwiz ke folder mein rehte hain, sirf aap ke liye readable.

## Benchmarks aur imtihanat

- [BENCH.md](../../BENCH.md): raftaar, size aur install times, jo scripts mein `bench/` se maap liye gaye hain aur har push ke baad main mein update hote hain.  
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex aur Hermes ek hi model par ek hi sawalat ke jawab de rahe hain.  
- [bench/redteam](../../bench/redteam): data file mein chhupi barah injection attacks, jo ek haqeeqi model ke zariye chalaye jate hain.  
- `core/tests/breach.sh` har push par, Linux, macOS aur Windows par chalti hai. Yeh check karti hai ke code kya haasil kar sakta hai agar model ko dhoka diya jaye: files, credentials, keys, network.

## Makhzan

| Folder | Mauzoaat |
|---|---|
| `core/` | pacwiz program (Rust) |
| `r/`, `clients/` | R client aur dusri zubano ke clients |
| `bench/` | benchmarks |
| `.github/workflows/` | CI: Linux, macOS aur Windows x86 aur ARM par, FreeBSD, OpenBSD aur NetBSD, nau Linux distributions (Wolfi unmein se), fuzzing, CodeQL, sanitizers |

Documentation: https://pacwiz.crimlab.dev

## pacwiz ka hawala dena

GitHub ka "Cite this repository" button istemal karein, jo ke [CITATION.cff](../../CITATION.cff). Yeh pacwiz ka citation deta hai, aur agar aap unke natayij istemal karte hain to references ke neeche benchmarks ki list bhi deta hai.

## License

- **Software** 2026 ka copyright (c) Vansh Singh Ruhela (rootcoder007) ka hai aur aap ke pas koi bhi [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) ya the [MIT License](../../LICENSE-MIT), jo aap chahen (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`) ke tehat licensed hai. Contributions teenon licenses ke tehat liye jate hain.
- **Benchmark results aur data** (`BENCH.md` aur sawalat, data aur results jo `bench/accuracy/` aur `bench/redteam/` mein hain) ka license [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) ke tehat hai. Aap inhen dobara istemal kar sakte hain agar aap credit den "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" aur jo aap in se banate hain usay share karte hain. Dekhein [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` fileon ki poori list deta hai.
