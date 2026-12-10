<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · **ไทย** · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> ไทย: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz ติดตั้งและอัปเดตแพ็กเกจสำหรับเจ็ดภาษา, ติดตามสำเนาของที่เก็บ git ของคุณ, และหากคุณให้โมเดลกับมัน, จะตอบคำถามการวิจัยโดยการรันโค้ดใน sandbox.

ตัวจัดการแพ็กเกจทำงานได้ด้วยตนเอง, ไม่ต้องใช้ AI. หากมีโมเดล, คุณยังสามารถสั่งให้ทำเป็นคำพูดธรรมดาได้: ติดตั้งแพ็กเกจเหล่านี้, สิ่งที่ล้าสมัยคืออะไร, อัปเดตผู้จัดการเหล่านี้.

## การแผ่กระจายของที่เก็บโค้ดและสิ่งที่ pacwiz ทำได้

เอเจนต์ที่เขียนโค้ดทำการโคลน, คัดลอก และเพิ่ม worktrees อย่างอิสระ ทำให้โครงการเดียวกันปรากฏในหลายโฟลเดอร์และหลายเครื่อง. บนเครื่องที่พัฒนา pacwiz, พบ `pacwiz repos` เมื่อวันที่ 2026-12-09:

| | |
|---|---|
| โครงการ | 49 |
| สำเนาของพวกมัน (คลอน, โฟลเดอร์ที่คัดลอก, worktrees) | 258 |
| worktrees | 151 |
| จำนวนสำเนามากที่สุดของโครงการหนึ่ง | 60 |
| สำเนาที่มีคอมมิตที่ไม่เคยถูกผลัก | 104 |
| สำเนาที่ล้าหลังจากรีโมต | 128 |
| สำเนาสำรองที่ไม่มีสิ่งใดที่สำคัญขาดจากสำเนาหลัก | 83 |

งานที่ทำในสำเนาที่ล้าหลังอาจทำให้การผลักบน GitHub ถูกย้อนกลับได้; งานที่เหลืออยู่ในสำเนาสำรองง่ายต่อการสูญหาย. pacwiz จัดการเรื่องนี้ให้:

- `pacwiz repos` จัดกลุ่มทุกสำเนาตามคอมมิตแรก, ตั้งชื่อสำเนาหลัก, และบอกสำหรับแต่ละสำเนาว่าเป็นสำเนาปัจจุบัน, ล้าหลัง, มีคอมมิตที่ยังไม่ผลักหรือไฟล์ที่เปลี่ยนแปลง, หรือเป็นสำเนาสำรอง.
- `pacwiz repos check --push` คืนค่าออก 1 ในสำเนาที่เสี่ยงต่อการผลัก, และ `pacwiz repos guard` ติดตั้งการตรวจสอบนั้นเป็น pre‑push hook; `pacwiz repos check hook` ทำเช่นเดียวกันสำหรับ Claude Code hook, ทำให้เอเจนต์ถูกหยุดก่อนจะผลักจากสำเนาที่ล้าสมัย.
- `pacwiz repos sync --apply` ทำ fast‑forward ให้สำเนาหลัก; `pacwiz repos tidy --apply` ย้ายสำเนาสำรองไปยังห้องเก็บของและไม่ลบเลย.
- `pacwiz repos --on machine1,machine2` ทำเช่นเดียวกันข้ามเครื่องผ่าน ssh.
- โมเดลมีมันเป็นเครื่องมือ `repos`, และเรียกใช้ก่อนทำ commit หรือ push เมื่อไม่แน่ใจว่าโฟลเดอร์ใดเป็นที่เก็บโค้ดจริง.

## การใช้งาน

- **ตั้งค่าโครงการในหลายภาษาพร้อมกัน** `pacwiz add fixest pypi:polars npm:typescript` จะติดตั้งแต่ละแพ็กเกจในตำแหน่งที่ภาษานั้น ๆ คาดหวัง พร้อมกับการพึ่งพาของมัน แพ็กเกจที่มีอยู่แล้วแต่รุ่นเก่ากว่าการปล่อยล่าสุด (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) จะถูกอัปเดตให้เป็นรุ่นล่าสุด และ pacwiz จะบอกคุณ แทนที่จะเก็บสำเนาเก่าไว้เพราะมีบางอย่างติดตั้งอยู่ การพึ่งพาที่มีรุ่นใหม่กว่า (R และ Python) จะถูกแสดงรายการและเสนอให้เลือกด้วย; `pacwiz add --deps` จะอัปเดตพวกมันโดยไม่ต้องถาม

- **ทำให้เครื่องทั้งหมดเป็นรุ่นล่าสุด** `pacwiz up` จะสอบถามผู้จัดการแพ็กเกจ 24 ตัวที่รู้จักว่ามีอะไรล้าสมัยบ้าง (Homebrew, apt, apk, npm, uv, cargo, R, winget และ Scoop รวมถึงอื่น ๆ) และตรวจสอบ git clone และการติดตั้งจาก GitHub ที่ไม่มีผู้จัดการใดติดตาม `pacwiz up --apply` จะอัปเดตพวกมัน

