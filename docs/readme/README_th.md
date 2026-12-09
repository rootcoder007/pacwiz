<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · **ไทย** · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> ไทย: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz ติดตั้งและอัปเดตแพ็กเกจสำหรับเจ็ดภาษา, ติดตามสำเนาของที่เก็บ git ของคุณ, และหากคุณให้โมเดลกับมัน, มันจะตอบคำถามการวิจัยโดยการรันโค้ดใน sandbox.

ตัวจัดการแพ็กเกจทำงานได้ด้วยตนเอง, ไม่ต้องใช้ AI. หากมีโมเดล, คุณยังสามารถสั่งด้วยคำพูดธรรมดาได้: ติดตั้งแพ็กเกจเหล่านี้, สิ่งที่ล้าสมัยคืออะไร, อัปเดตผู้จัดการเหล่านี้.

## การแผ่กระจายของที่เก็บข้อมูล และสิ่งที่ pacwiz ทำเกี่ยวกับมัน

เอเจนต์ที่เขียนโค้ดทำการโคลน, คัดลอกและเพิ่ม worktrees อย่างอิสระ, ทำให้โครงการเดียวกันกระจายอยู่ในหลายโฟลเดอร์และหลายเครื่อง. บนแล็ปท็อปที่พัฒนา pacwiz, พบ `pacwiz repos` เมื่อวันที่ 2026-12-09:

| | |
|---|---|
| โครงการ | 49 |
| สำเนาของโครงการ (โคลน, โฟลเดอร์ที่คัดลอก, worktrees) | 258 |
| worktrees | 151 |
| จำนวนสำเนาสูงสุดของโครงการหนึ่ง | 60 |
| สำเนาที่มีคอมมิตที่ไม่เคยถูกผลัก | 104 |
| สำเนาที่ล้าหลังจาก remote | 128 |
| สำเนาสำรองที่ไม่มีสิ่งใดที่สำคัญขาดหายจากสำเนาหลัก | 83 |

- `pacwiz repos` จัดกลุ่มทุกสำเนาตามคอมมิตแรก, ตั้งชื่อสำเนาหลัก, และบอกสำหรับแต่ละสำเนาว่าเป็นเวอร์ชันปัจจุบัน, ล้าหลัง, มีคอมมิตที่ยังไม่ได้ผลักหรือไฟล์ที่เปลี่ยนแปลง, หรือเป็นสำเนาสำรอง  
- `pacwiz repos check --push` คืนค่าออก 1 ในสำเนาที่เสี่ยงต่อการผลัก, และ `pacwiz repos guard` ติดตั้งการตรวจสอบนั้นเป็น pre‑push hook; `pacwiz repos check hook` ทำเช่นเดียวกันสำหรับ Claude Code hook, ทำให้เอเจนต์หยุดก่อนที่จะผลักจากสำเนาที่ล้าสมัย  
- `pacwiz repos sync --apply` ทำ fast‑forward ให้สำเนาหลัก; `pacwiz repos tidy --apply` ย้ายสำเนาสำรองไปยังห้องเก็บของและไม่ลบเลย  
- `pacwiz repos --on laptop,server` ทำเช่นเดียวกันข้ามเครื่องผ่าน ssh  
- โมเดลมีมันเป็นเครื่องมือ `repos`, และเรียกใช้ก่อนทำคอมมิตหรือผลักเมื่อไม่แน่ใจว่าโฟลเดอร์ใดเป็นที่เก็บข้อมูลจริง

## Usages

