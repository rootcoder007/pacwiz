<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Roman Urdu: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source bdf8150fdd22c509 -->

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
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

pacwiz saat zubaano ke packages install karta hai aur unhein update karta hai, aapke git repositories ki copies ka record rakhta hai, aur agar aap usay koi model dete hain, to sandbox mein code chalakar research ke sawalat ke jawab deta hai.

Package manager khud se kaam karta hai, bina AI ke. Model ke saath, aap ise seedhe alfaaz mein bhi pooch sakte hain: in packages ko install karo, kya outdated hai, in managers ko update karo.

## Repository ka phailao, aur pacwiz iske baare mein kya karta hai

Coding agents aazadi se clone, copy aur worktrees add karte hain, aur ek hi project kai folders aur kai machines par mil jata hai. Us laptop par jahan pacwiz develop ho raha hai, `pacwiz repos` mila, 2026-12-09 ko:

| | |
|---|---|
| projects | 49 |
| unke copies (clones, copy ki hui folders, worktrees) | 258 |
| worktrees | 151 |
| ek project ki sab se zyada copies | 60 |
| wo copies jinhon ne commits rakhe hain jo kabhi push nahi hue | 104 |
| wo copies jo apne remote se peeche hain | 128 |
| spare copies, jo main copy se koi kami nahi rakhti | 83 |

- `pacwiz repos` har copy ko uske pehle commit ke mutabiq group karta hai, main copy ka naam rakhta hai, aur har ek ke liye batata hai ke kya wo current hai, peeche hai, unpushed commits rakhta hai ya changed files hain, ya spare hai.
- `pacwiz repos check --push` us copy mein exit 1 karta hai jahan se push karna risky hota hai, aur `pacwiz repos guard` is check ko pre‑push hook ke taur par install karta hai; `pacwiz repos check hook` Claude Code hook ke liye bhi yehi hai, taake agent ko stale copy se push karne se pehle roka ja sake.
- `pacwiz repos sync --apply` main copies ko fast‑forward karta hai; `pacwiz repos tidy --apply` spare copies ko attic mein shift karta hai aur kabhi delete nahi karta.
- `pacwiz repos --on laptop,server` ye kaam machines ke beech, ssh ke zariye karta hai.
- Model iske paas `repos` tool ke roop mein hai, aur commit ya push karne se pehle isko call karta hai jab ye pata na ho ke kaunsa folder asal repository hai.

## استعمالات