- **หยุดทำงานในสำเนารีโพซิทอรีที่ผิด** เมื่อโครงการเดียวกันถูกโคลนในหลายที่ `pacwiz repos` จะบอกว่าตัวใดเป็นสำเนาปัจจุบันและตัวใดล้าหลังหรือมีงานที่ยังไม่ได้ผลักดัน `pacwiz repos guard` จะเพิ่มการตรวจสอบที่หยุดการผลักดันจากสำเนาที่ล้าสมัย `pacwiz repos --on machine1,machine2` จะเปรียบเทียบสำเนาบนเครื่องหลายเครื่องผ่าน ssh และบอกว่าเครื่องใดมีรุ่นใหม่ที่สุด

- **ตรวจสอบข้ออ้างสถิติด้วยโค้ดจริง** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` มีโมเดลรันทั้งสองและตอบด้วยตัวเลขและโค้ดที่สร้างผลลัพธ์นั้น ทุกขั้นตอนจะถูกเก็บไว้ และ `pacwiz replay` จะรันใหม่หลังจากอัปเดตแพ็กเกจเพื่อแสดงว่ามีอะไรเปลี่ยนแปลง

- **มอบสภาพแวดล้อมให้ผู้ตรวจสอบ ไม่ใช่แค่คำตอบ** `pacwiz export LAB` จะเขียนว่าขั้นตอนทุกขั้นตอนของคำถามโหลดอะไรบ้าง พร้อมเวอร์ชันที่แน่นอน (`renv.lock`, `requirements.txt`, `package.json`) ขั้นตอนเอง `run.sh` และ Dockerfile เพื่อให้ผลลัพธ์สามารถสร้างใหม่และรันซ้ำได้โดยไม่ต้องใช้ pacwiz

- **วิเคราะห์ไฟล์ข้อมูลโดยไม่ต้องมอบเครื่องของคุณให้โมเดล** `pacwiz aye --data survey.csv "..."` รันโค้ดของโมเดลใน sandbox: มันเขียนได้เฉพาะในห้องทดลองของมัน ไม่สามารถอ่านข้อมูลรับรองของคุณได้ และไม่เข้าถึงเว็บไซต์ใดที่คุณไม่ได้อนุญาต

- **ตรวจสอบชื่อก่อนเผยแพร่** `pacwiz name mylib` จะสอบถาม 33 รีจิสทรีและการแจกจ่ายพร้อมกัน (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub ฯลฯ) และบอกว่าชื่อถูกใช้แล้วที่ไหนและที่ไหนว่าง ชื่อรีจิสทรีที่ไม่ตอบจะถูกรายงานว่าไม่ตอบ ไม่ใช่ว่าว่าง

- **อ่านฐานข้อมูลใด ๆ** `pacwiz db TARGET` จะรายการ, อธิบายและสืบค้น SQLite, PostgreSQL, MySQL และ MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, ไฟล์ Parquet/CSV/JSON และ ArcticDB ทั้งหมดผ่านไดรเวอร์ของแต่ละระบบในโหมดอ่าน‑อย่างเดียวใน sandbox; โมเดลจะได้รับผลเช่นเดียวกับเครื่องมือฐานข้อมูล DuckDB ทำหน้าที่แทน PostgreSQL และ MySQL เมื่อไดรเวอร์ของพวกมันไม่สามารถติดตั้งได้

- **ใช้จากโปรแกรมแก้ไขของคุณ** `pacwiz editor install nvim` เพิ่ม :Pacwiz (ถามพร้อมเลือก) , :PacwizRun (บัฟเฟอร์ใน sandbox) และรายงานต่าง ๆ ไปยัง Neovim ; `pacwiz editor install obsidian VAULT` ให้โน้ต Obsidian สามารถถาม pacwiz และรันบล็อกโค้ดของมันได้ โดยคำตอบจะถูกเก็บไว้ในโน้ต

- **แก้ไขช่องโหว่ที่รู้จักก่อนส่งออก** `pacwiz vulns` ตรวจสอบทุกการพึ่งพา (Rust, npm, R, Python, Ruby, .NET, Go) กับ OSV.dev: สิ่งที่ไฟล์ lock ระบุในโฟลเดอร์และทุกโฟลเดอร์ย่อย (Cargo.lock, package-lock.json, ไฟล์ requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock) ไม่ใช่สิ่งที่เครื่องนี้มีติดตั้งอยู่ OSV.dev รวบรวมคำแนะนำจาก GitHub, CVE ของ NVD และฐานข้อมูลของแต่ละ ecosystem; แต่ละผลลัพธ์จะมาพร้อม CVE, ความรุนแรง, CWE, ว่าเป็นช่องโหว่ที่ทำให้ผู้โจมตีรันโค้ดได้ (RCE) และเวอร์ชันที่แก้ไข `pacwiz vulns --fix` จะติดตั้งเวอร์ชันเหล่านั้นด้วยเครื่องมือของโครงการเอง (ในสภาพแวดล้อมของโครงการ ไม่ใช่ระบบของคุณ) และตรวจสอบอีกครั้งจนไม่มีอะไรเหลืออยู่ มันจะออกด้วยค่า non‑zero หากยังมีช่องโหว่เหลืออยู่ เพื่อให้ CI สามารถตรวจจับได้; โมเดลมีเครื่องมือนี้เป็น vulns tool `pacwiz vulns --code` จะอ่านโค้ดของคุณเองแทน โดยใช้กฎความปลอดภัยของ Semgrep สำหรับเก้าภาษาและกฎของ pacwiz สำหรับโค้ด R, Python และ Go ที่ห่อหุ้มไลบรารี crypto ของ C (เช่น ความยาวคีย์และบัฟเฟอร์ที่ไม่ได้ตรวจสอบ, ข้อบกพร่องที่พบใน rmorie) ; Semgrep จะอ่านโค้ดแต่ไม่รันมัน และ pacwiz จะติดตั้งในโฟลเดอร์ของมันเองจากรายการที่ล็อกด้วยแฮช ช่องโหว่ที่ “รู้จัก” คือที่ได้ถูกเผยแพร่แล้ว: ข้อบกพร่องที่ไม่มีใครรายงานจะไม่อยู่ในฐานข้อมูลใด ๆ

- **ตรวจสอบแพ็กเกจ R เหมือนผู้ตรวจสอบ rOpenSci และ CRAN** `pacwiz review` รัน goodpractice (R CMD check, การครอบคลุมการทดสอบบรรทัดต่อบรรทัด, ความซับซ้อน, lintr, การตรวจสอบการสะกดและคำแนะนำของมัน) และสำหรับแพ็กเกจที่อยู่ภายใต้มาตรฐานซอฟต์แวร์สถิติของ rOpenSci (แท็ก `@srrstats`) จะให้ srr ตรวจสอบว่ามาตรฐานทุกข้อได้รับการตอบสนองหรือไม่ เครื่องมือและการพึ่งพาของแพ็กเกจจะถูกวางในไลบรารีของ pacwiz ด้วยเวอร์ชันล่าสุด ไม่ได้เข้าไปในของคุณ มันจะออกด้วยค่า non‑zero หากมีสิ่งที่ต้องแก้ไข เพื่อให้ CI สามารถตรวจจับได้ การทดสอบและตัวอย่างของแพ็กเกจจะรันตามปกติ เหมือนคุณทำเอง: มันเป็นสำหรับแพ็กเกจของคุณเอง ไม่ใช่เครื่องมือที่โมเดลสามารถเรียกใช้ได้

- **ตรวจสอบใบอนุญาตของการพึ่งพา** `pacwiz license` อ่านว่าแต่ละการพึ่งพาอยู่ภายใต้ใบอนุญาตอะไร (Rust, npm, R, Python) บอกว่าใบอนุญาตใดเข้ากับใบอนุญาตของคุณ, ใบใดจะทำให้โปรแกรมทั้งหมดอยู่ภายใต้ GPL, ใบใดขัดแย้ง, และใบใดที่คุณอาจเลือกใช้ `pacwiz license Apache-2.0 in GPL-2.0-only` จะตอบคำถามหนึ่งข้อ มันจะออกด้วยค่า non‑zero หากพบความขัดแย้ง เพื่อให้ CI สามารถตรวจจับได้ มันอ่านชื่อใบอนุญาต ไม่ได้อ่านเนื้อหา: มันหาคำถาม ไม่ได้ให้คำแนะนำทางกฎหมาย

- **มอบเครื่องมือเดียวกันให้เอเจนต์อื่นอย่างปลอดภัย** `pacwiz serve` ให้เครื่องมือของ pacwiz แก่ Claude Code, Codex, Cursor และลูกค้า MCP ใด ๆ ด้วย sandbox เดียวกันและการตรวจสอบเดียวกันสำหรับข้อความจากภายนอก ในทางกลับกัน `pacwiz mcp add rea` จะให้โมเดลของ pacwiz ใช้ [REA](https://github.com/morluto/rea)'s reverse‑engineering tools] และ `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling]; เซิร์ฟเวอร์ MCP ใด ๆ สามารถเพิ่มได้ในลักษณะเดียวกัน

