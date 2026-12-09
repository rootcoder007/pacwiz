<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Roman Urdu: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz packages ko install aur update karta hai saat zubano ke liye, aapke git repositories ki copies ka record rakhta hai, aur agar aap usay ek model dete hain, to sandbox mein code chalakar research questions ke jawab deta hai.

The package manager apne aap kaam karta hai, bina AI ke. Agar aapke paas model ho, to aap seedhe alfaaz mein bhi pooch sakte hain: install these packages, what is out of date, update these managers.

## Repository sprawl, aur pacwiz iska kya karta hai

Coding agents clone, copy aur worktrees azaadi se add karte hain, aur ek hi project kai folders aur kai machines par mil jata hai. Laptop par jahan pacwiz develop kiya gaya hai, `pacwiz repos` mila, 2026-12-09 ko:

| | |
|---|---|
| projects | 49 |
| unke copies (clones, copied folders, worktrees) | 258 |
| worktrees | 151 |
| ek project ki sab se zyada copies | 60 |
| wo copies jinmein commits hain jo kabhi push nahi hue | 104 |
| wo copies jo apne remote se peeche hain | 128 |
| spare copies, jismein wo cheez nahi hai jo main copy mein kami hai | 83 |

Jo kaam ek copy mein kiya jata hai jo peeche hai, push karne par GitHub par pehle se maujood kaam ko undo kar sakta hai; spare copy mein chhoda gaya kaam asani se kho jata hai. pacwiz isko haath mein rakhta hai:

- `pacwiz repos` har copy ko uske pehle commit ke mutabiq group karta hai, main copy ka naam rakhta hai, aur har ek ke liye batata hai ke wo current hai, peeche hai, unpushed commits ya changed files rakhta hai, ya spare hai.
- `pacwiz repos check --push` us copy mein exit 1 karta hai jahan se push karna risky hota hai, aur `pacwiz repos guard` is check ko pre‑push hook ke taur par install karta hai; `pacwiz repos check hook` Claude Code hook ke liye bhi yehi hai, taake agent ko stale copy se push karne se pehle roka ja sake.
- `pacwiz repos sync --apply` main copies ko fast‑forward karta hai; `pacwiz repos tidy --apply` spare copies ko attic mein shift karta hai aur kabhi delete nahi karta.
- `pacwiz repos --on laptop,server` yehi kaam machines ke beech, ssh ke zariye karta hai.
- Model iske paas `repos` tool ke roop mein hai, aur commit ya push karne se pehle isko call karta hai jab ye pata na ho ke kaunsa folder asal repository hai.

## Usages

