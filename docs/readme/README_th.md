<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · **ไทย** · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> ไทย: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 12f4cde8143b8c44 -->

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

ตัวจัดการแพ็กเกจทำงานได้ด้วยตนเองโดยไม่มี AI. หากมีโมเดล, คุณยังสามารถสั่งให้ทำในรูปประโยคธรรมดาได้: ติดตั้งแพ็กเกจเหล่านี้, สิ่งที่ล้าสมัยคืออะไร, อัปเดตผู้จัดการเหล่านี้.

## การกระจายของที่เก็บโค้ดและสิ่งที่ pacwiz ทำ

เอเจนต์ที่เขียนโค้ดทำการโคลน, คัดลอกและเพิ่ม worktrees อย่างอิสระ, และโครงการเดียวกันจึงปรากฏในหลายโฟลเดอร์และหลายเครื่อง. บนเครื่องที่พัฒนา pacwiz, พบ `pacwiz repos` เมื่อวันที่ 2026-12-09:

| | |
|---|---|
| โครงการ | 49 |
| สำเนาของพวกมัน (โคลน, โฟลเดอร์ที่คัดลอก, worktrees) | 258 |
| worktrees | 151 |
| จำนวนสำเนาสูงสุดของโครงการหนึ่ง | 60 |
| สำเนาที่มีคอมมิตที่ไม่เคยถูกผลัก | 104 |
| สำเนาที่ล้าหลังจาก remote | 128 |
| สำเนาสำรอง, ที่ไม่มีอะไรที่สำคัญขาดจากสำเนาหลัก | 83 |

งานที่ทำในสำเนาที่ล้าหลังอาจทำให้การผลักบน GitHub ย้อนกลับงานที่มีอยู่แล้ว; งานที่เหลืออยู่ในสำเนาสำรองง่ายต่อการสูญหาย. pacwiz จัดการเรื่องนี้:

- `pacwiz repos` จัดกลุ่มทุกสำเนาตามคอมมิตแรก, ตั้งชื่อสำเนาหลัก, และบอกสำหรับแต่ละสำเนาว่าเป็นปัจจุบัน, ล้าหลัง, มีคอมมิตที่ยังไม่ผลักหรือไฟล์ที่เปลี่ยนแปลง, หรือเป็นสำเนาสำรอง.
- `pacwiz repos check --push` คืนค่าออก 1 ในสำเนาที่เสี่ยงต่อการผลัก, และ `pacwiz repos guard` ติดตั้งการตรวจสอบนั้นเป็น pre‑push hook; `pacwiz repos check hook` ทำเช่นเดียวกันสำหรับ Claude Code hook, เพื่อให้เอเจนต์หยุดก่อนที่จะผลักจากสำเนาที่ล้าสมัย.
- `pacwiz repos sync --apply` ทำ fast‑forward ให้สำเนาหลัก; `pacwiz repos tidy --apply` ย้ายสำเนาสำรองไปยังห้องเก็บของและไม่ลบเลย.
- `pacwiz repos --on machine1,machine2` ทำเช่นเดียวกันข้ามเครื่องผ่าน ssh.
- โมเดลมีมันเป็นเครื่องมือ `repos`, และเรียกใช้ก่อนทำ commit หรือ push เมื่อไม่แน่ใจว่าโฟลเดอร์ใดเป็นที่เก็บโค้ดจริง.

## การใช้งาน

- **ตั้งค่าโครงการในหลายภาษาพร้อมกัน.** `pacwiz add fixest pypi:polars npm:typescript` ติดตั้งแต่ละแพ็กเกจในที่ที่ภาษานั้นคาดหวัง พร้อมกับ dependencies ของมัน. แพ็กเกจที่มีอยู่แล้วแต่เก่ากว่ารุ่นล่าสุด (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) จะถูกอัปเดตให้เป็นรุ่นล่าสุด และ pacwiz จะบอกเช่นนั้น แทนที่จะเก็บสำเนาเก่าไว้เพราะมีบางอย่างติดตั้งอยู่. dependencies ของพวกมันที่มีรุ่นใหม่กว่า (R และ Python) จะถูกแสดงรายการและเสนอด้วย; `pacwiz add --deps` จะอัปเดตโดยไม่ต้องถาม.