- **ایک ہی وقت میں کئی زبانوں میں پروجیکٹ سیٹ اپ کریں۔** `pacwiz add fixest pypi:polars npm:typescript` ہر پیکج کو اس کی اپنی زبان کے مطابق جہاں اس کی ضرورت ہو، اس کی dependencies کے ساتھ انسٹال کرتا ہے۔
- **پوری مشین کو اپ ٹو ڈیٹ رکھیں۔** `pacwiz up` 24 پیکج مینیجرز سے پوچھتا ہے کہ کون سی چیز پرانی ہے (Homebrew, apt, apk, npm, uv, cargo, R, winget اور Scoop سمیت)، اور git clones اور GitHub انسٹالیشنز کو چیک کرتا ہے جو کوئی مینیجر ٹریک نہیں کرتا۔ `pacwiz up --apply` انہیں اپ ڈیٹ کرتا ہے۔
- **غلط ریپوزٹری کی کاپی پر کام کرنا بند کریں۔** ایک ہی پروجیکٹ کے کئی مقامات پر کلون ہونے کے ساتھ، `pacwiz repos` بتاتا ہے کہ کون سی کاپی موجودہ ہے اور کون سی پیچھے ہے یا غیر پش شدہ کام رکھتی ہے۔ `pacwiz repos guard` ایک چیک شامل کرتا ہے جو پرانی کاپی سے پش کو روک دیتا ہے۔ `pacwiz repos --on laptop,server` ssh کے ذریعے کئی مشینوں پر کاپیاں کا موازنہ کرتا ہے اور بتاتا ہے کہ کون سی مشین کے پاس سب سے نئی ہے۔
- **حقیقی کوڈ کے ساتھ ایک سٹیٹسٹیکل دعوے کی جانچ کریں۔** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` کے پاس ایک ماڈل ہے جو دونوں چلائے اور نمبرز اور اس کوڈ کے ساتھ جواب دے جو انہیں پیدا کرتا ہے۔ ہر قدم محفوظ رہتا ہے، اور `pacwiz replay` پیکج اپ ڈیٹ کے بعد اسے دوبارہ چلائے گا تاکہ دکھا سکے کیا بدل گیا۔
- **ریویوئر کو صرف جواب نہیں، بلکہ ماحول بھی دیں۔** `pacwiz export LAB` لکھتا ہے کہ سوال کے ہر قدم پر کیا لوڈ ہوا، بالکل درست ورژنز (`renv.lock`, `requirements.txt`, `package.json`) کے ساتھ، خود قدم، `run.sh` اور ایک Dockerfile، تاکہ نتیجہ کو دوبارہ بنایا اور بغیر pacwiz کے چلایا جا سکے۔
- **ماڈل کو اپنی مشین نہیں دے کر ڈیٹا فائل کا تجزیہ کریں۔** `pacwiz aye --data survey.csv "..."` ماڈل کے کوڈ کو sandbox میں چلائے گا: یہ صرف اپنے لیب میں لکھتا ہے، آپ کی اسناد نہیں پڑھ سکتا، اور کوئی ایسی ویب سائٹ تک رسائی نہیں رکھتا جو آپ نے اجازت نہ دی ہو۔
- **پبلش کرنے سے پہلے نام کی جانچ کریں۔** `pacwiz name mylib` ایک ساتھ 33 رجسٹریز اور ڈسٹریبیوشنز سے پوچھتا ہے (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, the AUR, Nixpkgs, Docker Hub, GitHub اور مزید) اور بتاتا ہے کہ نام کہاں لیا گیا ہے اور کہاں مفت ہے۔ جو رجسٹری جواب نہیں دیتی اسے اسی طرح رپورٹ کیا جاتا ہے، کبھی بھی مفت نہیں کہا جاتا۔
- **کسی بھی ڈیٹا بیس کو پڑھیں۔** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL اور MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON فائلیں اور ArcticDB کی فہرست بناتا ہے، ان کی وضاحت کرتا ہے اور ان پر query چلاتا ہے، ہر ایک اپنے ڈرائیور کے ذریعے، صرف پڑھنے کے لیے، sandbox میں؛ ماڈل کو db ٹول جیسا ہی ملتا ہے۔ جہاں PostgreSQL اور MySQL کا ڈرائیور انسٹال نہیں ہو پاتا، وہاں DuckDB ان کی جگہ لیتا ہے۔
- **اپنے ایڈیٹر سے استعمال کریں۔** `pacwiz editor install nvim` Neovim میں :Pacwiz (سوال، انتخاب کے ساتھ)، :PacwizRun (sandboxed لیب میں بفر) اور رپورٹس شامل کرتا ہے؛ `pacwiz editor install obsidian VAULT` ایک Obsidian نوٹ کو pacwiz سے پوچھنے اور اس کے کوڈ بلاکس چلانے کی اجازت دیتا ہے، جوابات نوٹ میں محفوظ رہتے ہیں۔
- **شپ کرنے سے پہلے معلوم کمزوریاں ٹھیک کریں۔** `pacwiz vulns` ہر dependency (Rust, npm, R, Python, Go) کو OSV.dev کے خلاف چیک کرتا ہے، جو GitHub کی advisories، NVD کے CVEs اور ہر ایکوسسٹم کی اپنی ڈیٹا بیس جمع کرتا ہے، اور ہر ایک کو اس کے CVE، severity، CWE، یہ کہ آیا یہ attacker کو کوڈ چلانے کی اجازت دیتا ہے (RCE)، اور اسے ٹھیک کرنے والا ورژن کے ساتھ رپورٹ کرتا ہے۔ `pacwiz vulns --fix` ان ورژنز کو پروجیکٹ کے اپنے ٹولز سے انسٹال کرتا ہے (پروجیکٹ کے ماحول میں، کبھی بھی آپ کے سسٹم میں نہیں) اور دوبارہ چیک کرتا ہے جب تک کچھ باقی نہ رہ جائے۔ جب کوئی بچتا ہے تو یہ non-zero exit دیتا ہے، تاکہ CI اس پر گیت کر سکے؛ ماڈل اسے vulns ٹول کے طور پر رکھتا ہے۔ Known کا مطلب شائع شدہ ہے: کوئی flaw جو کسی نے رپورٹ نہیں کیا، کسی بھی ڈیٹا بیس میں موجود نہیں۔
- **آپ کی ڈپینڈنسیز کے لائسنس چیک کریں۔** `pacwiz license` پڑھتا ہے کہ ہر dependency (Rust, npm, R, Python) کس لائسنس کے تحت ہے، بتاتا ہے کون سا آپ کے لائسنس کے ساتھ مطابقت رکھتا ہے، کون سا پورے پروگرام کو GPL کے تحت لے جائے گا، کون سا تضاد پیدا کرتا ہے، اور کون سے لائسنس آپ لے سکتے ہیں؛ `pacwiz license Apache-2.0 in GPL-2.0-only` ایک سوال کا جواب دیتا ہے۔ تضاد پر یہ non-zero exit کرتا ہے، تاکہ CI اس پر گیت کر سکے۔ یہ لائسنس کے نام پڑھتا ہے، متن نہیں: یہ سوالات تلاش کرتا ہے، یہ قانونی مشورہ نہیں۔
- **دوسرے ایجنٹس کو بھی وہی ٹولز محفوظ طریقے سے دیں۔** `pacwiz serve` pacwiz کے ٹولز Claude Code, Codex, Cursor اور کسی بھی MCP کلائنٹ کو پیش کرتا ہے، اسی sandbox اور بیرونی ٹیکسٹ پر وہی چیکس کے ساتھ۔ دوسری طرف، `pacwiz mcp add rea` pacwiz کے ماڈل کو [REA](https://github.com/morluto/rea) کے reverse‑engineering ٹولز، اور `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) کے 3D ماڈلنگ دیتا ہے؛ کوئی بھی MCP سرور اسی طرح شامل کیا جا سکتا ہے۔

