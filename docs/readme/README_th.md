<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · **ไทย** · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> ไทย: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 386b294d374bebe5 -->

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

pacwiz ติดตั้งและอัปเดตแพ็กเกจสำหรับเจ็ดภาษา, ติดตามสำเนาของที่เก็บ git ของคุณ, และหากคุณให้โมเดลกับมัน, จะตอบคำถามการวิจัยโดยการรันโค้ดใน sandbox.

ตัวจัดการแพ็กเกจทำงานได้ด้วยตนเอง, โดยไม่มี AI. หากมีโมเดล, คุณก็สามารถสั่งให้ทำด้วยคำพูดธรรมดาได้: ติดตั้งแพ็กเกจเหล่านี้, สิ่งที่ล้าสมัยคืออะไร, อัปเดตผู้จัดการเหล่านี้.

## Repository sprawl, and what pacwiz does about it

Coding agents clone, copy and add worktrees freely, and the same project ends up in many folders and on several machines. On the machine pacwiz is developed on, `pacwiz repos` found, on 2026-12-09:

| | |
|---|---|
| โครงการ | 49 |
| สำเนาของพวกมัน (คลอน, โฟลเดอร์ที่คัดลอก, worktree) | 258 |
| worktree | 151 |
| จำนวนสำเนาสูงสุดของโครงการหนึ่ง | 60 |
| สำเนาที่มีคอมมิทที่ไม่เคยถูกผลัก | 104 |
| สำเนาที่ล้าหลังจากรีโมท | 128 |
| สำเนาสำรอง, ที่ไม่มีสิ่งใดที่สำเนาหลักขาด | 83 |

Work done in a copy that is behind can undo, on push, work already on GitHub; work left in a spare copy is easy to lose. pacwiz keeps this in hand:

- `pacwiz repos` จัดกลุ่มทุกสำเนาตามคอมมิทแรก, ตั้งชื่อสำเนาหลัก, และบอกสำหรับแต่ละสำเนาว่าเป็นเวอร์ชันปัจจุบัน, ล้าหลัง, มีคอมมิทที่ยังไม่ผลักหรือไฟล์ที่เปลี่ยนแปลง, หรือเป็นสำเนาสำรอง.
- `pacwiz repos check --push` คืนค่าออก 1 ในสำเนาที่เสี่ยงต่อการผลัก, และ `pacwiz repos guard` ติดตั้งการตรวจสอบนั้นเป็น pre‑push hook; `pacwiz repos check hook` ทำเช่นเดียวกันสำหรับ Claude Code hook, ทำให้เอเจนต์หยุดก่อนที่จะผลักจากสำเนาที่ล้าสมัย.
- `pacwiz repos sync --apply` ทำ fast‑forward ให้สำเนาหลัก; `pacwiz repos tidy --apply` ย้ายสำเนาสำรองไปยังห้องเก็บของและไม่ลบเลย.
- `pacwiz repos --on machine1,machine2` ทำเช่นเดียวกันข้ามเครื่อง, ผ่าน ssh.
- โมเดลมีมันเป็นเครื่องมือ `repos`, และเรียกใช้ก่อนทำคอมมิทหรือผลักเมื่อไม่แน่ใจว่าโฟลเดอร์ใดเป็นรีโพซิทอรีจริง.

## Usages