- **Ek project ko aik saath kai zubano mein set up karein.** `pacwiz add fixest pypi:polars npm:typescript` har package ko uski apni zubaan ke mutabiq jahan expect hota hai, uske dependencies ke saath install karta hai.
- **Puri machine ko up‑to‑date rakhein.** `pacwiz up` 24 package managers se poochta hai ke kya outdated hai (Homebrew, apt, apk, npm, uv, cargo, R, winget aur Scoop waghera), aur git clones aur GitHub installs ko check karta hai jo koi manager track nahi karta. `pacwiz up --apply` unko update karta hai.
- **Repository ki galat copy mein kaam karna band karein.** Aik hi project kai jagahon clone hone par, `pacwiz repos` batata hai kaunsi copy current hai aur kaunsi peeche hai ya unpushed kaam rakhti hai. `pacwiz repos guard` ek check add karta hai jo stale copy se push karna rokta hai. `pacwiz repos --on laptop,server` ssh ke zariye kai machines par copies ka muqabla karta hai aur batata hai kaunsi machine ke paas sab se nayi copy hai.
- **Statistical claim ko real code ke saath check karein.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` model ko dono run karne aur numbers aur code ke saath jawab dene ke liye rakhta hai. Har step mehfooz rehta hai, aur `pacwiz replay` package update ke baad phir se chalata hai taake dikhaya ja sake kya badla.
- **Reviewer ko sirf answer nahi, environment bhi dein.** `pacwiz export LAB` likhta hai ke har step ka question kaise load hua, bilkul unhi versions (`renv.lock`, `requirements.txt`, `package.json`) par, steps khud, `run.sh` aur ek Dockerfile, taake natija bina pacwiz ke dobara build aur run kiya ja sake.
- **Model ko apni machine dene baghair data file ka analysis karein.** `pacwiz aye --data survey.csv "..."` model ka code sandbox mein chalata hai: sirf apne lab mein likhta hai, aapke credentials nahi padh sakta, aur koi website access nahi karta jo aap ne allow nahi ki.
- **Publish karne se pehle naam check karein.** `pacwiz name mylib` ek saath 33 registries aur distributions (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub aur mazeed) se poochta hai aur batata hai ke naam liya hua hai ya free. Jo registry jawab nahi deti, usko aise hi report kiya jata hai, kabhi free nahi.
- **Kisi bhi database ko read karein.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL, MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON files aur ArcticDB ko list, describe aur query karta hai, har ek apne driver ke through, read‑only, sandbox mein; model ko wahi milta hai jo db tool deta hai. DuckDB PostgreSQL aur MySQL ki jagah leta hai jab unke driver install nahi hote.
- **Apne editor se istemal karein.** `pacwiz editor install nvim` Neovim mein :Pacwiz (ask, selection ke saath), :PacwizRun (sandboxed lab ka buffer) aur reports add karta hai; `pacwiz editor install obsidian VAULT` Obsidian note ko pacwiz se poochne aur uske code blocks chalane ki ijazat deta hai, jawab note mein mehfooz rehte hain.
- **Ship karne se pehle known vulnerabilities ko fix karein.** `pacwiz vulns` har dependency (Rust, npm, R, Python, Go) ko OSV.dev ke against check karta hai, jo GitHub advisories, NVD ke CVEs aur har ecosystem ka apna database jama karta hai, aur har ek ko uske CVE, severity, CWE, kya attacker ko code chalane (RCE) ki ijazat deta hai, aur kaun si version usko fix karti hai, ke saath report karta hai. `pacwiz vulns --fix` un versions ko project ke apne tools se install karta hai (project ke environment mein, kabhi aapke system mein nahi) aur phir se check karta hai jab tak kuch na bache. Jab koi bacha hota hai to non‑zero exit hota hai, is liye CI is par gate kar sakta hai; model ke paas ye vulns tool ke roop mein hota hai. Known ka matlab published: jo flaw koi report nahi karta, wo kisi bhi database mein nahi hota.
- **Apni depend karne wali licences ko check karein.** `pacwiz license` har dependency ke licence (Rust, npm, R, Python) ko padhta hai, batata hai kaun si aapke licence ke saath compatible hai, kaun si poore program ko GPL ke neeche le jayegi, kaun si conflict hai, aur kaun si licences aap le sakte hain; `pacwiz license Apache-2.0 in GPL-2.0-only` ek sawal ka jawab deta hai. Conflict par non‑zero exit hota hai, is liye CI is par gate kar sakta hai. Ye licence ke naam padhta hai, texts nahi: sawalat dhoondta hai, legal advice nahi hai.
- **Dusre agents ko bhi wahi tools safely dein.** `pacwiz serve` pacwiz ke tools Claude Code, Codex, Cursor aur kisi bhi MCP client ko offer karta hai, wahi sandbox aur wahi external text checks ke saath.

## Nasb

macOS aur Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux aur Omarchy: aik PKGBUILD [packaging/community/aur](../../packaging/community/aur) mein mojood hai. CI isay build karta hai, install karta hai aur har tabdeeli par chalata hai, aur ye pehli release ke sath AUR mein jata hai (`yay -S pacwiz` phir).

**Installers kya karte hain.** Har ek aapke system ke liye build download karta hai aur install karne se pehle uska SHA-256 check karta hai:
- macOS aur Linux: `~/.local/bin` mein;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` mein, jo aapke PATH mein add hota hai.

Abhi tak koi release nahi hai, is liye wo main branch ka sab se naya build lete hain.

**Sandbox ko kuch bhi install karne ki zaroorat nahi** macOS, Windows ya Linux 5.13 aur uske baad ke versions par. Linux par, pacwiz kernel ka apna Landlock aur seccomp istemal karta hai. Bubblewrap bhi install karein (`apt install bubblewrap`, `dnf install bubblewrap` ya `pacman -S bubblewrap`) agar model code aapke `hosts` setting ke sites tak pohanchna chahiye, ya agar aapka kernel purana ho.

**Check karne ke liye ke pacwiz aapke machine par kya use kar sakta hai,** `pacwiz doctor` chalayein.

**Uninstall karne ke liye,** binary ko delete karein, aur uska folder bhi agar aap apne labs aur settings bhi hatana chahte hain:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Package manager (model ki zaroorat nahi)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** package managers ke apne update commands chalata hai, ek waqt mein ek. Jo managers ko root ki zaroorat hoti hai, woh aap ke liye print hoti hain taake aap chalayein, pacwiz kabhi bhi nahi chalata.

**`pacwiz repos`** har copy ke branches, worktrees, stashes aur staged, changed aur untracked files ko padhta hai. Yeh kabhi fetch nahi karta jab tak aap na poochain (`pacwiz repos sync --apply`).