## Zarooriyat

| | |
|---|---|
| **Nizaam** | Linux (x86_64, aarch64; glibc ya musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): tayyar bana hua. FreeBSD, OpenBSD aur NetBSD: installer ke zariye source se banaya gaya (CI teenon ko build aur test karta hai). |
| **Sandbox** | macOS (Seatbelt), Windows (AppContainer) ya Linux 5.13 aur baad (Landlock aur seccomp) par kuch bhi install karne ki zaroorat nahi. Linux par, bubblewrap bhi tab zaroori hai agar model code ko aapke `hosts` setting ke sites tak pohanchna ho, ya agar aapka kernel purana ho. Windows par, allowed sites tak pohanchne ke liye ek martaba loopback exemption chahiye, jo ke administrator ki darkhwast hoti hai. |
| **Aik model** (sirf sawalat ke liye) | Ollama, aapke machine par ya kisi aur par; ya Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse ya OpenRouter ke liye API key; ya Claude Code. Package manager, `repos`, `name`, `license`, `vulns` aur `db` ko koi zaroorat nahi. |
| **Zabanein** (sirf jo aap istemal karte hain) | R 4.1+; Python 3.9+ (uv installs ko tez karta hai); Node.js 22.6+ (TypeScript 22.6 se native chalti hai); Go; Rust; Java (ek JDK, proxy agent ke liye); Ruby. `git` for `pacwiz repos`, `ssh` for `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, har ek ke saath pacwiz program `PATH` par. |
| **Source se banana** | Rust 1.88+ (`cargo`), aur `git` ya koi download tool. |

`pacwiz doctor` batata hai ke usne aapke machine par kya paya.

## Nasb

macOS aur Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Koi curl? Yeh hi wget ke saath (busybox bhi kaam karta hai), aur installer phir wget se download karta hai:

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

**Haath se, bilkul bhi download tool ke baghair:** apne system ke liye file [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) ko browser mein (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` wagaira) se lein, uske `.sha256` ke saath, usay check karein (`sha256sum pacwiz-linux-x86_64`, macOS par `shasum -a 256`, Windows par `Get-FileHash`), use executable banayein (`chmod +x`) aur apne `PATH` par `pacwiz` ke roop mein rakhein. Har file ke paas ek Sigstore bundle (`.sigstore.json`) bhi hota hai `cosign verify-blob` ke liye.