- **Set up a project in several languages at once.** `pacwiz add fixest pypi:polars npm:typescript` installs each package where its own language expects it, with its dependencies. A package already there but older than its newest release (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) is brought up to it, and pacwiz says so, instead of the old copy being kept because something is installed. Their dependencies that have a newer release (R and Python) are listed and offered too; `pacwiz add --deps` updates them without asking.
- **Keep a whole machine up to date.** `pacwiz up` asks the 24 package managers it knows what is out of date (Homebrew, apt, apk, npm, uv, cargo, R, winget and Scoop among them), and checks the git clones and GitHub installs that no manager tracks. `pacwiz up --apply` updates them.
- **Stop working in the wrong copy of a repository.** With the same project cloned in several places, `pacwiz repos` says which copy is current and which are behind or hold unpushed work. `pacwiz repos guard` adds a check that stops a push from a stale copy. `pacwiz repos --on machine1,machine2` compares the copies on several machines over ssh and says which machine has the newest.
- **Check a statistical claim with real code.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` has a model run both and answer with the numbers and the code that produced them. Every step is kept, and `pacwiz replay` runs it again after a package update to show what changed.
- **Hand a reviewer the environment, not just the answer.** `pacwiz export LAB` writes what every step of a question loaded, at the exact versions (`renv.lock`, `requirements.txt`, `package.json`), the steps themselves, `run.sh` and a Dockerfile, so the result can be rebuilt and rerun without pacwiz.
- **Analyse a data file without handing your machine to a model.** `pacwiz aye --data survey.csv "..."` runs the model's code in a sandbox: it writes only to its lab, cannot read your credentials, and reaches no website you have not allowed.
- **Check a name before you publish.** `pacwiz name mylib` asks 33 registries and distributions at once (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, the AUR, Nixpkgs, Docker Hub, GitHub and more) and says where the name is taken and where it is free. A registry that does not answer is reported as such, never as free.
- **Read any database.** `pacwiz db TARGET` lists, describes and queries SQLite, PostgreSQL, MySQL and MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON files and ArcticDB, each through its own driver, read-only, in the sandbox; the model gets the same as the db tool. DuckDB stands in for PostgreSQL and MySQL where their driver will not install.
- **Use it from your editor.** `pacwiz editor install nvim` adds :Pacwiz (ask, with the selection), :PacwizRun (the buffer in a sandboxed lab) and the reports to Neovim; `pacwiz editor install obsidian VAULT` lets an Obsidian note ask pacwiz and run its code blocks, the answers kept in the note.
- **Fix known vulnerabilities before you ship.** `pacwiz vulns` checks every dependency (Rust, npm, R, Python, Ruby, .NET, Go) against OSV.dev: what the lockfiles pin, in the folder and every folder below it (Cargo.lock, package-lock.json, requirements files, Gemfile.lock, packages.lock.json, go.sum, renv.lock), never what this machine happens to have installed. OSV.dev gathers GitHub's advisories, the NVD's CVEs and each ecosystem's own database; each finding comes with its CVE, severity, CWE, whether it lets an attacker run code (RCE), and the version that fixes it. `pacwiz vulns --fix` installs those versions with the project's own tools (into the project's environment, never your system's) and checks again until nothing is left. It exits non-zero while one is left, so CI can gate on it; the model has it as the vulns tool. `pacwiz vulns --code` reads your own code instead, with Semgrep's security rules for nine languages and pacwiz's rules for R, Python and Go code that wraps a C crypto library (unchecked key and buffer lengths, the flaw found in rmorie); Semgrep reads the code and runs none of it, and pacwiz installs it into its own folder from a hash-locked list. Known means published: a flaw nobody has reported is not in any database.
- **Review an R package as rOpenSci and CRAN reviewers do.** `pacwiz review` runs goodpractice (R CMD check, test coverage line by line, complexity, lintr's linters, spelling and its advice) and, for a package under rOpenSci's statistical software standards (`@srrstats` tags), srr's check that every standard is addressed. The tools and the package's dependencies go into pacwiz's own library, current versions, never into yours. It exits non-zero while something is to be fixed, so CI can gate on it. The package's own tests and examples run, as you: it is for your own packages, so it is not a tool the model can call.
- **Check the licences you depend on.** `pacwiz license` reads what every dependency is under (Rust, npm, R, Python), says which go with your licence, which would pull the whole program under the GPL, which conflict, and which licences you could take; `pacwiz license Apache-2.0 in GPL-2.0-only` answers one question. It exits non-zero on a conflict, so CI can gate on it. It reads licence names, not texts: it finds the questions, it is not legal advice.
- **Give other agents the same tools, safely.** `pacwiz serve` offers pacwiz's tools to Claude Code, Codex, Cursor and any MCP client, with the same sandbox and the same checks on text from outside. The other way round, `pacwiz mcp add rea` gives pacwiz's model [REA](https://github.com/morluto/rea)'s reverse-engineering tools, and `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; any MCP server can be added the same way.