### Yeh hi, model ke sath

Model ke paas bhi package manager ke tools hain: `find` (registries ko search karne ke liye), `install`, `updates` (kya outdated hai), `update` aur `repos`. Seedhe alfaaz mein poochain:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Where installs go.** Baghair `--here` ke, model installs question ke lab mein hoti hain, aur aap ki apni libraries jaisa hai waisa hi rehti hain. `--here` ke sath, yeh installs un jagahon par hoti hain jahan packages aam tor par rehte hain, jaise `pacwiz add` karta hai.
- **What needs your yes.** Yeh sirf `--allow-update` ke sath updates apply karta hai, ya phir jab aap haan kehte hain jab yeh poochta hai. Jo package mojood nahi hota usay rad kar diya jata hai, aur naya ya kam istemal hone wala package aap ki haan mangta hai.

## Tahqiqi sawalat (model ki zaroorat)

Run `pacwiz setup` ko aik dafa chalain. Yeh dekhta hai ke aap ke paas kya hai aur aap ko intikhab karne deta hai:

- **Ollama aap ke machine par.** Muft aur khaas: install [Ollama](https://ollama.com), phir `ollama pull qwen3.5:4b`.
- **Ollama kisi doosri machine par,** jaise ke koi server jo aap SSH ya Tailscale se pohanchte hain: `OLLAMA_HOST` ko us par set karein (`OLLAMA_HOST=myserver:11434`), ya phir `ssh -N -L 11434:localhost:11434 myserver` ke zariye port forward karein aur use aise istemal karein jaise woh local ho.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **Ek API key** Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) ya OpenRouter ke liye, ya koi bhi OpenAI‑compatible server ke liye. Provider ke naam par model ka naam rakhein, jaise ke `gemini:MODEL` Google ke naye models me se ek ke liye.
- **Claude Code**, agar yeh install ho.

Agar aap Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ya Antigravity istemal karte hain, `pacwiz import` le aata hai:
- unke notes aap ke baare mein;
- unke MCP servers, jis me ek project ke liye rakhe gaye servers shamil hain, jo sirf us project ke andar hi start hote hain;
- unke API keys;
- unka model.

pacwiz yeh pehli dafa jab aap ise kholte hain to offer karta hai, aur baad me koi naya cheez mention karta hai.

Phir poochain:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Ek sawal kya paida karta hai.** Har sawal ek lab me chalti hai: ek folder jisme apni package library hoti hai. Yeh code, output, har qadam aur uske baare me liye gaye har faisle ko rakhta hai.

**Labs ke liye commands:**
- `pacwiz labs` unko list karta hai.
- `pacwiz replay LAB` lab ko dobara chalata hai aur batata hai kya tabdeeli aayi.

**Intikhabat:**
- `--allow-install` model ko lab me packages install karne deta hai.
- `--here` aap ke apne R ya Python, maujooda folder, aur aap ki mamooli libraries ka istemal karta hai.

**Interactive screen me,** model helpers (subtasks) start kar sakta hai jo ek saath chalti hain, aur aap `/bg` ke zariye background me ek sawal bhej sakte hain. `/agents` sab kuch jo chal raha hai list karta hai; arrow keys aur Enter se ek khol sakte hain.

**Lambe sawalat.** Jab koi sawal kai qadam rakhta hai, pacwiz conversation ko model ke context window ke andar rakhta hai, jaise Hermes aur Claude Code karte hain. Window ke 75% par yeh purane tool output ko trim karta hai, phir zarurat par conversation ke darmiyan ko condense karta hai. Aap ka sawal aur aakhri qadam hamesha rakhe jate hain.

## Dusre agents se

pacwiz bhi ek MCP server hai, is liye dusre agents uske tools istemal kar sakte hain (search packages, read documentation, run code in a sandboxed lab, find updates, compare repositories):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Zyada connections:**
- `pacwiz call TOOL JSON` ek tool chalata hai aur natija print karta hai.
- `pacwiz bridge` aapke machine par Claude Managed Agents session ke tools chalata hai.

## R se

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

`clients/` mein Python, Go, TypeScript, Java, C++ aur Rust ke clients mojood hain. Har ek ka manual hai, jismein ek getting-started guide aur har call ke liye ek page hai: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Hifazat

- **Sandbox.** Model ke likhe hue code operating system ke sandbox mein chalti hai:
  - macOS par Seatbelt, Windows par AppContainer, aur Linux par seccomp ke saath Landlock (bubblewrap jab code allowed sites tak pohanch sakta ho, ya kernel 5.13 se purana ho);
  - ye sirf apne lab mein likh sakta hai;
  - ye `~/.ssh`, cloud logins, browser profiles ya `keys.env` nahi padh sakta;
  - uske environment mein koi key, token ya password nahi hota.