- **ตั้งค่าโครงการในหลายภาษาพร้อมกัน.** `pacwiz add fixest pypi:polars npm:typescript` ติดตั้งแต่ละแพคเกจในตำแหน่งที่ภาษานั้นคาดหวัง พร้อมกับการพึ่งพา
- **ทำให้เครื่องทั้งหมดเป็นรุ่นล่าสุด.** `pacwiz up` ตรวจสอบกับผู้จัดการแพคเกจ 24 ตัวที่รู้ว่าอะไรล้าสมัย (Homebrew, apt, apk, npm, uv, cargo, R, winget และ Scoop เป็นต้น) และตรวจสอบการโคลน git และการติดตั้งจาก GitHub ที่ไม่มีผู้จัดการใดติดตาม. `pacwiz up --apply` อัปเดตพวกมัน
- **หยุดทำงานในสำเนารีโพซิทอรีที่ผิด.** เมื่อโครงการเดียวกันถูกโคลนในหลายที่, `pacwiz repos` บอกว่าตัวใดเป็นสำเนาปัจจุบันและตัวใดล้าหลังหรือมีงานที่ยังไม่ได้ผลัก. `pacwiz repos guard` เพิ่มการตรวจสอบที่หยุดการผลักจากสำเนาที่เก่า. `pacwiz repos --on laptop,server` เปรียบเทียบสำเนาบนเครื่องหลายเครื่องผ่าน ssh และบอกว่าเครื่องใดมีรุ่นใหม่ที่สุด
- **ตรวจสอบข้ออ้างสถิติด้วยโค้ดจริง.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ให้โมเดลรันทั้งสองและตอบด้วยตัวเลขและโค้ดที่สร้างผลลัพธ์นั้น. ทุกขั้นตอนถูกบันทึกไว้, และ `pacwiz replay` รันอีกครั้งหลังจากอัปเดตแพคเกจเพื่อแสดงว่ามีอะไรเปลี่ยนแปลง
- **มอบสภาพแวดล้อมให้ผู้ตรวจสอบ ไม่ใช่แค่คำตอบ.** `pacwiz export LAB` บันทึกทุกขั้นตอนของคำถามที่โหลด, พร้อมเวอร์ชันที่แน่นอน (`renv.lock`, `requirements.txt`, `package.json`), ขั้นตอนเอง, `run.sh` และ Dockerfile, เพื่อให้ผลลัพธ์สามารถสร้างใหม่และรันซ้ำได้โดยไม่ต้องใช้ pacwiz
- **วิเคราะห์ไฟล์ข้อมูลโดยไม่ต้องมอบเครื่องของคุณให้โมเดล.** `pacwiz aye --data survey.csv "..."` รันโค้ดของโมเดลใน sandbox: มันเขียนได้เฉพาะในห้องทดลองของมัน, ไม่สามารถอ่านข้อมูลประจำตัวของคุณ, และไม่เข้าถึงเว็บไซต์ใดที่คุณไม่ได้อนุญาต
- **ตรวจสอบชื่อก่อนเผยแพร่.** `pacwiz name mylib` สอบถาม 33 รีจิสทรีและการแจกจ่ายพร้อมกัน (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub และอื่น ๆ) และบอกว่าชื่อถูกใช้ที่ไหนและว่างที่ไหน. รีจิสทรีที่ไม่ตอบจะถูกรายงานว่าไม่ตอบ, ไม่ใช่ว่าว่าง
- **อ่านฐานข้อมูลใด ๆ.** `pacwiz db TARGET` แสดงรายการ, อธิบายและสอบถาม SQLite, PostgreSQL, MySQL และ MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, ไฟล์ Parquet/CSV/JSON และ ArcticDB, แต่ละตัวผ่านไดรเวอร์ของมัน, แบบอ่านอย่างเดียว, ใน sandbox; โมเดลจะได้รับผลเช่นเดียวกับเครื่องมือฐานข้อมูล. DuckDB ทำหน้าที่แทน PostgreSQL และ MySQL เมื่อไดรเวอร์ของพวกมันไม่สามารถติดตั้งได้
- **ใช้จากโปรแกรมแก้ไขของคุณ.** `pacwiz editor install nvim` เพิ่ม :Pacwiz (ถามพร้อมการเลือก), :PacwizRun (บัฟเฟอร์ในห้องทดลอง sandbox) และรายงานไปยัง Neovim; `pacwiz editor install obsidian VAULT` ให้โน้ต Obsidian ถาม pacwiz และรันบล็อกโค้ดของมัน, คำตอบจะถูกเก็บไว้ในโน้ต
- **แก้ไขช่องโหว่ที่รู้จักก่อนส่ง.** `pacwiz vulns` ตรวจสอบทุกการพึ่งพา (Rust, npm, R, Python, Go) กับ OSV.dev, ซึ่งรวบรวมคำแนะนำจาก GitHub, CVE ของ NVD และฐานข้อมูลของแต่ละระบบนิเวศ, แล้วรายงานแต่ละรายการพร้อม CVE, ความรุนแรง, CWE, ว่ามีความเสี่ยงให้ผู้โจมตีรันโค้ด (RCE) หรือไม่, และเวอร์ชันที่แก้ไข. `pacwiz vulns --fix` ติดตั้งเวอร์ชันเหล่านั้นด้วยเครื่องมือของโครงการเอง (ในสภาพแวดล้อมของโครงการ, ไม่ใช่ระบบของคุณ) และตรวจสอบอีกครั้งจนไม่มีอะไรเหลือ. มันจะออกด้วยค่าไม่ศูนย์เมื่อยังมีช่องโหว่เหลือ, เพื่อให้ CI สามารถตรวจสอบได้; โมเดลถือว่าเป็นเครื่องมือ vulns. “Known” หมายถึงที่เผยแพร่แล้ว: ข้อบกพร่องที่ไม่มีใครรายงานจะไม่อยู่ในฐานข้อมูลใด ๆ
- **ตรวจสอบใบอนุญาตที่คุณพึ่งพา.** `pacwiz license` อ่านใบอนุญาตของทุกการพึ่งพา (Rust, npm, R, Python), บอกว่าใบอนุญาตใดเข้ากับใบอนุญาตของคุณ, ใบใดจะทำให้โปรแกรมทั้งหมดอยู่ภายใต้ GPL, ใบใดขัดแย้ง, และใบใดที่คุณสามารถใช้ได้; `pacwiz license Apache-2.0 in GPL-2.0-only` ตอบคำถามหนึ่งข้อ. มันจะออกด้วยค่าไม่ศูนย์เมื่อมีความขัดแย้ง, เพื่อให้ CI สามารถตรวจสอบได้. มันอ่านชื่อใบอนุญาต, ไม่ใช่เนื้อหา: มันหาคำถาม, ไม่ใช่คำแนะนำทางกฎหมาย
- **มอบเครื่องมือเดียวกันให้กับเอเจนต์อื่นอย่างปลอดภัย.** `pacwiz serve` ให้เครื่องมือของ pacwiz แก่ Claude Code, Codex, Cursor และลูกค้า MCP ใด ๆ, พร้อม sandbox เดียวกันและการตรวจสอบเดียวกันสำหรับข้อความจากภายนอก