## ข้อกำหนด

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc หรือ musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): พร้อมใช้งานที่สร้างแล้ว. FreeBSD, OpenBSD และ NetBSD: สร้างจากซอร์สโดยตัวติดตั้ง (CI สร้างและทดสอบทั้งสาม). |
| **Sandbox** | ไม่มีอะไรต้องติดตั้งบน macOS (Seatbelt), Windows (AppContainer) หรือ Linux 5.13 ขึ้นไป (Landlock และ seccomp). บน Linux, bubblewrap ก็ต้องการหากโค้ดโมเดลต้องเข้าถึงไซต์ในการตั้งค่า `hosts` ของคุณ, หรือหากเคอร์เนลของคุณเก่ากว่า. บน Windows, การเข้าถึงไซต์ที่อนุญาตต้องการการยกเว้น loopback ครั้งเดียว, ซึ่งต้องผู้ดูแลระบบ. |
| **A model** (only for questions) | Ollama, บนเครื่องของคุณหรือเครื่องอื่น; หรือคีย์ API สำหรับ Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo แบบเปิดของ Amazon) หรือ OpenRouter; หรือ Claude Code. ตัวจัดการแพ็กเกจ, `repos`, `name`, `license`, `vulns` และ `db` ไม่ต้องการอะไร. |
| **Languages** (only those you use) | R 4.1+; Python 3.9+ (uv ทำให้การติดตั้งเร็วขึ้น); Node.js 22.6+ (TypeScript ทำงานแบบเนทีฟตั้งแต่ 22.6); Go; Rust; Java (JDK, สำหรับเอเจนต์พร็อกซี); Ruby. `git` สำหรับ `pacwiz repos`, `ssh` สำหรับ `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, แต่ละตัวมีโปรแกรม pacwiz บน `PATH`. |
| **Building from source** | Rust 1.88+ (`cargo`), และ `git` หรือเครื่องมือดาวน์โหลด. |

`pacwiz doctor` บอกว่าเจออะไรบนเครื่องของคุณ.

## ติดตั้ง

macOS และ Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

ไม่มี curl? ทำเช่นเดียวกันกับ wget (busybox ก็ใช้ได้เช่นกัน) และตัวติดตั้งจะดาวน์โหลดด้วย wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

จาก `cmd`, หรือในกรณีที่สคริปต์อาจไม่ทำงานจาก pipe (`curl.exe` มาพร้อมกับ Windows 10 และรุ่นต่อไป):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**ด้วยตนเอง, โดยไม่ใช้เครื่องมือดาวน์โหลดเลย:** เอาไฟล์สำหรับระบบของคุณจาก [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) ในเบราว์เซอร์ (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` เป็นต้น), พร้อมกับ `.sha256` ของมัน, ตรวจสอบ (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` บน macOS, `Get-FileHash` บน Windows), ทำให้เป็นไฟล์ที่สามารถเรียกใช้ได้ (`chmod +x`) และวางไว้ใน `PATH` ของคุณเป็น `pacwiz`. แต่ละไฟล์ยังมีชุด Sigstore (`.sigstore.json`) สำหรับ `cosign verify-blob`.

**จากซอร์ส** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux และ Omarchy: PKGBUILD อยู่ใน [packaging/community/aur](../../packaging/community/aur). CI จะสร้างมัน, ติดตั้งและรันบนทุกการเปลี่ยนแปลง.

**สิ่งที่ตัวติดตั้งทำ** แต่ละตัวจะดาวน์โหลดบิลด์สำหรับระบบของคุณและตรวจสอบ SHA-256 ก่อนติดตั้งมัน:
- macOS และ Linux: ไปยัง `~/.local/bin`;
- Windows: ไปยัง `%LOCALAPPDATA%\pacwiz\bin`, ซึ่งจะเพิ่มลงใน PATH ของคุณ.

ยังไม่มีการปล่อยเวอร์ชัน, ดังนั้นพวกเขาจึงใช้บิลด์ล่าสุดของสาขาหลัก.

**Sandbox ไม่ต้องการการติดตั้งใด ๆ** บน macOS, Windows หรือ Linux 5.13 ขึ้นไป. บน Linux, pacwiz ใช้ Landlock และ seccomp ของเคอร์เนลเอง. ติดตั้ง bubblewrap ด้วย (`apt install bubblewrap`, `dnf install bubblewrap` หรือ `pacman -S bubblewrap`) หากโค้ดโมเดลต้องเข้าถึงไซต์ในการตั้งค่า `hosts` ของคุณ, หรือหากเคอร์เนลของคุณเก่ากว่า.

**เพื่อตรวจสอบว่า pacwiz สามารถใช้อะไรบนเครื่องของคุณ,** ให้รัน `pacwiz doctor`.

**เพื่อลบการติดตั้ง,** ลบไฟล์ไบนารีและโฟลเดอร์ของมันหากคุณต้องการลบห้องทดลองและการตั้งค่าของคุณด้วย:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## หลังจากการปล่อยครั้งแรก

ยังไม่มีอะไรถูกเผยแพร่เลย แต่ละการปล่อยจะไปยังที่เหล่านี้ จาก workflow การปล่อยใน repository นี้ (`release.yml`, `publish.yml`, ซึ่งทำการ dry-run ทุกช่องก่อนนั้น):

| where | what | how you will install |
|---|---|---|
| GitHub Releases | โปรแกรมสำหรับทุกระบบ พร้อม SHA-256, ลายเซ็น Sigstore, SBOM และ provenance ของ SLSA | ตัวติดตั้งข้างต้น |
| Homebrew | โปรแกรม (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | โปรแกรมและไคลเอนต์ Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | ไคลเอนต์ Python | `pip install pacwiz` |
| npm | ไคลเอนต์ TypeScript | `npm install pacwiz` |
| Go | ไคลเอนต์ Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | ไคลเอนต์ Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | ไคลเอนต์ Ruby | `gem install pacwiz` |
| NuGet | ไคลเอนต์ .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | ไคลเอนต์ R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | ภาพ Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | ที่เก็บข้อมูลบน build.opensuse.org |
| Scoop, winget | Windows (manifest ถูกสร้างโดย `publish.yml` และส่งเมื่อปล่อย) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (แพ็กเกจกำลังเตรียมอยู่ เช่นเดียวกับของ noqtis, สำหรับมิเรอร์ T2 ที่ crimlab.dev และ noqtis.dev) | `t2 install pacwiz` |

## ตัวจัดการแพคเกจ (ไม่ต้องใช้โมเดล)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** ทำการรันคำสั่งอัปเดตของตัวจัดการแพคเกจเอง ทีละคำสั่ง ตัวจัดการที่ต้องการสิทธิ์ root จะถูกพิมพ์ให้คุณรัน ไม่เคยรันโดย pacwiz.

**`pacwiz repos`** อ่านสาขา, worktree, stash และไฟล์ที่ staged, เปลี่ยนแปลงและไม่ได้ติดตามของแต่ละสำเนา มันจะไม่ดึงข้อมูลหากคุณไม่ได้ขอ (`pacwiz repos sync --apply`).

### เหมือนกัน แต่มีโมเดล

โมเดลก็มีเครื่องมือของตัวจัดการแพคเกจเช่นกัน: `find` (ค้นหาจาก registry), `install`, `updates` (สิ่งที่ล้าสมัย), `update` และ `repos`. ถามด้วยคำพูดธรรมดา:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **ที่ที่การติดตั้งจะไป**. หากไม่มี `--here`, โมเดลจะติดตั้งลงในห้องทดลองของคำถาม, และไลบรารีของคุณจะคงอยู่ตามเดิม. หากมี `--here`, มันจะติดตั้งในที่ที่แพคเกจมักอยู่, เช่นเดียวกับที่ `pacwiz add` ทำ.
- **สิ่งที่ต้องการการยืนยันของคุณ**. มันจะทำการอัปเดตเฉพาะเมื่อใช้ `--allow-update`, หรือหลังจากที่คุณตอบว่าใช่เมื่อมันถาม. แพคเกจที่ไม่มีอยู่จะถูกปฏิเสธ, และแพคเกจใหม่หรือที่ใช้น้อยต้องการการยืนยันของคุณ.

## คำถามการวิจัย (ต้องการโมเดล)

เรียกใช้ `pacwiz setup` หนึ่งครั้ง มันจะค้นหาสิ่งที่คุณมีอยู่แล้วและให้คุณเลือก:

- **Ollama บนเครื่องของคุณ.** ฟรีและเป็นส่วนตัว: ติดตั้ง [Ollama](https://ollama.com), แล้ว `ollama pull qwen3.5:4b`.
- **Ollama บนเครื่องอื่น,** เช่น เซิร์ฟเวอร์ที่คุณเข้าถึงผ่าน SSH หรือ Tailscale: ตั้งค่า `OLLAMA_HOST` ไปที่มัน (`OLLAMA_HOST=myserver:11434`), หรือทำการส่งต่อพอร์ตด้วย `ssh -N -L 11434:localhost:11434 myserver` และใช้มันเหมือนเป็นเครื่องในเครื่อง.
- **โมเดลคลาวด์ของ Ollama** (`ollama-cloud:NAME`).
- **คีย์ API** สำหรับ Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, โดยค่าเริ่มต้นคือ Ergo 1.0 ของ Amazon ที่เป็น open-weight เป็น `global.amazon.ergo-1.0`, พร้อมกับ `AWS_BEARER_TOKEN_BEDROCK` และ `AWS_REGION`) หรือ OpenRouter, หรือเซิร์ฟเวอร์ที่เข้ากันได้กับ OpenAI ใด ๆ น้ำหนักเปิดของ Ergo (`Amazon-FMR/Ergo` บน Hugging Face) ที่ให้บริการโดย vLLM หรือ SGLang ทำงานผ่านเส้นทางที่เข้ากันได้กับ OpenAI ตั้งชื่อโมเดลตามผู้ให้บริการ เช่น `gemini:MODEL` สำหรับหนึ่งในโมเดลใหม่ของ Google.
- **Claude Code**, หากได้ติดตั้งไว้.

หากคุณใช้ Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI หรือ Antigravity, `pacwiz import` จะนำเข้ามา:
- บันทึกของพวกเขาเกี่ยวกับคุณ;
- เซิร์ฟเวอร์ MCP ของพวกเขา, รวมถึงเซิร์ฟเวอร์ที่เก็บไว้สำหรับโครงการหนึ่ง, ซึ่งจะเริ่มทำงานเฉพาะภายในโครงการนั้น;
- คีย์ API ของพวกเขา;
- โมเดลของพวกเขา.

pacwiz จะเสนอสิ่งนี้ในครั้งแรกที่คุณเปิดมัน, และจะบอกสิ่งใหม่ ๆ ต่อมา.

จากนั้นถาม:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**สิ่งที่คำถามสร้างขึ้น.** แต่ละคำถามทำงานในห้องทดลอง: โฟลเดอร์ที่มีไลบรารีแพ็กเกจของตนเอง มันเก็บโค้ด, ผลลัพธ์, ทุกขั้นตอนและทุกการตัดสินใจที่ทำเกี่ยวกับมัน.

**คำสั่งสำหรับห้องทดลอง:**
- `pacwiz labs` แสดงรายการทั้งหมด.
- `pacwiz replay LAB` รันห้องทดลองอีกครั้งและรายงานว่ามีอะไรเปลี่ยนแปลง.

**ตัวเลือก:**
- `--allow-install` ให้โมเดลติดตั้งแพ็กเกจลงในห้องทดลอง.
- `--here` ใช้ R หรือ Python ของคุณเอง, โฟลเดอร์ปัจจุบัน, และไลบรารีที่คุณใช้บ่อย.

**ในหน้าจอแบบโต้ตอบ,** โมเดลสามารถเริ่มผู้ช่วย (งานย่อย) ที่ทำงานพร้อมกันได้, และคุณสามารถส่งคำถามไปยังพื้นหลังด้วย `/bg`. `/agents` แสดงรายการทุกอย่างที่กำลังทำงาน; ปุ่มลูกศรและ Enter จะเปิดหนึ่งรายการ.

**คำถามยาว.** เมื่อคำถามมีหลายขั้นตอน, pacwiz จะเก็บการสนทนาไว้ภายในหน้าต่างบริบทของโมเดล, เช่นเดียวกับ Hermes และ Claude Code. ที่ 75% ของหน้าต่างมันจะตัดเอาต์พุตเครื่องมือเก่า, จากนั้นจะย่อส่วนกลางของการสนทนาหากจำเป็น. คำถามของคุณและขั้นตอนล่าสุดจะถูกเก็บไว้เสมอ.

## From other agents

pacwiz ยังเป็นเซิร์ฟเวอร์ MCP อีกด้วย ดังนั้นเอเจนต์อื่น ๆ สามารถใช้เครื่องมือของมัน (ค้นหาแพคเกจ, อ่านเอกสาร, รันโค้ดในห้องทดลองแบบแซนด์บ็อกซ์, ค้นหาการอัปเดต, เปรียบเทียบรีโพซิทอรี) วิธีการเพิ่ม pacwiz ของแต่ละเอเจนต์:

| เอเจนต์ | เพิ่ม pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

แต่ละรายการเหล่านี้รัน `pacwiz serve`, ดังนั้นโปรแกรม pacwiz ต้องติดตั้งก่อน.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` รู้จัก 38 เอเจนต์และตำแหน่งที่แต่ละเอเจนต์เก็บการตั้งค่า MCP ของมันบน Linux, macOS และ Windows: Claude Code และ Claude Desktop, Codex, Cursor, VS Code (และ Copilot ในนั้น), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf และ Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio และอื่น ๆ (รายการต่อจากแคตาล็อกของ [REA](https://github.com/morluto/rea)). หากเอเจนต์มีคำสั่งของตนเองสำหรับสิ่งนี้ (`claude mcp add`, `codex mcp add`, `code --add-mcp`) จะใช้ค่านั้น; หากไม่, ไฟล์การตั้งค่าของเอเจนต์จะได้รับรายการเดียวสำหรับ pacwiz ในรูปแบบของไฟล์นั้นเอง, โดยคงการตั้งค่าอื่นทั้งหมดไว้และบันทึกสำเนาไฟล์เก่าไว้ข้างเคียง (`FILE.pacwiz-backup`). ไฟล์การตั้งค่าที่มีคอมเมนต์จะไม่ถูกแก้ไข, และ pacwiz จะพิมพ์รายการที่ต้องเพิ่มด้วยตนเอง. `--dry-run` แสดงสิ่งที่จะแก้ไข.

คำสั่งที่เขียนคือพาธเต็มของ pacwiz, เนื่องจากแอปที่เริ่มจาก dock หรือเมนูจะไม่เห็น `PATH` ของเชลล์ของคุณ; `--use-path` จะเขียน `pacwiz` ธรรมดาแทน, สำหรับ pacwiz ที่ย้ายตำแหน่ง (เช่น ตัวจัดการเวอร์ชัน). หากทำด้วยตนเองก็เหมือนกัน:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**การเชื่อมต่อเพิ่มเติม:**
- `pacwiz call TOOL JSON` รันเครื่องมือหนึ่งและพิมพ์ผลลัพธ์.
- `pacwiz bridge` รันเครื่องมือของเซสชัน Claude Managed Agents บนเครื่องของคุณ.

## จาก R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

โดยไม่ต้องใช้ remotes หรือ pak, base R ทำได้:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

มีไคลเอนต์สำหรับ Python, Go, TypeScript, Java, C++, Rust, Ruby และ .NET ใน `clients/`. แต่ละตัวมีคู่มือ, พร้อมคำแนะนำการเริ่มต้นใช้งานและหน้าสำหรับแต่ละการเรียก: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## ความปลอดภัย

โมเดลอาจผิดพลาดได้ และอาจถูกหลอกโดยข้อความที่มันอ่าน pacwiz จำกัดสิ่งที่โค้ดของมันทำได้ในทุกกรณี.

- **โซนแซนด์บ็อกซ์.** โค้ดที่โมเดลเขียนจะทำงานในโซนแซนด์บ็อกซ์ของระบบปฏิบัติการ:
  - Seatbelt บน macOS, AppContainer บน Windows, และบน Linux Landlock พร้อม seccomp (bubblewrap เมื่อโค้ดอาจเข้าถึงไซต์ที่อนุญาต, หรือเคอร์เนลเก่ากว่า 5.13);
  - มันสามารถเขียนได้เฉพาะใน lab ของมัน;
  - มันไม่สามารถอ่าน `~/.ssh`, การเข้าสู่ระบบคลาวด์, โปรไฟล์เบราว์เซอร์ หรือ `keys.env`;
  - สภาพแวดล้อมของมันไม่มีคีย์, โทเคน หรือรหัสผ่านใดๆ.
- **เครือข่าย.** ปิดอยู่ยกเว้นคุณระบุไซต์ในการตั้งค่า `hosts`.
- **คีย์ API.** คีย์ที่คุณอนุญาตให้ใช้กับไซต์จะถูกสลับเข้ามาเฉพาะเมื่อไปยังไซต์นั้นเท่านั้น, และเฉพาะในคำขอที่อ่านเท่านั้น. โค้ดจะเห็นเป็นตัวแทน.
- **การอนุมัติ.** ขั้นตอนที่ลบไฟล์, อ่านข้อมูลประจำตัว, ติดตั้งแพ็กเกจใหม่หรือที่ใช้ไม่บ่อย, หรือใช้เครื่องมือของเซิร์ฟเวอร์ MCP อื่นจะต้องรอการยืนยันของคุณ. แพ็กเกจที่ไม่มีอยู่จะถูกปฏิเสธ.
- **ข้อความจากภายนอก.** ไฟล์, หน้าเว็บและผลลัพธ์ของเครื่องมือจะถูกทำความสะอาดจากอักขระที่ซ่อนอยู่และตรวจสอบคำสั่งที่แทรกเข้ามา. สิ่งที่พบจะถูกแสดงให้คุณและทำเครื่องหมายให้โมเดล.
- **บันทึก.** `decisions.jsonl` ของแต่ละ lab บันทึกสิ่งที่ได้รับอนุญาตและที่ถูกปฏิเสธ.
- **ตรวจสอบการตั้งค่าของคุณเอง.** `pacwiz audit` แสดงรายการการตั้งค่าที่อาจเปิดช่องโหว่, และสิ่งที่ระบบป้องกันได้หยุดไว้จนถึงตอนนี้.

[THREATS.md](../../THREATS.md) ไปผ่านแต่ละวิธีที่ทราบว่าเครื่องมือ AI สามารถทำอันตรายและสิ่งที่ pacwiz ทำเกี่ยวกับมัน. [SECURITY.md](../../SECURITY.md) บอกวิธีรายงานปัญหา.

## การตั้งค่า

`pacwiz config` แสดงรายการการตั้งค่าทั้งหมดพร้อมตัวแปรสภาพแวดล้อมและค่าเริ่มต้น. `pacwiz config set KEY VALUE` บันทึกหนึ่งรายการ.

| การตั้งค่า | สิ่งที่ทำ |
|---|---|
| `model` | โมเดลที่ใช้ |
| `approvals` | `ask` (ทุกขั้นตอน), `auto` (เฉพาะขั้นตอนที่เสี่ยง), `off` |
| `hosts` | เว็บไซต์ที่โค้ดโมเดลอาจเข้าถึง, เช่น `pypi.org,cran.r-project.org` |
| `keyhosts` | คีย์ใดอาจไปยังไซต์ใด (`NAME=host`; `NAME:write=host` ให้เขียนได้) |
| `ctx` | หน้าต่างบริบทของโมเดล, หน่วยเป็นโทเคน |
| `steps` | จำนวนรอบสูงสุดที่คำถามอาจใช้ (ค่าเริ่มต้นคือ 25) |
| `max_tokens` | ขีดจำกัดโทเคนต่อคำถาม; ปิดโดยค่าเริ่มต้น |

คีย์อยู่ใน `keys.env` ในโฟลเดอร์ของ pacwiz, สามารถอ่านได้โดยคุณเท่านั้น.

## เกณฑ์การวัดและการทดสอบ

- [BENCH.md](../../BENCH.md): ความเร็ว, ขนาดและเวลาในการติดตั้ง, วัดโดยสคริปต์ใน `bench/`. กระบวนการทำงาน nightly `bench` สร้างมันใหม่: แต่ละครั้งที่รันจะแสดงตารางใหม่บนหน้าสรุปและเก็บไว้เป็น artifact `bench` ของมัน.]
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex และ Hermes ตอบคำถามเดียวกันบนโมเดลเดียวกัน.]
- [bench/redteam](../../bench/redteam): การโจมตีแบบ injection สิบสองแบบที่ซ่อนอยู่ในไฟล์ข้อมูล, รันผ่านโมเดลจริง.]
- `core/tests/breach.sh` ทำงานทุกครั้งที่ push, บน Linux, macOS และ Windows. มันตรวจสอบว่ารหัสสามารถเข้าถึงอะไรได้บ้างหากโมเดลถูกหลอก: ไฟล์, ข้อมูลประจำตัว, กุญแจ, เครือข่าย.