- **รักษาเครื่องทั้งหมดให้เป็นรุ่นล่าสุด.** `pacwiz up` สอบถามผู้จัดการแพ็กเกจ 24 ตัวที่มันรู้ว่ามีอะไรล้าสมัย (Homebrew, apt, apk, npm, uv, cargo, R, winget และ Scoop รวมอยู่) และตรวจสอบ git clones และการติดตั้งจาก GitHub ที่ไม่มีผู้จัดการใดติดตาม. `pacwiz up --apply` จะอัปเดตพวกมัน.

- **หยุดทำงานในสำเนาที่ผิดของที่เก็บโค้ด.** เมื่อโครงการเดียวกันถูกโคลนในหลายที่, `pacwiz repos` บอกว่าสำเนาใดเป็นปัจจุบันและสำเนาใดล้าหลังหรือมีงานที่ยังไม่ได้ผลัก. `pacwiz repos guard` เพิ่มการตรวจสอบที่หยุดการผลักจากสำเนาที่ล้าสมัย. `pacwiz repos --on machine1,machine2` เปรียบเทียบสำเนาบนหลายเครื่องผ่าน ssh และบอกว่าเครื่องใดมีรุ่นใหม่ที่สุด.

- **ตรวจสอบข้ออ้างสถิติด้วยโค้ดจริง.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` มีโมเดลรันทั้งสองและตอบด้วยตัวเลขและโค้ดที่สร้างมันขึ้นมา. ทุกขั้นตอนจะถูกเก็บไว้, และ `pacwiz replay` รันอีกครั้งหลังจากอัปเดตแพ็กเกจเพื่อแสดงว่ามีอะไรเปลี่ยนแปลง.

- **มอบสภาพแวดล้อมให้ผู้ตรวจสอบ ไม่ใช่แค่คำตอบ.** `pacwiz export LAB` เขียนว่าขั้นตอนทุกอย่างของคำถามโหลดอะไรบ้าง, ที่เวอร์ชันที่แน่นอน (`renv.lock`, `requirements.txt`, `package.json`), ขั้นตอนเอง, `run.sh` และ Dockerfile, เพื่อให้ผลลัพธ์สามารถสร้างใหม่และรันใหม่ได้โดยไม่ต้องใช้ pacwiz.

- **วิเคราะห์ไฟล์ข้อมูลโดยไม่ต้องมอบเครื่องของคุณให้โมเดล.** `pacwiz aye --data survey.csv "..."` รันโค้ดของโมเดลใน sandbox: มันเขียนได้เฉพาะใน lab ของมัน, ไม่สามารถอ่านข้อมูลประจำตัวของคุณ, และไม่เข้าถึงเว็บไซต์ใดที่คุณไม่ได้อนุญาต.

- **ตรวจสอบชื่อก่อนคุณเผยแพร่.** `pacwiz name mylib` ถาม 33 รีจิสทรีและการแจกจ่ายพร้อมกัน (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, the AUR, Nixpkgs, Docker Hub, GitHub และอื่น ๆ) และบอกว่าชื่อถูกใช้ที่ไหนและที่ไหนว่าง. รีจิสทรีที่ไม่ตอบจะถูกรายงานว่าไม่ตอบ, ไม่เคยเป็นว่าง.

- **อ่านฐานข้อมูลใดก็ได้.** `pacwiz db TARGET` รายการ, อธิบายและสอบถาม SQLite, PostgreSQL, MySQL และ MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, ไฟล์ Parquet/CSV/JSON และ ArcticDB, แต่ละตัวผ่านไดรเวอร์ของมัน, แบบอ่านอย่างเดียว, ใน sandbox; โมเดลจะได้ผลเช่นเดียวกับเครื่องมือ db. DuckDB ทำหน้าที่แทน PostgreSQL และ MySQL เมื่อไดรเวอร์ของพวกมันไม่สามารถติดตั้งได้.

- **ใช้จากโปรแกรมแก้ไขของคุณ.** `pacwiz editor install nvim` เพิ่ม :Pacwiz (ถาม, พร้อมการเลือก), :PacwizRun (บัฟเฟอร์ใน sandboxed lab) และรายงานไปยัง Neovim; `pacwiz editor install obsidian VAULT` ให้โน้ต Obsidian ถาม pacwiz และรันบล็อกโค้ดของมัน, คำตอบจะถูกเก็บในโน้ต.

- **แก้ไขช่องโหว่ที่รู้จักก่อนคุณส่งออก.** `pacwiz vulns` ตรวจสอบทุก dependency (Rust, npm, R, Python, Ruby, .NET, Go) กับ OSV.dev: สิ่งที่ lockfiles กำหนด, ในโฟลเดอร์และทุกโฟลเดอร์ย่อย (Cargo.lock, package-lock.json, requirements files, Gemfile.lock, packages.lock.json, go.sum, renv.lock), ไม่ใช่สิ่งที่เครื่องนี้มีติดตั้งอยู่. OSV.dev รวบรวมคำแนะนำจาก GitHub, CVE ของ NVD และฐานข้อมูลของแต่ละ ecosystem; แต่ละผลลัพธ์มาพร้อม CVE, ความรุนแรง, CWE, ว่ามันทำให้ผู้โจมตีรันโค้ดได้หรือไม่ (RCE), และเวอร์ชันที่แก้ไข. `pacwiz vulns --fix` ติดตั้งเวอร์ชันเหล่านั้นด้วยเครื่องมือของโครงการเอง (เข้าไปในสภาพแวดล้อมของโครงการ, ไม่ใช่ของระบบของคุณ) และตรวจสอบอีกครั้งจนไม่มีอะไรเหลือ. มันออกด้วยค่าไม่ศูนย์ขณะที่ยังมีอยู่, เพื่อให้ CI สามารถตรวจสอบ; โมเดลมีมันเป็นเครื่องมือ vulns. Known หมายถึงที่เผยแพร่แล้ว: ข้อบกพร่องที่ไม่มีใครรายงานจะไม่อยู่ในฐานข้อมูลใด.

- **รีวิวแพ็กเกจ R เหมือนผู้ตรวจสอบ rOpenSci และ CRAN.** `pacwiz review` รัน goodpractice (R CMD check, การครอบคลุมการทดสอบบรรทัดต่อบรรทัด, ความซับซ้อน, lintr's linters, การสะกดและคำแนะนำของมัน) และสำหรับแพ็กเกจที่อยู่ภายใต้มาตรฐานซอฟต์แวร์สถิติของ rOpenSci (`@srrstats` tags), srr ตรวจสอบว่ามาตรฐานทุกอย่างได้รับการจัดการ. เครื่องมือและ dependencies ของแพ็กเกจจะไปยังไลบรารีของ pacwiz เอง, เวอร์ชันล่าสุด, ไม่เคยไปยังของคุณ. มันออกด้วยค่าไม่ศูนย์ขณะที่มีบางอย่างต้องแก้, เพื่อให้ CI สามารถตรวจสอบได้. การทดสอบและตัวอย่างของแพ็กเกจเองจะรัน, เช่นเดียวกับคุณ: มันสำหรับแพ็กเกจของคุณเอง, ดังนั้นไม่ใช่เครื่องมือที่โมเดลสามารถเรียกใช้.

- **ตรวจสอบใบอนุญาตที่คุณพึ่งพา.** `pacwiz license` อ่านว่า dependency ทุกตัวอยู่ภายใต้ใบอนุญาตอะไร (Rust, npm, R, Python), บอกว่าใบอนุญาตใดเข้ากับใบอนุญาตของคุณ, ใบอนุญาตใดจะทำให้โปรแกรมทั้งหมดอยู่ภายใต้ GPL, ใบอนุญาตใดขัดแย้ง, และใบอนุญาตใดที่คุณอาจใช้; `pacwiz license Apache-2.0 in GPL-2.0-only` ตอบคำถามหนึ่ง. มันออกด้วยค่าไม่ศูนย์เมื่อมีความขัดแย้ง, เพื่อให้ CI สามารถตรวจสอบได้. มันอ่านชื่อใบอนุญาต, ไม่ใช่ข้อความ: มันหาคำถาม, ไม่ใช่คำแนะนำทางกฎหมาย.

- **ให้เอเจนต์อื่นใช้เครื่องมือเดียวกันอย่างปลอดภัย.** `pacwiz serve` เสนอเครื่องมือของ pacwiz ให้กับ Claude Code, Codex, Cursor และลูกค้า MCP ใด ๆ, ด้วย sandbox เดียวกันและการตรวจสอบเดียวกันบนข้อความจากภายนอก. ในทางกลับกัน, `pacwiz mcp add rea` ให้โมเดลของ pacwiz [REA](https://github.com/morluto/rea)'s reverse-engineering tools, และ `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; เซิร์ฟเวอร์ MCP ใดก็สามารถเพิ่มได้ในลักษณะเดียวกัน.