## ติดตั้ง

macOS และ Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux และ Omarchy: PKGBUILD อยู่ใน [packaging/community/aur](../../packaging/community/aur). CI สร้างมัน, ติดตั้งมันและรันมันทุกครั้งที่มีการเปลี่ยนแปลง, และมันจะไปยัง AUR กับการปล่อยครั้งแรก (`yay -S pacwiz` ต่อมา).

**สิ่งที่ตัวติดตั้งทำ** แต่ละตัวจะดาวน์โหลดบิลด์สำหรับระบบของคุณและตรวจสอบ SHA-256 ก่อนทำการติดตั้งมัน:
- macOS และ Linux: ไปยัง `~/.local/bin`;
- Windows: ไปยัง `%LOCALAPPDATA%\pacwiz\bin`, ซึ่งจะเพิ่มลงใน PATH ของคุณ.

ยังไม่มีการปล่อยเวอร์ชัน, ดังนั้นพวกเขาจึงใช้บิลด์ล่าสุดของสาขาหลัก.

**Sandbox ไม่ต้องการการติดตั้งใด ๆ** บน macOS, Windows หรือ Linux 5.13 ขึ้นไป. บน Linux, pacwiz ใช้ Landlock และ seccomp ของเคอร์เนลเอง. ติดตั้ง bubblewrap ด้วย (`apt install bubblewrap`, `dnf install bubblewrap` หรือ `pacman -S bubblewrap`) หากโค้ดโมเดลควรเข้าถึงไซต์ในการตั้งค่า `hosts` ของคุณ, หรือหากเคอร์เนลของคุณเก่ากว่า.