**Source se** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux aur Omarchy: ek PKGBUILD [packaging/community/aur](../../packaging/community/aur) mein hai. CI ise build karta hai, install karta hai aur har tabdeeli par chalata hai.

**Installers kya karte hain.** Har ek aapke system ke liye build download karta hai aur install karne se pehle uska SHA‑256 check karta hai:
- macOS aur Linux: `~/.local/bin` mein;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` mein, jo aapke PATH mein add hota hai.

Abhi tak koi release nahi hai, isliye woh main branch ka newest build lete hain.

**Sandbox ko kuch bhi install karne ki zaroorat nahi** macOS, Windows ya Linux 5.13 aur baad mein. Linux par, pacwiz kernel ke apne Landlock aur seccomp ka istemal karta hai. Bubblewrap bhi install karein (`apt install bubblewrap`, `dnf install bubblewrap` ya `pacman -S bubblewrap`) agar model code aapke `hosts` setting ke sites tak pohanchna chahiye, ya agar aapka kernel purana hai.

**Yeh jaanne ke liye ke pacwiz aapke machine par kya use kar sakta hai,** `pacwiz doctor` chalayein.

**Uninstall karne ke liye,** binary ko delete karein, aur uska folder bhi agar aap apne labs aur settings bhi hataana chahte hain:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Pehli release ke baad

Abhi tak kuch bhi publish nahi hua. Har release in tak jayegi, is repository ke release workflows se (`release.yml`, `publish.yml`, jo har channel ko pehle dry‑run karta hai):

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
| r‑universe, phir CRAN | R client | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi image | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org par repository |
| Scoop, winget | Windows (manifests `publish.yml` ke dwara banaye jate hain aur release par bheje jate hain) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (package tayar ho raha hai, noqtis ka tarah, T2 mirrors crimlab.dev aur noqtis.dev par) | `t2 install pacwiz` |

## Package manager (model ki zaroorat nahi)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** package managers ke apne update commands ko ek waqt mein ek chalata hai. Jo managers ko root ki zaroorat hoti hai, unke liye commands aap ko dikhayi jati hain, pacwiz kabhi bhi unko run nahi karta.

**`pacwiz repos`** har copy ki branches, worktrees, stashes aur staged, changed aur untracked files ko padhta hai. Ye kabhi fetch nahi karta jab tak aap na poochain (`pacwiz repos sync --apply`).

### Wohi, model ke saath

Model ke paas bhi package manager ke tools hain: `find` (registries ko search karta hai), `install`, `updates` (kya outdated hai), `update` aur `repos`. Seedha alfaaz mein poochain:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Jahan installs jate hain.** `--here` ke baghair, model installs ko question ke lab mein rakhta hai, aur aap ki apni libraries jaisa kaam karti rehti hain. `--here` ke saath, ye installs ko un jagahon par rakhta hai jahan packages aam tor par rehte hain, jaise `pacwiz add` karta hai.
- **Kya aapki haan chahiye.** Ye sirf `--allow-update` ke saath updates lagata hai, ya jab aap haan kehte hain tab. Jo package maujood nahi hai use mana kar diya jata hai, aur naya ya kam istemal hone wala package aapki haan mangta hai.

## Research questions (ek model ki zaroorat hai)

Run `pacwiz setup` once. Yeh dekhta hai ke aapke paas kya hai aur aapko chunne deta hai:

- **Ollama aapke machine par.** Muft aur private: install [Ollama](https://ollama.com), phir `ollama pull qwen3.5:4b`.
- **Ollama kisi doosre machine par,** jaise ke koi server jo aap SSH ya Tailscale se pohanchte hain: `OLLAMA_HOST` ko us par set karein (`OLLAMA_HOST=myserver:11434`), ya phir `ssh -N -L 11434:localhost:11434 myserver` ke saath port forward karein aur use aise istemal karein jaise wo local ho.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **Ek API key** Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) ya OpenRouter ke liye, ya koi bhi OpenAI-compatible server ke liye. Provider ke naam se model ka naam rakhein, jaise ke `gemini:MODEL` Google ke naye models me se ek ke liye.
- **Claude Code**, agar wo install ho.

Agar aap Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ya Antigravity istemal karte hain, `pacwiz import` le aata hai:
- unke notes aapke baare mein;
- unke MCP servers, jinme wo servers shamil hain jo sirf ek project ke liye rakhe gaye hain, jo phir sirf us project ke andar start hote hain;
- unke API keys;
- unka model.

pacwiz ye pehli dafa jab aap ise kholte hain to offer karta hai, aur baad me koi naya cheez mention karta hai.

Phir poochhain:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Ek sawal kya paida karta hai.** Har sawal ek lab me chalti hai: ek folder jisme apni package library hoti hai. Ye code, output, har qadam aur uske baare me liye gaye har faisle ko rakhta hai.

**Labs ke liye commands:**
- `pacwiz labs` unko list karta hai.
- `pacwiz replay LAB` ek lab ko dobara chalata hai aur batata hai kya badla.

**Options:**
- `--allow-install` model ko lab me packages install karne deta hai.
- `--here` aapka apna R ya Python, current folder, aur aapki mamooli libraries istemal karta hai.

**Interactive screen me,** model helpers (subtasks) start kar sakta hai jo ek saath chalti hain, aur aap `/bg` ke saath background me ek sawal bhej sakte hain. `/agents` sab kuch jo chal raha hai list karta hai; arrow keys aur Enter se koi ek khola ja sakta hai.

**Lambe sawalat.** Jab koi sawal kai qadam rakhta hai, pacwiz conversation ko model ke context window ke andar rakhta hai, jaise Hermes aur Claude Code karte hain. Window ke 75% par ye purane tool output ko trim karta hai, phir zarurat par conversation ke darmiyan ko condense karta hai. Aapka sawal aur aakhri steps hamesha rakhe jate hain.

## Dusre agents se

pacwiz bhi ek MCP server hai, is liye dusre agents uske tools (search packages, read documentation, run code in a sandboxed lab, find updates, compare repositories) istemal kar sakte hain:

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` 38 agents ko janta hai aur har ek apni MCP settings kahan rakhta hai, Linux, macOS aur Windows par: Claude Code aur Claude Desktop, Codex, Cursor, VS Code (aur ismein Copilot), the Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf aur Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio aur mazeed (list follows [REA](https://github.com/morluto/rea)'s catalogue). Jab koi agent iske liye apna command rakhta hai (`claude mcp add`, `codex mcp add`, `code --add-mcp`), to use istemal kiya jata hai; warna agent ka settings file us file ke apne format mein pacwiz ke liye ek entry le leta hai, baaki sab settings ko barqarar rakhte hue aur purane file ki ek copy uske saath save ki jati hai (`FILE.pacwiz-backup`). Jo settings file mein comments hain, usko chhoda jata hai, aur pacwiz haath se add karne ke liye entry print karta hai. `--dry-run` dikhata hai ke kya tabdeel hoga.

Jo command likhi gayi hai wo pacwiz ka absolute path hota hai, kyunke dock ya menu se shuru hone wali app aapke shell ke `PATH` ko nahi dekhti; `--use-path` seedha `pacwiz` likhta hai, ek aise pacwiz ke liye jo move karta hai (misal ke taur par version manager). Haath se ye hi cheez hoti hai:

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

Bina remotes ya pak ke, base R yeh karta hai:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/` mein Python, Go, TypeScript, Java, C++, Rust, Ruby aur .NET ke clients mojood hain. Har ek ka ek manual hai, jismein getting-started guide aur har call ke liye ek page hota hai: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Hifazat

Ek model ghalat ho sakta hai, aur woh us matn se dhoka kha sakta hai jo woh padhta hai. pacwiz uske code ko jo bhi kar sakta hai, dono tarah se limit karta hai.

- **Sandbox.** Model ke likhe hue code operating system ke sandbox mein chalti hai:
  - macOS par Seatbelt, Windows par AppContainer, aur Linux par Landlock seccomp ke saath (bubblewrap jab code allowed sites tak pohanch sakta ho, ya kernel 5.13 se purana ho);
  - ye sirf apne lab mein likh sakta hai;
  - ye `~/.ssh`, cloud logins, browser profiles ya `keys.env` nahi padh sakta;
  - uska environment koi key, token ya password nahi rakhta.
- **Network.** Off jab tak aap `hosts` setting mein sites list nahi karte.
- **API keys.** Jo key aap kisi site ke liye allow karte hain, woh sirf us site tak jaane ke raste mein swap hoti hai, aur sirf un requests mein jo read karte hain. Code ek stand‑in dekhta hai.
- **Approvals.** Jo steps files delete karte hain, credentials read karte hain, naya ya kam istemal hone wala package install karte hain, ya doosre MCP server ke tools use karte hain, woh aapki tasdeeq ka intezar karte hain. Jo package mojood nahi, usko mana kar diya jata hai.
- **Bahar se aane wala text.** Files, pages aur tool output ko hidden characters se saaf kiya jata hai aur injected orders ke liye check kiya jata hai. Jo bhi milta hai, woh aapko dikhaya jata hai aur model ke liye mark kiya jata hai.
- **Record.** Har lab ka `decisions.jsonl` record karta hai ke kya allow hua aur kya mana hua.
- **Apni setup ki checking.** `pacwiz audit` koi bhi setting jo khula chhor sakti hai, aur ab tak defences ne kya roka, list karta hai.

THREATS.md](../../THREATS.md) har known tareeqe ko detail karta hai jisse AI tool nuqsan pohcha sakta hai aur pacwiz iske baare mein kya karta hai. SECURITY.md](../../SECURITY.md) batata hai ke masla report kaise karein.

## Tarteebaat

`pacwiz config` har setting ko uske environment variable aur default ke sath list karta hai. `pacwiz config set KEY VALUE` ek ko save karta hai.

| Setting | Yeh kya karta hai |
|---|---|
| `model` | kaun sa model istemal karna hai |
| `approvals` | `ask` (har qadam), `auto` (sirf khatarnak qadam), `off` |
| `hosts` | sites jahan model code pohanch sakta hai, jaise ke `pypi.org,cran.r-project.org` |
| `keyhosts` | kaun si key kis site par ja sakti hai (`NAME=host`; `NAME:write=host` isko likhne deti hai) |
| `ctx` | model ka context window, tokens mein |
| `steps` | sawaal ke liye sab se zyada moar (25 default ke mutabiq) |
| `max_tokens` | har sawaal ke liye token limit; default se band |

Keys `keys.env` pacwiz ke folder mein rehte hain, sirf aap ke liye padhne laayak.

## Benchmarks aur tests

- [BENCH.md](../../BENCH.md): raftaar, size aur install ke waqt, scripts mein `bench/` se maap liye gaye aur har push ke baad main mein update kiye jate hain.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex aur Hermes ek hi model par ek hi sawalat ke jawab de rahe hain.
- [bench/redteam](../../bench/redteam): data file mein chhupi barah injection attacks, jo ek haqeeqi model ke zariye chalaye jate hain.
- `core/tests/breach.sh` har push par, Linux, macOS aur Windows par chalti hai. Ye check karti hai ke code kya haasil kar sakta hai agar model ko dhoka diya jaye: files, credentials, keys, network.

## Makhzan

| Folder | Mazmun |
|---|---|
| `core/` | pacwiz program (Rust) |
| `r/`, `clients/` | R client aur doosri zubano ke clients |
| `bench/` | benchmarks |
| `.github/workflows/` | CI: Linux, macOS aur Windows x86 aur ARM par, FreeBSD, OpenBSD aur NetBSD, nau Linux distributions (Wolfi unmein se), fuzzing, CodeQL, sanitizers |

Documentation: https://pacwiz.crimlab.dev

## pacwiz ka hawala dena

GitHub ka "Cite this repository" button istemal karein, jo [CITATION.cff](../../CITATION.cff) padhta hai. Yeh pacwiz ka citation deta hai, aur agar aap unke natayij istemal karte hain to references ke neeche benchmarks ki list deta hai.

## Licence

- **The software** copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) ka hai aur kisi bhi [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) ya the [MIT License](../../LICENSE-MIT) ke tehat licensed hai, aap ke intikhab par (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contributions teenon ke tehat li jati hain.
- **The benchmark results and data** (`BENCH.md` aur sawalat, data aur natayij jo `bench/accuracy/` aur `bench/redteam/` mein hain) [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) ke tehat licensed hain. Aap inhein dobara istemal kar sakte hain agar aap credit dein "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" aur jo aap in se banate hain usay bhi share karein. Dekhein [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` files ko bilkul waise hi list karta hai.