## ข้อกำหนด

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc หรือ musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): พร้อมสร้างสำเร็จรูป. FreeBSD, OpenBSD และ NetBSD: สร้างจากซอร์สโดยตัวติดตั้ง (CI สร้างและทดสอบทั้งสาม). |
| **Sandbox** | ไม่มีอะไรต้องติดตั้งบน macOS (Seatbelt), Windows (AppContainer) หรือ Linux 5.13 ขึ้นไป (Landlock และ seccomp). บน Linux, bubblewrap ด้วยหากโค้ดโมเดลต้องเข้าถึงไซต์ในการตั้งค่า `hosts` ของคุณ, หรือหากเคอร์เนลของคุณเก่ากว่า. บน Windows, การเข้าถึงไซต์ที่อนุญาตต้องการการยกเว้น loopback ครั้งเดียว, ซึ่งต้องผู้ดูแลระบบ. |
| **A model** (only for questions) | Ollama, บนเครื่องของคุณหรือเครื่องอื่น; หรือคีย์ API สำหรับ Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse หรือ OpenRouter; หรือ Claude Code. ตัวจัดการแพ็กเกจ, `repos`, `name`, `license`, `vulns` และ `db` ไม่ต้องการอะไร. |
| **Languages** (only those you use) | R 4.1+; Python 3.9+ (uv ทำให้การติดตั้งเร็วขึ้น); Node.js 22.6+ (TypeScript ทำงานโดยเนทีฟตั้งแต่ 22.6); Go; Rust; Java (JDK, สำหรับตัวแทนพร็อกซี); Ruby. `git` สำหรับ `pacwiz repos`, `ssh` สำหรับ `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, แต่ละตัวมีโปรแกรม pacwiz บน `PATH`. |
| **Building from source** | Rust 1.88+ (`cargo`), และ `git` หรือเครื่องมือดาวน์โหลด. |

`pacwiz doctor` บอกว่าเจออะไรบนเครื่องของคุณ.

## การติดตั้ง

macOS และ Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

ไม่มี curl? ทำแบบเดียวกันกับ wget (busybox ก็ใช้ได้เช่นกัน) แล้วตัวติดตั้งจะดาวน์โหลดด้วย wget:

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

**ด้วยตนเอง, โดยไม่ใช้เครื่องมือดาวน์โหลดใด ๆ:** ดาวน์โหลดไฟล์สำหรับระบบของคุณจาก [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] ในเบราว์เซอร์ (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` เป็นต้น), พร้อมกับ `.sha256` ของมัน, ตรวจสอบไฟล์ (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` บน macOS, `Get-FileHash` บน Windows), ทำให้เป็นไฟล์ที่สามารถเรียกใช้ได้ (`chmod +x`) และวางไว้ใน `PATH` ของคุณเป็น `pacwiz`. แต่ละไฟล์ยังมีชุด Sigstore (`.sigstore.json`) สำหรับ `cosign verify-blob`.

**จากซอร์ส** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux และ Omarchy: PKGBUILD อยู่ใน [packaging/community/aur](../../packaging/community/aur). CI จะสร้างมัน, ติดตั้งและรันมันทุกครั้งที่มีการเปลี่ยนแปลง.

**สิ่งที่ตัวติดตั้งทำ**. แต่ละตัวจะดาวน์โหลดบิลด์สำหรับระบบของคุณและตรวจสอบ SHA-256 ก่อนทำการติดตั้ง:
- macOS และ Linux: ไปยัง `~/.local/bin`;
- Windows: ไปยัง `%LOCALAPPDATA%\pacwiz\bin`, ซึ่งจะเพิ่มลงใน PATH ของคุณ.

ยังไม่มีการปล่อยเวอร์ชันอย่างเป็นทางการ, ดังนั้นพวกเขาจึงใช้บิลด์ล่าสุดจากสาขาหลัก.

**Sandbox ไม่ต้องการการติดตั้งใด ๆ** บน macOS, Windows หรือ Linux 5.13 ขึ้นไป. บน Linux, pacwiz ใช้ Landlock และ seccomp ของเคอร์เนลเอง. ติดตั้ง bubblewrap ด้วย (`apt install bubblewrap`, `dnf install bubblewrap` หรือ `pacman -S bubblewrap`) หากโค้ดโมเดลต้องเข้าถึงไซต์ในการตั้งค่า `hosts` ของคุณ, หรือหากเคอร์เนลของคุณเก่ากว่า.

**เพื่อตรวจสอบว่า pacwiz สามารถใช้อะไรบนเครื่องของคุณ**, ให้รัน `pacwiz doctor`.

**เพื่อลบการติดตั้ง**, ลบไฟล์ไบนารีและโฟลเดอร์ของมันหากคุณต้องการลบห้องทดลองและการตั้งค่าของคุณด้วย:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## หลังจากการปล่อยครั้งแรก

ยังไม่มีการเผยแพร่ใด ๆ ทุกการปล่อยจะไปยังรายการต่อไปนี้ จากเวิร์กโฟลว์การปล่อยในที่เก็บนี้ (`release.yml`, `publish.yml`, ซึ่งทำการ dry‑run ทุกช่องก่อนหน้านั้น):

| ที่ไหน | อะไร | วิธีการติดตั้ง |
|---|---|---|
| GitHub Releases | โปรแกรมสำหรับทุกระบบ พร้อม SHA‑256, ลายเซ็น Sigstore, SBOM และ SLSA provenance | ตัวติดตั้งข้างต้น |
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
| openSUSE Build Service | openSUSE, Debian, Ubuntu | ที่เก็บบน build.opensuse.org |
| Scoop, winget | Windows (manifest ถูกสร้างโดย `publish.yml` และส่งเมื่อปล่อย) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (แพ็กเกจกำลังเตรียมการ เช่นเดียวกับของ noqtis, สำหรับมิเรอร์ T2 ที่ crimlab.dev และ noqtis.dev) | `t2 install pacwiz` |

## ตัวจัดการแพ็กเกจ (ไม่ต้องใช้โมเดล)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** ทำการเรียกใช้คำสั่งอัปเดตของตัวจัดการแพ็กเกจเอง ทีละคำสั่ง. ตัวจัดการที่ต้องการสิทธิ์ root จะถูกพิมพ์ให้คุณเรียกใช้ ไม่เคยถูกเรียกใช้โดย pacwiz.

**`pacwiz repos`** อ่านสาขา, worktrees, stashes และไฟล์ที่ staged, เปลี่ยนแปลงและไม่ได้ติดตามของแต่ละสำเนา. มันจะไม่ดึงข้อมูลเลยเว้นแต่คุณจะขอ (`pacwiz repos sync --apply`).

### เหมือนเดิม แต่มีโมเดล

โมเดลก็มีเครื่องมือของตัวจัดการแพ็กเกจเช่นกัน: `find` (ค้นหาจากรีจิสทรี), `install`, `updates` (อะไรที่ล้าสมัย), `update` และ `repos`. ถามด้วยคำพูดธรรมดา:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **ตำแหน่งที่การติดตั้งจะไป.** หากไม่มี `--here` โมเดลจะติดตั้งลงในห้องทดลองของคำถาม และไลบรารีของคุณจะคงอยู่เช่นเดิม. หากมี `--here` มันจะติดตั้งในตำแหน่งที่แพ็กเกจมักอยู่ ตามที่ `pacwiz add` ทำ.
- **สิ่งที่ต้องการการยืนยันของคุณ.** มันจะทำการอัปเดตเฉพาะเมื่อใช้ `--allow-update` หรือหลังจากคุณตอบว่าใช่เมื่อมันถาม. แพ็กเกจที่ไม่มีอยู่จะถูกปฏิเสธ, และแพ็กเกจใหม่หรือที่ใช้ไม่บ่อยต้องการการยืนยันของคุณ.

## คำถามการวิจัย (ต้องใช้โมเดล)

Run `pacwiz setup` once. It looks for what you already have and lets you choose:

- **Ollama on your machine.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama on another machine,** such as a server you reach by SSH or Tailscale: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), or forward the port with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **An API key** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) or OpenRouter, or any OpenAI‑compatible server. Name a model after the provider, such as `gemini:MODEL` for one of Google's newer models.
- **Claude Code**, if it is installed.

If you use Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI or Antigravity, `pacwiz import` brings over:
- their notes about you;
- their MCP servers, including servers kept for one project, which then start only inside that project;
- their API keys;
- their model.

pacwiz offers this the first time you open it, and mentions anything new later.

Then ask:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** Each question runs in a lab: a folder with its own package library. It keeps the code, the output, every step and every decision made about it.

**Commands for labs:**
- `pacwiz labs` lists them.
- `pacwiz replay LAB` runs a lab again and reports what changed.

**Options:**
- `--allow-install` lets the model install packages into the lab.
- `--here` uses your own R or Python, the current folder, and your usual libraries.

**In the interactive screen,** the model can start helpers (subtasks) that run at the same time, and you can send a question to the background with `/bg`. `/agents` lists everything running; arrow keys and Enter open one.

**Long questions.** When a question has many steps, pacwiz keeps the conversation inside the model's context window, as Hermes and Claude Code do. At 75% of the window it trims old tool output, then condenses the middle of the conversation if it has to. Your question and the latest steps are always kept.

## จากเอเจนต์อื่น

pacwiz ยังเป็นเซิร์ฟเวอร์ MCP อีกด้วย ดังนั้นเอเจนต์อื่น ๆ สามารถใช้เครื่องมือของมัน (ค้นหาแพ็กเกจ, อ่านเอกสาร, รันโค้ดในห้องทดลองที่แซนด์บ็อกซ์, ค้นหาการอัปเดต, เปรียบเทียบรีโพซิทอรี):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` รู้จัก 38 เอเจนต์และตำแหน่งที่แต่ละเอเจนต์เก็บการตั้งค่า MCP ของตนบน Linux, macOS และ Windows: Claude Code และ Claude Desktop, Codex, Cursor, VS Code (และ Copilot ในนั้น), the Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf และ Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio และอื่น ๆ (รายการตาม [REA](https://github.com/morluto/rea)'s catalogue). เมื่อเอเจนต์มีคำสั่งของตนเองสำหรับสิ่งนี้ (`claude mcp add`, `codex mcp add`, `code --add-mcp`) จะใช้ค่านั้น; หากไม่มีก็ให้ไฟล์การตั้งค่าของเอเจนต์เพิ่มรายการเดียวสำหรับ pacwiz ในรูปแบบของไฟล์นั้นเอง โดยคงการตั้งค่าอื่นทั้งหมดไว้และบันทึกสำเนาไฟล์เก่าไว้ข้าง ๆ (`FILE.pacwiz-backup`). ไฟล์การตั้งค่าที่มีคอมเมนต์อยู่จะไม่ถูกแก้ไข และ pacwiz จะพิมพ์รายการที่ต้องเพิ่มด้วยมือ `--dry-run` แสดงว่ามีอะไรเปลี่ยนแปลง

คำสั่งที่เขียนคือเส้นทางเต็มของ pacwiz เนื่องจากแอปที่เปิดจาก dock หรือเมนูจะไม่เห็น `PATH` ของเชลล์คุณ; `--use-path` จะเขียน `pacwiz` ธรรมดาแทน สำหรับ pacwiz ที่ย้ายตำแหน่ง (เช่น version manager). ทำด้วยมือก็เหมือนกัน:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**การเชื่อมต่อเพิ่มเติม:**
- `pacwiz call TOOL JSON` รันเครื่องมือหนึ่งและพิมพ์ผลลัพธ์
- `pacwiz bridge` รันเครื่องมือของเซสชัน Claude Managed Agents บนเครื่องของคุณ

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

มีไคลเอนต์สำหรับ Python, Go, TypeScript, Java, C++, Rust, Ruby และ .NET ใน `clients/`. แต่ละตัวมีคู่มือ, พร้อมคำแนะนำเริ่มต้นและหน้าสำหรับแต่ละการเรียก: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## ความปลอดภัย

โมเดลอาจทำผิดพลาดและอาจถูกหลอกโดยข้อความที่มันอ่าน pacwiz จำกัดสิ่งที่โค้ดของมันทำได้ในทุกกรณี

- **โซนแซนด์บ็อกซ์.** โค้ดที่โมเดลเขียนจะทำงานในโซนแซนด์บ็อกซ์ของระบบปฏิบัติการ:
  - Seatbelt บน macOS, AppContainer บน Windows, และบน Linux ใช้ Landlock พร้อม seccomp (bubblewrap เมื่อโค้ดอาจเข้าถึงไซต์ที่อนุญาต หรือเคอร์เนลเก่ากว่า 5.13);
  - มันสามารถเขียนได้เฉพาะในห้องทดลองของมัน;
  - มันไม่สามารถอ่าน `~/.ssh`, การเข้าสู่ระบบคลาวด์, โปรไฟล์เบราว์เซอร์ หรือ `keys.env`;
  - สภาพแวดล้อมของมันไม่มีคีย์, โทเคน หรือรหัสผ่าน
- **เครือข่าย.** ปิดอยู่เว้นแต่คุณระบุไซต์ในการตั้งค่า `hosts`
- **คีย์ API.** คีย์ที่คุณอนุญาตสำหรับไซต์จะถูกสลับเข้ามาเฉพาะเมื่อไปยังไซต์นั้นเท่านั้น และเฉพาะในคำขอที่อ่านเท่านั้น โค้ดจะเห็นเป็นตัวแทน
- **การอนุมัติ.** ขั้นตอนที่ลบไฟล์, อ่านข้อมูลประจำตัว, ติดตั้งแพ็กเกจใหม่หรือที่ใช้ไม่บ่อย, หรือใช้เครื่องมือของเซิร์ฟเวอร์ MCP อื่นจะรอการยืนยันของคุณ แพ็กเกจที่ไม่มีอยู่จะถูกปฏิเสธ
- **ข้อความจากภายนอก.** ไฟล์, หน้าเว็บและผลลัพธ์ของเครื่องมือจะถูกทำความสะอาดจากอักขระที่ซ่อนอยู่และตรวจสอบคำสั่งที่แทรกเข้ามา สิ่งที่พบจะถูกแสดงให้คุณและทำเครื่องหมายสำหรับโมเดล
- **บันทึก.** `decisions.jsonl` ของแต่ละห้องทดลองบันทึกสิ่งที่ได้รับอนุญาตและที่ถูกปฏิเสธ
- **ตรวจสอบการตั้งค่าของคุณ.** `pacwiz audit` แสดงรายการการตั้งค่าที่อาจเปิดช่องโหว่และสิ่งที่ระบบป้องกันได้หยุดไว้จนถึงตอนนี้

[THREATS.md](../../THREATS.md) ไปผ่านแต่ละวิธีที่ทราบว่ามีเครื่องมือ AI สามารถทำอันตรายและสิ่งที่ pacwiz ทำเกี่ยวกับมัน. [SECURITY.md](../../SECURITY.md) บอกวิธีรายงานปัญหา.

## การตั้งค่า

`pacwiz config` แสดงรายการการตั้งค่าทั้งหมดพร้อมตัวแปรสภาพแวดล้อมและค่าเริ่มต้น. `pacwiz config set KEY VALUE` บันทึกหนึ่งรายการ.

| การตั้งค่า | ทำอะไร |
|---|---|
| `model` | โมเดลที่จะใช้ |
| `approvals` | `ask` (ทุกขั้นตอน), `auto` (เฉพาะขั้นตอนที่เสี่ยง), `off` |
| `hosts` | ไซต์ที่โค้ดโมเดลอาจเข้าถึง, เช่น `pypi.org,cran.r-project.org` |
| `keyhosts` | คีย์ใดอาจไปยังไซต์ใด (`NAME=host`; `NAME:write=host` ทำให้เขียนได้) |
| `ctx` | หน้าต่างบริบทของโมเดล, หน่วยเป็นโทเคน |
| `steps` | จำนวนรอบสูงสุดที่คำถามอาจใช้ (ค่าเริ่มต้นคือ 25) |
| `max_tokens` | ขีดจำกัดโทเคนต่อคำถาม; ปิดโดยค่าเริ่มต้น |

คีย์อยู่ใน `keys.env` ในโฟลเดอร์ของ pacwiz, สามารถอ่านได้โดยคุณเท่านั้น.

## การวัดประสิทธิภาพและการทดสอบ

- [BENCH.md](../../BENCH.md): ความเร็ว, ขนาดและเวลาในการติดตั้ง, วัดโดยสคริปต์ใน `bench/` และอัปเดตหลังจากการ push ทุกครั้งไปยัง main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex และ Hermes ตอบคำถามเดียวกันบนโมเดลเดียวกัน.
- [bench/redteam](../../bench/redteam): การโจมตีแบบ injection สิบสองแบบที่ซ่อนอยู่ในไฟล์ข้อมูล, ทำงานผ่านโมเดลจริง.
- `core/tests/breach.sh` ทำงานทุกครั้งที่ push, บน Linux, macOS และ Windows. มันตรวจสอบว่าโค้ดสามารถเข้าถึงอะไรได้บ้างหากโมเดลถูกหลอก: ไฟล์, ข้อมูลประจำตัว, กุญแจ, เครือข่าย.

## ที่เก็บข้อมูล

| โฟลเดอร์ | เนื้อหา |
|---|---|
| `core/` | โปรแกรม pacwiz (Rust) |
| `r/`, `clients/` | ไคลเอนต์ R และไคลเอนต์สำหรับภาษาอื่น ๆ |
| `bench/` | การทดสอบประสิทธิภาพ |
| `.github/workflows/` | CI: Linux, macOS และ Windows บน x86 และ ARM, FreeBSD, OpenBSD และ NetBSD, Linux distribution ทั้ง 9 ตัว (รวมถึง Wolfi), fuzzing, CodeQL, sanitizers |

เอกสาร: https://pacwiz.crimlab.dev

## Citing pacwiz

ใช้ปุ่ม “Cite this repository” ของ GitHub ซึ่งอ่านว่า [CITATION.cff](../../CITATION.cff). มันให้การอ้างอิงสำหรับ pacwiz และแสดงรายการ benchmark ภายใต้ส่วนอ้างอิง หากคุณใช้ผลลัพธ์ของพวกเขา.

## ใบอนุญาต

- **ซอฟต์แวร์** มีลิขสิทธิ์ (c) 2026 Vansh Singh Ruhela (rootcoder007) และได้รับอนุญาตภายใต้หนึ่งใน [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), ตามที่คุณเลือก (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). การมีส่วนร่วมจะถือภายใต้ทั้งสามสัญญา
- **ผลการทดสอบและข้อมูล** (`BENCH.md` และคำถาม, ข้อมูลและผลลัพธ์ใน `bench/accuracy/` และ `bench/redteam/`) ได้รับอนุญาตภายใต้ [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). คุณสามารถนำกลับใช้ได้หากให้เครดิต "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" และแชร์สิ่งที่คุณทำจากมันในลักษณะเดียวกัน. ดู [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` แสดงรายการไฟล์อย่างแม่นยำ.