**เพื่อตรวจสอบว่า pacwiz สามารถใช้อะไรบนเครื่องของคุณ**, รัน `pacwiz doctor`.

**เพื่อลบการติดตั้ง**, ลบไบนารีและโฟลเดอร์ของมันหากคุณต้องการลบห้องทดลองและการตั้งค่าของคุณด้วย:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## ตัวจัดการแพคเกจ (ไม่ต้องใช้โมเดล)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** ทำการเรียกใช้คำสั่งอัปเดตของตัวจัดการแพคเกจเอง ทีละหนึ่งคำสั่ง ตัวจัดการที่ต้องการสิทธิ์ root จะถูกพิมพ์ออกมาให้คุณรัน ไม่เคยรันโดย pacwiz

**`pacwiz repos`** อ่านสาขา, worktree, stash และไฟล์ที่อยู่ในสถานะ staged, changed และ untracked ของแต่ละสำเนา มันจะไม่ดึงข้อมูลใด ๆ เว้นแต่คุณจะขอ (`pacwiz repos sync --apply`)

### เหมือนเดิม แต่มีโมเดล

โมเดลก็มีเครื่องมือของตัวจัดการแพคเกจเช่นกัน: `find` (ค้นหาจากรีจิสทรี), `install`, `updates` (สิ่งที่ล้าสมัย), `update` และ `repos`. ถามด้วยคำพูดธรรมดา:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **ตำแหน่งที่การติดตั้งจะไป.** หากไม่มี `--here` โมเดลจะติดตั้งลงในห้องทดลองของคำถาม และไลบรารีของคุณจะคงอยู่ตามเดิม หากมี `--here` จะติดตั้งในตำแหน่งที่แพคเกจมักจะอยู่ เช่นเดียวกับที่ `pacwiz add` ทำ
- **สิ่งที่ต้องการการยืนยันของคุณ.** มันจะทำการอัปเดตเฉพาะเมื่อใช้ `--allow-update` หรือหลังจากที่คุณตอบว่าใช่เมื่อมันถามเท่านั้น แพคเกจที่ไม่มีอยู่จะถูกปฏิเสธ และแพคเกจใหม่หรือที่ใช้ได้น้อยจะต้องได้รับการยืนยันจากคุณ

## คำถามการวิจัย (ต้องการโมเดล)

Run `pacwiz setup` once. It looks for what you already have and lets you choose:

- **Ollama บนเครื่องของคุณ.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama บนเครื่องอื่น,** such as a server you reach by SSH or Tailscale: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), or forward the port with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **โมเดลคลาวด์ของ Ollama** (`ollama-cloud:NAME`).
- **คีย์ API** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) or OpenRouter, or any OpenAI‑compatible server. Name a model after the provider, such as `gemini:MODEL` for one of Google's newer models.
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

pacwiz ยังเป็นเซิร์ฟเวอร์ MCP อีกด้วย ดังนั้นเอเจนต์อื่นจึงสามารถใช้เครื่องมือของมัน (ค้นหาแพ็กเกจ, อ่านเอกสาร, รันโค้ดในห้องทดลองที่แยกสภาพแวดล้อม, ค้นหาการอัปเดต, เปรียบเทียบรีโพซิทอรี):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**การเชื่อมต่อเพิ่มเติม:**
- `pacwiz call TOOL JSON` รันเครื่องมือหนึ่งและพิมพ์ผลลัพธ์
- `pacwiz bridge` รันเครื่องมือของเซสชัน Claude Managed Agents บนเครื่องของคุณ