- **Network.** Off jab tak aap `hosts` setting mein sites list nahi karte.
- **API keys.** Jo key aap kisi site ke liye allow karte hain, woh sirf us site tak jaane ke raaste mein swap hoti hai, aur sirf un requests mein jo read karte hain. Code ek stand‑in dekhta hai.
- **Approvals.** Wo steps jo files delete karte hain, credentials read karte hain, naya ya kam istemal hone wala package install karte hain, ya kisi dusre MCP server ke tools use karte hain, aapki haan ka intezar karte hain. Jo package mojood nahi hota, usko mana kar diya jata hai.
- **Text from outside.** Files, pages aur tool output ko hidden characters se saaf kiya jata hai aur injected orders ke liye check kiya jata hai. Jo bhi milta hai, aapko dikhaya jata hai aur model ke liye mark kiya jata hai.
- **Record.** Har lab ka `decisions.jsonl` record karta hai ke kya allow hua aur kya mana hua.
- **Apni setup ki checking.** `pacwiz audit` koi bhi setting jo khuli jagah chhor deti hai, aur ab tak defences ne kya roka hai, list karta hai.

[THREATS.md](../../THREATS.md) AI tool ke har maloom tareeqe se nuqsan pohanchane ke tareeqe aur pacwiz kya karta hai, is par jaata hai. [SECURITY.md](../../SECURITY.md) batata hai ke masla report kaise karein.

## Settings

`pacwiz config` har setting ko uske environment variable aur default ke sath list karta hai. `pacwiz config set KEY VALUE` aik ko save karta hai.

| Setting | Yeh kya karta hai |
|---|---|
| `model` | kaun sa model istemal karna hai |
| `approvals` | `ask` (har qadam), `auto` (sirf risky qadam), `off` |
| `hosts` | sites jahan model code pohanch sakta hai, jaise ke `pypi.org,cran.r-project.org` |
| `keyhosts` | kaun si key kis site par ja sakti hai (`NAME=host`; `NAME:write=host` ise likhne deti hai) |
| `ctx` | model ka context window, tokens mein |
| `steps` | sawal ke liye sab se zyada turns (default 25) |
| `max_tokens` | har sawal ke liye token limit; default tor par band |

Keys `keys.env` mein pacwiz ke folder mein rehte hain, sirf aap ke liye readable.

## Benchmarks aur tests

- [BENCH.md](../../BENCH.md): speed, size aur install times, jo scripts mein `bench/` se measure kiye gaye hain aur har push ke baad main mein update hotay hain.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex aur Hermes ek hi model par same sawalat ke jawab de rahe hain.
- [bench/redteam](../../bench/redteam): barah injection attacks jo ek data file mein chhupe hue hain, real model ke zariye chalaye jate hain.
- `core/tests/breach.sh` har push par chalti hai, Linux, macOS aur Windows par. Yeh check karti hai ke code kya hasil kar sakta hai agar model ko dhoka diya jaye: files, credentials, keys, network.

## Makhzan

| Folder | Mazmun |
|---|---|
| `core/` | pacwiz program (Rust) |
| `r/`, `clients/` | R client aur doosri zubano ke clients |
| `bench/` | benchmarks |
| `.github/workflows/` | CI: Linux, macOS aur Windows x86 aur ARM par, FreeBSD, OpenBSD aur NetBSD, nau Linux distributions (Wolfi shamil), fuzzing, CodeQL, sanitizers |

Documentation: https://pacwiz.crimlab.dev

## pacwiz ka hawala dena

GitHub ka "Cite this repository" button istemal karein, jo [CITATION.cff](../../CITATION.cff). Yeh pacwiz ka citation deta hai, aur agar aap unke natayij istemal karte hain to references ke neeche benchmarks ki list deta hai.

## License

- **The software** ka copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) hai aur licensed hai kisi bhi [Apache License 2.0](../../LICENSE-APACHE), [BSD 3-Clause License](../../LICENSE-BSD) ya [MIT License](../../LICENSE-MIT), aap ke intikhab par (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contributions teenon ke tehat liye jate hain.
- **The benchmark results and data** (`BENCH.md` aur questions, data aur results `bench/accuracy/` aur `bench/redteam/` mein) licensed hai [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) ke tehat. Aap inhein dobara istemal kar sakte hain agar aap credit dein "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" aur jo aap in se banate hain usay bhi share karein. Dekhein [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` files ko bilkul waise hi list karta hai.