## ข้อกำหนด

| | |
|---|---|
| **ระบบ** | Linux (x86_64, aarch64; glibc หรือ musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): พร้อมใช้งานแบบสำเร็จรูป. FreeBSD, OpenBSD และ NetBSD: สร้างจากซอร์สโดยตัวติดตั้ง (CI สร้างและทดสอบทั้งสาม). |
| **แซนด์บ็อกซ์** | ไม่มีอะไรต้องติดตั้งบน macOS (Seatbelt), Windows (AppContainer) หรือ Linux 6.2 ขึ้นไป (Landlock และ seccomp). บน Linux, pacwiz ใช้ bubblewrap เมื่อมันถูกติดตั้ง, และต้องการมันเพื่อให้โค้ดโมเดลเข้าถึงไซต์ในการตั้งค่า `hosts` ของคุณหรือบนเคอร์เนลเก่า. หากไม่มีแซนด์บ็อกซ์ที่ทำงาน, โค้ดโมเดลจะไม่ทำงาน (`PACWIZ_SANDBOX=off` รันโดยไม่มีแซนด์บ็อกซ์). บน Windows, การเข้าถึงไซต์ที่อนุญาตต้องการการยกเว้น loopback ครั้งเดียว, ซึ่งต้องผู้ดูแลระบบ. `pacwiz sandbox install` เลือกแซนด์บ็อกซ์ Windows ที่แข็งแรงกว่า, ของ Claude Code: มันขอสิทธิ์ผู้ดูแลระบบหนึ่งครั้ง, ดู [แซนด์บ็อกซ์](../../README.md#the-sandbox-on-windows). |
| **โมเดล** (เฉพาะคำถาม) | Ollama, บนเครื่องของคุณหรือเครื่องอื่น; หรือคีย์ API สำหรับ Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo แบบเปิดของ Amazon) หรือ OpenRouter; หรือ Claude Code. ตัวจัดการแพ็กเกจ, `repos`, `name`, `license`, `vulns` และ `db` ไม่ต้องการอะไร. |
| **ภาษา** (เฉพาะที่คุณใช้) | R 4.1+; Python 3.9+ (uv ทำให้การติดตั้งเร็วขึ้น); Node.js 22.6+ (TypeScript ทำงานโดยเนทีฟตั้งแต่ 22.6); Go; Rust; Java (JDK, สำหรับตัวแทนพร็อกซี่); Ruby. `git` สำหรับ `pacwiz repos`, `ssh` สำหรับ `--on`. |
| **ไคลเอนต์** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, แต่ละตัวมีโปรแกรม pacwiz บน `PATH`. |
| **การสร้างจากซอร์ส** | Rust 1.89+ (`cargo`), และ `git` หรือเครื่องมือดาวน์โหลด. |