## From R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

มีไคลเอนต์สำหรับ Python, Go, TypeScript, Java, C++ และ Rust ใน `clients/`. แต่ละตัวมีคู่มือ พร้อมคู่มือเริ่มต้นใช้งานและหน้าสำหรับทุกการเรียก: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## ความปลอดภัย

โมเดลอาจทำผิดพลาดได้ และอาจถูกหลอกโดยข้อความที่มันอ่าน pacwiz จำกัดสิ่งที่โค้ดของมันสามารถทำได้ในทุกกรณี  

- **สภาพแวดล้อมแซนด์บ็อกซ์.** โค้ดที่โมเดลเขียนทำงานในแซนด์บ็อกซ์ของระบบปฏิบัติการ:  
  - Seatbelt บน macOS, AppContainer บน Windows, และบน Linux ใช้ Landlock พร้อม seccomp (bubblewrap เมื่อโค้ดอาจเข้าถึงไซต์ที่อนุญาต, หรือเคอร์เนลเก่ากว่า 5.13);  
  - มันสามารถเขียนได้เฉพาะในห้องทดลองของมันเท่านั้น;  
  - มันไม่สามารถอ่าน `~/.ssh`, การเข้าสู่ระบบคลาวด์, โปรไฟล์เบราว์เซอร์ หรือ `keys.env`;  
  - สภาพแวดล้อมของมันไม่มีคีย์, โทเคน หรือรหัสผ่านใดๆ  
- **เครือข่าย.** ปิดอยู่ยกเว้นคุณระบุไซต์ในการตั้งค่า `hosts`  
- **API keys.** คีย์ที่คุณอนุญาตให้กับไซต์จะถูกสลับเข้าไปเฉพาะในเส้นทางไปยังไซต์นั้นและเฉพาะในคำขอที่อ่านเท่านั้น โค้ดจะเห็นเป็นตัวแทน  
- **การอนุมัติ.** ขั้นตอนที่ลบไฟล์, อ่านข้อมูลรับรอง, ติดตั้งแพ็กเกจใหม่หรือที่ใช้ไม่บ่อย, หรือใช้เครื่องมือของเซิร์ฟเวอร์ MCP ตัวอื่นจะรอการยืนยันของคุณ แพ็กเกจที่ไม่มีอยู่จะถูกปฏิเสธ  
- **ข้อความจากภายนอก.** ไฟล์, หน้าเว็บและผลลัพธ์ของเครื่องมือจะถูกทำความสะอาดจากอักขระที่ซ่อนอยู่และตรวจสอบคำสั่งที่แทรกเข้ามา สิ่งที่พบจะถูกแสดงให้คุณและทำเครื่องหมายสำหรับโมเดล  
- **บันทึก.** `decisions.jsonl` ของแต่ละห้องทดลองบันทึกสิ่งที่ได้รับอนุญาตและที่ถูกปฏิเสธ  
- **ตรวจสอบการตั้งค่าของคุณเอง.** `pacwiz audit` แสดงรายการการตั้งค่าที่อาจเปิดช่องโหว่และสิ่งที่ระบบป้องกันได้หยุดจนถึงตอนนี้  

[THREATS.md](../../THREATS.md) ไปผ่านแต่ละวิธีที่ทราบว่ามี AI tool สามารถทำอันตรายได้และ pacwiz ทำอย่างไรกับมัน. [SECURITY.md](../../SECURITY.md) บอกวิธีรายงานปัญหา.

## การตั้งค่า

`pacwiz config` แสดงรายการการตั้งค่าทั้งหมดพร้อมตัวแปรสภาพแวดล้อมและค่าเริ่มต้น. `pacwiz config set KEY VALUE` บันทึกหนึ่งรายการ.