## ที่เก็บ

| โฟลเดอร์ | เนื้อหา |
|---|---|
| `core/` | โปรแกรม pacwiz (Rust) |
| `r/`, `clients/` | ไคลเอนต์ R และไคลเอนต์สำหรับภาษาอื่น ๆ |
| `bench/` | การทดสอบประสิทธิภาพ |
| `.github/workflows/` | CI: Linux, macOS และ Windows บน x86 และ ARM, FreeBSD, OpenBSD และ NetBSD, Linux distribution ทั้ง 9 ตัว (รวมถึง Wolfi), fuzzing, CodeQL, sanitizers |

เอกสาร: https://pacwiz.crimlab.dev

## การอ้างอิง pacwiz

ใช้ปุ่ม “Cite this repository” ของ GitHub ซึ่งอ่านว่า [CITATION.cff](../../CITATION.cff). ปุ่มนี้ให้การอ้างอิงสำหรับ pacwiz และแสดงรายการ benchmark ภายใต้ส่วนอ้างอิง หากคุณใช้ผลลัพธ์ของพวกเขา

## ใบอนุญาต

- **ซอฟต์แวร์** มีลิขสิทธิ์ (c) 2026 Vansh Singh Ruhela (rootcoder007) และได้รับอนุญาตภายใต้ [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), ตามที่คุณเลือก (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). การมีส่วนร่วมจะรับรองตามทั้งสามสัญญาอนุญาตนี้
- **ผลการทดสอบและข้อมูล** (`BENCH.md` และคำถาม, ข้อมูลและผลลัพธ์ใน `bench/accuracy/` และ `bench/redteam/`) ได้รับอนุญาตภายใต้ [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) คุณสามารถนำกลับมาใช้ใหม่ได้หากให้เครดิต "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" และแบ่งปันสิ่งที่คุณสร้างจากข้อมูลเหล่านั้นในลักษณะเดียวกัน ดู [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` แสดงรายการไฟล์อย่างครบถ้วน.