`pacwiz doctor` บอกว่าเจออะไรบนเครื่องของคุณ.

## Install

macOS และ Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

ไม่มี curl? ทำแบบเดียวกันกับ wget (busybox ก็ใช้ได้เช่นกัน) และตัวติดตั้งจะดาวน์โหลดด้วย wget:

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

**ด้วยตนเอง, โดยไม่มีเครื่องมือดาวน์โหลดเลย:** ดึงไฟล์สำหรับระบบของคุณจาก [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) ในเบราว์เซอร์ (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` เป็นต้น), พร้อมกับ `.sha256` ของมัน, ตรวจสอบ (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` บน macOS, `Get-FileHash` บน Windows), ทำให้เป็นไฟล์ที่สามารถเรียกใช้ได้ (`chmod +x`) และวางไว้ใน `PATH` ของคุณเป็น `pacwiz`. แต่ละไฟล์ยังมีชุด Sigstore (`.sigstore.json`) สำหรับ `cosign verify-blob`.

**จากซอร์ส** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux และ Omarchy: PKGBUILD อยู่ใน [packaging/community/aur](../../packaging/community/aur). CI จะสร้างมัน, ติดตั้งและรันมันทุกครั้งที่มีการเปลี่ยนแปลง.

**สิ่งที่ตัวติดตั้งทำ.** แต่ละตัวจะดาวน์โหลดบิลด์สำหรับระบบของคุณและตรวจสอบ SHA-256 ก่อนติดตั้ง, และตรวจสอบลายเซ็น Sigstore ด้วยเมื่อ [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) ถูกติดตั้ง (`PACWIZ_REQUIRE_SIGNATURE=1` ทำให้ลายเซ็นเป็นสิ่งจำเป็น):
- macOS และ Linux: ไปยัง `~/.local/bin`;
- Windows: ไปยัง `%LOCALAPPDATA%\pacwiz\bin`, ซึ่งจะเพิ่มลงใน PATH ของคุณ.

ยังไม่มีการปล่อยเวอร์ชัน, ดังนั้นพวกเขาจึงใช้บิลด์ล่าสุดของสาขาหลัก.