| การตั้งค่า | ทำอะไร |
|---|---|
| `model` | โมเดลที่ใช้ |
| `approvals` | `ask` (ทุกขั้นตอน), `auto` (เฉพาะขั้นตอนที่เสี่ยง), `off` |
| `hosts` | ไซต์ที่โค้ดโมเดลอาจเข้าถึง, เช่น `pypi.org,cran.r-project.org` |
| `keyhosts` | คีย์ใดอาจไปยังไซต์ใด (`NAME=host`; `NAME:write=host` ให้เขียนได้) |
| `ctx` | หน้าต่างบริบทของโมเดล, เป็นโทเคน |
| `steps` | จำนวนรอบสูงสุดที่คำถามอาจใช้ (ค่าเริ่มต้น 25) |
| `max_tokens` | ขีดจำกัดโทเคนต่อคำถาม; ปิดโดยค่าเริ่มต้น |

คีย์อยู่ใน `keys.env` ในโฟลเดอร์ของ pacwiz, สามารถอ่านได้โดยคุณเท่านั้น.

## เกณฑ์การวัดและการทดสอบ

- [BENCH.md](../../BENCH.md): ความเร็ว, ขนาดและเวลาในการติดตั้ง, วัดโดยสคริปต์ใน `bench/` และอัปเดตหลังจากการ push ทุกครั้งไปยัง main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex และ Hermes ตอบคำถามเดียวกันบนโมเดลเดียวกัน.
- [bench/redteam](../../bench/redteam): การโจมตีแบบ injection จำนวนสิบสองแบบที่ซ่อนอยู่ในไฟล์ข้อมูล, รันผ่านโมเดลจริง.
- `core/tests/breach.sh` ทำงานบนทุกการ push, บน Linux, macOS และ Windows. มันตรวจสอบว่าโค้ดสามารถเข้าถึงอะไรได้บ้างหากโมเดลถูกหลอก: ไฟล์, ข้อมูลประจำตัว, คีย์, เครือข่าย.

## ที่เก็บข้อมูล

| โฟลเดอร์ | เนื้อหา |
|---|---|
| `core/` | โปรแกรม pacwiz (Rust) |
| `r/`, `clients/` | ไคลเอนต์ R และไคลเอนต์สำหรับภาษาอื่น ๆ |
| `bench/` | การทดสอบประสิทธิภาพ |
| `.github/workflows/` | CI: Linux, macOS และ Windows บน x86 และ ARM, FreeBSD, OpenBSD และ NetBSD, การแจกจ่าย Linux ทั้ง 9 ตัว (รวมถึง Wolfi), การ fuzzing, CodeQL, ตัวตรวจสอบความปลอดภัย |

เอกสาร: https://pacwiz.crimlab.dev

## การอ้างอิง pacwiz

ใช้ปุ่ม “Cite this repository” ของ GitHub ซึ่งอ่านว่า [CITATION.cff](../../CITATION.cff). มันให้การอ้างอิงสำหรับ pacwiz และแสดงรายการ benchmark ภายใต้ส่วนอ้างอิง หากคุณใช้ผลลัพธ์ของพวกเขา.

## ใบอนุญาต

- **The software** เป็นลิขสิทธิ์ (c) 2026 Vansh Singh Ruhela (rootcoder007) และได้รับอนุญาตภายใต้หนึ่งใน [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), ตามที่คุณเลือก (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). การมีส่วนร่วมจะถือว่าอยู่ภายใต้ทั้งสาม.
- **The benchmark results and data** (`BENCH.md` และคำถาม, ข้อมูลและผลลัพธ์ใน `bench/accuracy/` และ `bench/redteam/`) ได้รับอนุญาตภายใต้ [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). คุณสามารถนำกลับมาใช้ใหม่ได้หากให้เครดิต "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" และแบ่งปันสิ่งที่คุณสร้างจากมันในลักษณะเดียวกัน. ดู [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` รายการไฟล์อย่างแม่นยำ.