**Sandbox ไม่ต้องการการติดตั้งใด ๆ** บน macOS, Windows หรือ Linux 6.2 ขึ้นไป, ที่ pacwiz ใช้ Landlock และ seccomp ของเคอร์เนลเอง. ติดตั้ง bubblewrap ด้วย (`apt install bubblewrap`, `dnf install bubblewrap` หรือ `pacman -S bubblewrap`): pacwiz ชอบใช้บน Linux, มันทำให้โค้ดโมเดลเข้าถึงไซต์ในการตั้งค่า `hosts` ของคุณ, และจำเป็นบนเคอร์เนลรุ่นเก่า. หากไม่มี sandbox ที่ทำงาน, โค้ดโมเดลจะไม่ทำงาน.

**เพื่อตรวจสอบว่า pacwiz สามารถใช้อะไรบนเครื่องของคุณ,** รัน `pacwiz doctor`.

**เพื่อลบการติดตั้ง,** ลบไฟล์ไบนารีและโฟลเดอร์ของมันหากคุณต้องการลบห้องทดลองและการตั้งค่าของคุณด้วย:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## หลังจากการปล่อยครั้งแรก

Nothing is published yet. Each release will go to these, from the release workflows in this repository (`release.yml`, `publish.yml`, which dry-run every channel before then):

| where | what | how you will install |
|---|---|---|
| GitHub Releases | โปรแกรมสำหรับทุกระบบ พร้อม SHA-256, ลายเซ็น Sigstore, SBOM และหลักฐาน SLSA | ตัวติดตั้งข้างต้น |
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
| T2 SDE | T2 Linux (แพคเกจกำลังเตรียมอยู่, เช่นเดียวกับของ noqtis, สำหรับมิเรอร์ T2 ที่ crimlab.dev และ noqtis.dev) | `t2 install pacwiz` |

## ตัวจัดการแพ็กเกจ (ไม่ต้องใช้โมเดล)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** ทำการรันคำสั่งอัปเดตของตัวจัดการแพ็กเกจเอง ทีละคำสั่ง ตัวจัดการที่ต้องการสิทธิ์ root จะถูกพิมพ์ให้คุณรัน ไม่เคยรันโดย pacwiz.

**`pacwiz repos`** อ่านสาขา, worktree, stash และไฟล์ที่ staged, เปลี่ยนแปลงและไม่ได้ติดตามของแต่ละสำเนา มันจะไม่ดึงข้อมูลเลยหากคุณไม่ได้ขอ (`pacwiz repos sync --apply`).

### เหมือนกัน แต่มีโมเดล

โมเดลก็มีเครื่องมือของตัวจัดการแพ็กเกจเช่นกัน: `find` (ค้นหาจากรีจิสทรี), `install`, `updates` (สิ่งที่ล้าสมัย), `update` และ `repos`. ถามด้วยคำพูดธรรมดา:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **ตำแหน่งที่การติดตั้งจะไป**. หากไม่มี `--here`, โมเดลจะติดตั้งลงในห้องทดลองของคำถาม และไลบรารีของคุณจะคงอยู่ตามเดิม. หากมี `--here`, มันจะติดตั้งในที่ที่แพ็กเกจมักอยู่, เช่นเดียวกับที่ `pacwiz add` ทำ.
- **สิ่งที่ต้องการการยืนยันของคุณ**. มันจะทำการอัปเดตเฉพาะเมื่อใช้ `--allow-update`, หรือหลังจากที่คุณตอบว่าใช่เมื่อมันถาม. แพ็กเกจที่ไม่มีอยู่จะถูกปฏิเสธ, และแพ็กเกจใหม่หรือที่ใช้ไม่บ่อยต้องการการยืนยันของคุณ.

## คำถามการวิจัย (ต้องใช้โมเดล)

เรียกใช้ `pacwiz setup` ครั้งเดียว. มันจะค้นหาสิ่งที่คุณมีอยู่แล้วและให้คุณเลือก:

- **Ollama on your machine.** ฟรีและเป็นส่วนตัว: ติดตั้ง [Ollama](https://ollama.com), แล้ว `ollama pull qwen3.5:4b`.
- **Ollama on another machine,** เช่น เซิร์ฟเวอร์ที่คุณเข้าถึงผ่าน SSH หรือ Tailscale: ตั้งค่า `OLLAMA_HOST` ให้กับมัน (`OLLAMA_HOST=myserver:11434`), หรือทำการส่งต่อพอร์ตด้วย `ssh -N -L 11434:localhost:11434 myserver` และใช้มันเหมือนเป็นเครื่องในเครื่อง.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **An API key** สำหรับ Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, โดยค่าเริ่มต้นคือ Ergo 1.0 ของ Amazon ที่เป็น open-weight เป็น `global.amazon.ergo-1.0`, พร้อมกับ `AWS_BEARER_TOKEN_BEDROCK` และ `AWS_REGION`) หรือ OpenRouter, หรือเซิร์ฟเวอร์ที่เข้ากันได้กับ OpenAI ใด ๆ. น้ำหนักเปิดของ Ergo (`Amazon-FMR/Ergo` บน Hugging Face) ที่ให้บริการโดย vLLM หรือ SGLang ทำงานผ่านเส้นทางที่เข้ากันได้กับ OpenAI. ตั้งชื่อโมเดลตามผู้ให้บริการ, เช่น `gemini:MODEL` สำหรับหนึ่งในโมเดลใหม่ของ Google.
- **Claude Code**, หากได้ติดตั้งไว้.

หากคุณใช้ Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI หรือ Antigravity, `pacwiz import` จะนำเข้ามา:
- บันทึกของพวกเขาเกี่ยวกับคุณ;
- เซิร์ฟเวอร์ MCP ของพวกเขา, รวมถึงเซิร์ฟเวอร์ที่เก็บไว้สำหรับโครงการหนึ่ง, ซึ่งจะเริ่มทำงานเฉพาะภายในโครงการนั้น;
- คีย์ API ของพวกเขา;
- โมเดลของพวกเขา.

pacwiz จะเสนอสิ่งนี้ในครั้งแรกที่คุณเปิดมัน, และจะบอกถึงสิ่งใหม่ใด ๆ ในภายหลัง.

จากนั้นถาม:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** แต่ละคำถามทำงานในห้องทดลอง: โฟลเดอร์ที่มีไลบรารีแพ็กเกจของตนเอง. มันเก็บโค้ด, ผลลัพธ์, ทุกขั้นตอนและการตัดสินใจทั้งหมดที่ทำเกี่ยวกับมัน.

**Commands for labs:**
- `pacwiz labs` แสดงรายการทั้งหมด.
- `pacwiz replay LAB` เรียกห้องทดลองอีกครั้งและรายงานว่ามีอะไรเปลี่ยนแปลง.

**Options:**
- `--allow-install` ให้โมเดลติดตั้งแพ็กเกจลงในห้องทดลอง.
- `--here` ใช้ R หรือ Python ของคุณเอง, โฟลเดอร์ปัจจุบัน, และไลบรารีที่คุณมักใช้.

**In the interactive screen,** โมเดลสามารถเริ่มผู้ช่วย (งานย่อย) ที่ทำงานพร้อมกัน, และคุณสามารถส่งคำถามไปยังพื้นหลังด้วย `/bg`. `/agents` แสดงรายการทุกอย่างที่กำลังทำงาน; ปุ่มลูกศรและ Enter จะเปิดหนึ่งรายการ.

**Long questions.** เมื่อคำถามมีหลายขั้นตอน, pacwiz จะเก็บการสนทนาภายในหน้าต่างบริบทของโมเดล, เช่นเดียวกับ Hermes และ Claude Code. ที่ 75% ของหน้าต่างมันจะตัดเอาต์พุตเครื่องมือเก่า, แล้วทำให้ส่วนกลางของการสนทนากระชับหากจำเป็น. คำถามของคุณและขั้นตอนล่าสุดจะถูกเก็บไว้เสมอ.

## From other agents

pacwiz ยังเป็นเซิร์ฟเวอร์ MCP อีกด้วย ดังนั้นเอเจนต์อื่น ๆ สามารถใช้เครื่องมือของมัน (ค้นหาแพคเกจ, อ่านเอกสาร, รันโค้ดในห้องทดลองที่แยก sandbox, ค้นหาการอัปเดต, เปรียบเทียบรีโพซิทอรี) วิธีของแต่ละเอเจนต์ในการเพิ่ม pacwiz:

| เอเจนต์ | เพิ่ม pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

แต่ละอันนี้รัน `pacwiz serve`, ดังนั้นโปรแกรม pacwiz ต้องถูกติดตั้งก่อน.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` รู้จัก 38 เอเจนต์และที่แต่ละอันเก็บการตั้งค่า MCP ของมันบน Linux, macOS และ Windows: Claude Code และ Claude Desktop, Codex, Cursor, VS Code (และ Copilot ในนั้น), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf และ Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio และอื่น ๆ (รายการตาม [REA](https://github.com/morluto/rea)'s catalogue). เมื่อเอเจนต์มีคำสั่งของตนเองสำหรับสิ่งนี้ (`claude mcp add`, `codex mcp add`, `code --add-mcp`) จะใช้ค่านั้น; หากไม่มีก็ให้ไฟล์การตั้งค่าของเอเจนต์เพิ่มรายการเดียวสำหรับ pacwiz ในรูปแบบของไฟล์นั้นเอง โดยคงการตั้งค่าอื่นทั้งหมดไว้และบันทึกสำเนาไฟล์เก่าไว้ข้าง ๆ (`FILE.pacwiz-backup`). ไฟล์การตั้งค่าที่มีคอมเมนต์จะไม่ถูกแก้ไข, และ pacwiz จะพิมพ์รายการที่ต้องเพิ่มด้วยมือ. `--dry-run` แสดงว่ามีอะไรเปลี่ยนแปลง.

คำสั่งที่เขียนคือเส้นทางเต็มของ pacwiz, เนื่องจากแอปที่เปิดจาก dock หรือเมนูจะไม่เห็น `PATH` ของเชลล์คุณ; `--use-path` จะเขียน `pacwiz` ธรรมดาแทน, สำหรับ pacwiz ที่ย้ายที่อยู่ (เช่น version manager). ทำด้วยมือก็เหมือนกัน:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**การเชื่อมต่อเพิ่มเติม:**
- `pacwiz call TOOL JSON` รันเครื่องมือหนึ่งและพิมพ์ผลลัพธ์.
- `pacwiz bridge` รันเครื่องมือของเซสชัน Claude Managed Agents บนเครื่องของคุณ.

## From R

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

โมเดลอาจทำผิดพลาดได้ และอาจถูกหลอกโดยข้อความที่มันอ่าน pacwiz จำกัดสิ่งที่โค้ดของมันทำได้ในทุกกรณี

- **พื้นที่แซนด์บ็อกซ์.** โค้ดที่โมเดลเขียนจะทำงานใน sandbox ของระบบปฏิบัติการ:
  - Seatbelt บน macOS, AppContainer บน Windows (หรือ ตามเลือก, sandbox ด้านล่าง), และบน Linux ใช้ bubblewrap, หรือ Landlock พร้อม seccomp (Linux 6.2 ขึ้นไป) หากไม่มี; หากไม่มี sandbox โค้ดของโมเดลจะไม่ทำงาน;
  - มันสามารถเขียนได้เฉพาะใน lab ของมัน;
  - มันไม่สามารถอ่าน `~/.ssh`, การเข้าสู่ระบบคลาวด์, โปรไฟล์เบราว์เซอร์ หรือ `keys.env`;
  - สภาพแวดล้อมของมันไม่มีคีย์, โทเคน หรือรหัสผ่านใดๆ.

<a id="the-sandbox-on-windows"></a>บน Windows, `pacwiz sandbox install` เลือก sandbox ของ [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), ตัวที่ Claude Code ใช้, รวมอยู่ใน pacwiz. โค้ดของโมเดลจากนั้นทำงานในฐานะบัญชีท้องถิ่นของตนเอง, ภายใต้โทเคนที่จำกัดการเขียน, และ Windows Filtering Platform ทำให้บัญชีนั้นเข้าถึงได้เฉพาะพร็อกซีของ pacwiz, ดังนั้นเครือข่ายจะเป็นไซต์ใน `hosts` เท่านั้นและไม่มีอื่นใด. โปรไฟล์ของคุณยังคงปิดอยู่. การติดตั้งเป็นระดับเครื่อง, ขอสิทธิ์ผู้ดูแลระบบครั้งเดียว, และแชร์กับ sandbox-runtime เมื่อมันถูกติดตั้งเช่นกัน; sandbox-runtime เรียกการสนับสนุน Windows ของมันว่า alpha. `pacwiz sandbox off` กลับไปที่ AppContainer, `pacwiz sandbox uninstall` ลบการติดตั้ง, `pacwiz sandbox status` แสดงมัน.
- **เครือข่าย.** ปิดอยู่เว้นแต่คุณระบุไซต์ในการตั้งค่า `hosts`.
- **คีย์ API.** คีย์ที่คุณอนุญาตให้ใช้กับไซต์จะถูกสลับเข้ามาเฉพาะเมื่อไปยังไซต์นั้นเท่านั้น, และเฉพาะในคำขอที่อ่านเท่านั้น. โค้ดจะเห็นเป็นตัวแทน.
- **การอนุมัติ.** ขั้นตอนที่ลบไฟล์, อ่านข้อมูลรับรอง, ติดตั้งแพ็กเกจใหม่หรือที่ใช้ไม่บ่อย, หรือใช้เครื่องมือของเซิร์ฟเวอร์ MCP อื่นจะรอการยืนยันของคุณ. แพ็กเกจที่ไม่มีอยู่จะถูกปฏิเสธ.
- **ข้อความจากภายนอก.** ไฟล์, หน้าเว็บและผลลัพธ์ของเครื่องมือจะถูกทำความสะอาดจากอักขระที่ซ่อนอยู่และตรวจสอบคำสั่งที่แทรกเข้ามา. สิ่งที่พบจะถูกแสดงให้คุณและทำเครื่องหมายให้โมเดล.
- **บันทึก.** `decisions.jsonl` ของแต่ละ lab บันทึกสิ่งที่ได้รับอนุญาตและที่ถูกปฏิเสธ.
- **ตรวจสอบการตั้งค่าของคุณ.** `pacwiz audit` แสดงรายการการตั้งค่าใดๆ ที่อาจเปิดช่องโหว่, และสิ่งที่ระบบป้องกันได้หยุดไว้จนถึงตอนนี้.

[THREATS.md](../../THREATS.md) อธิบายวิธีที่เครื่องมือ AI สามารถทำอันตรายได้ที่ทราบทั้งหมดและสิ่งที่ pacwiz ทำเพื่อจัดการ. [SECURITY.md](../../SECURITY.md) บอกวิธีรายงานปัญหา.

## การตั้งค่า

`pacwiz config` แสดงรายการการตั้งค่าทั้งหมดพร้อมตัวแปรสภาพแวดล้อมและค่าเริ่มต้น. `pacwiz config set KEY VALUE` บันทึกหนึ่งรายการ.

| การตั้งค่า | ทำอะไร |
|---|---|
| `model` | โมเดลที่ใช้ |
| `approvals` | `ask` (ทุกขั้นตอน), `auto` (เฉพาะขั้นตอนที่เสี่ยง), `off` |
| `hosts` | ไซต์ที่โค้ดโมเดลอาจเข้าถึง, เช่น `pypi.org,cran.r-project.org` |
| `keyhosts` | คีย์ใดอาจไปยังไซต์ใด (`NAME=host`; `NAME:write=host` ให้เขียนได้) |
| `ctx` | หน้าต่างบริบทของโมเดล, หน่วยโทเคน |
| `steps` | จำนวนรอบสูงสุดที่คำถามอาจใช้ (ค่าเริ่มต้นคือ 25) |
| `max_tokens` | ขีดจำกัดโทเคนต่อคำถาม; ปิดโดยค่าเริ่มต้น |

คีย์อยู่ใน `keys.env` ในโฟลเดอร์ของ pacwiz, สามารถอ่านได้โดยคุณเท่านั้น.

## เกณฑ์การวัดและการทดสอบ

- [BENCH.md](../../BENCH.md): ความเร็ว, ขนาดและเวลาในการติดตั้ง, วัดโดยสคริปต์ใน `bench/`. เวิร์กโฟลว์ `bench` รายคืนจะสร้างมันใหม่: แต่ละครั้งที่รันจะแสดงตารางใหม่บนหน้าสรุปและเก็บเป็นศิลปวัตถุ `bench` ของมัน.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex และ Hermes ตอบคำถามเดียวกันบนโมเดลเดียวกัน.
- [bench/redteam](../../bench/redteam): การโจมตีแบบฉีด 12 รายการที่ซ่อนอยู่ในไฟล์ข้อมูล, รันผ่านโมเดลจริง.
- `core/tests/breach.sh` ทำงานบนทุกการ push, บน Linux, macOS และ Windows. มันตรวจสอบว่าโค้ดสามารถเข้าถึงอะไรได้บ้างหากโมเดลถูกหลอก: ไฟล์, ข้อมูลประจำตัว, กุญแจ, เครือข่าย.

## คลังข้อมูล

| โฟลเดอร์ | เนื้อหา |
|---|---|
| `core/` | โปรแกรม pacwiz (Rust) |
| `r/`, `clients/` | ไคลเอนต์ R และไคลเอนต์สำหรับภาษาอื่น ๆ |
| `bench/` | การทดสอบประสิทธิภาพ |
| `.github/workflows/` | CI: Linux, macOS และ Windows บน x86 และ ARM, FreeBSD, OpenBSD และ NetBSD, ระบบจัดจำหน่าย Linux จำนวนเก้า (รวมถึง Wolfi), fuzzing, CodeQL, sanitizers |

เอกสาร: https://pacwiz.crimlab.dev

## การอ้างอิง pacwiz

ใช้ปุ่ม “Cite this repository” ของ GitHub ซึ่งอ่านว่า [CITATION.cff](../../CITATION.cff). มันให้การอ้างอิงสำหรับ pacwiz และแสดงรายการ benchmark ใต้ส่วนอ้างอิงหากคุณใช้ผลลัพธ์ของพวกเขา

## ใบอนุญาต

- **ซอฟต์แวร์** มีลิขสิทธิ์ (c) 2026 Vansh Singh Ruhela (rootcoder007) และได้รับอนุญาตภายใต้ any of the [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), at your option (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contributions are taken under all three.
- **ผลการทดสอบและข้อมูล** (`BENCH.md` และคำถาม, ข้อมูลและผลลัพธ์ใน `bench/accuracy/` และ `bench/redteam/`) ได้รับอนุญาตภายใต้ [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). คุณสามารถนำกลับมาใช้ใหม่ได้หากให้เครดิต "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" และแบ่งปันสิ่งที่คุณทำจากข้อมูลเหล่านั้นในลักษณะเดียวกัน. ดู [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` แสดงรายการไฟล์อย่างแม่นยำ.
