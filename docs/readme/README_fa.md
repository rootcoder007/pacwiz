<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · **فارسی** · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> فارسی: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source bdf8150fdd22c509 -->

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

pacwiz بسته‌ها را برای هفت زبان نصب و به‌روزرسانی می‌کند، نسخه‌های کپی‌شده مخازن گیت شما را ردیابی می‌کند و اگر مدلی به آن بدهید، با اجرای کد در یک سندباکس به سؤالات پژوهشی پاسخ می‌دهد.

مدیر بسته به‌تنهایی کار می‌کند، بدون هوش مصنوعی. با یک مدل، می‌توانید به‌صورت متنی نیز از آن بخواهید: این بسته‌ها را نصب کن، چه چیزی به‌روز نیست، این مدیرها را به‌روزرسانی کن.

## Repository sprawl, and what pacwiz does about it

Coding agents clone, copy and add worktrees freely, and the same project ends up in many folders and on several machines. On the laptop pacwiz is developed on, `pacwiz repos` found, on 2026-12-09:

| | |
|---|---|
| پروژه‌ها | 49 |
| نسخه‌های آن‌ها (کلون‌ها، پوشه‌های کپی‌شده، worktreeها) | 258 |
| worktreeها | 151 |
| بیشترین تعداد نسخه از یک پروژه | 60 |
| نسخه‌هایی که commitهایی دارند که هرگز push نشده‌اند | 104 |
| نسخه‌هایی که نسبت به remote عقب هستند | 128 |
| نسخه‌های اضافی، که هیچ‌چیزی نسبت به نسخه اصلی ندارند | 83 |

Work done in a copy that is behind can undo, on push, work already on GitHub; work left in a spare copy is easy to lose. pacwiz keeps this in hand:

- `pacwiz repos` هر نسخه را بر اساس اولین commit آن گروه‌بندی می‌کند، نسخه اصلی را نامگذاری می‌کند، و برای هر کدام می‌گوید که آیا فعلی است، عقب مانده، commitهای نپوشیده یا فایل‌های تغییر یافته دارد، یا اضافی است.
- `pacwiz repos check --push` در نسخه‌ای که push کردن از آن خطرناک است، کد خروج 1 می‌دهد، و `pacwiz repos guard` این بررسی را به عنوان یک pre‑push hook نصب می‌کند؛ `pacwiz repos check hook` برای یک hook در Claude Code نیز همین کار را انجام می‌دهد، بنابراین یک عامل قبل از push از یک نسخه قدیمی متوقف می‌شود.
- `pacwiz repos sync --apply` نسخه‌های اصلی را fast‑forward می‌کند؛ `pacwiz repos tidy --apply` نسخه‌های اضافی را به یک انبار منتقل می‌کند و هرگز حذف نمی‌کند.
- `pacwiz repos --on laptop,server` همین کار را بین ماشین‌ها، از طریق ssh انجام می‌دهد.
- مدل این را به عنوان ابزار `repos` دارد و قبل از commit یا push، وقتی مطمئن نیست کدام پوشه مخزن واقعی است، آن را فراخوانی می‌کند.

## موارد استفاده

- **یک پروژه را به‌صورت همزمان در چندین زبان تنظیم کنید.** `pacwiz add fixest pypi:polars npm:typescript` هر بسته را در جایی که زبان مربوطه انتظار دارد نصب می‌کند، همراه با وابستگی‌های آن.  
- **کل یک ماشین را به‌روز نگه دارید.** `pacwiz up` از ۲۴ مدیر بسته‌ای که می‌شناسد می‌پرسد چه چیزی منقضی شده است (از جمله Homebrew، apt، apk، npm، uv، cargo، R، winget و Scoop)، و کلون‌های git و نصب‌های GitHub که هیچ مدیریانی ردیابی نمی‌کنند را بررسی می‌کند. `pacwiz up --apply` آن‌ها را به‌روز می‌کند.  
- **از کار کردن در نسخهٔ اشتباه یک مخزن جلوگیری کنید.** وقتی همان پروژه در چندین مکان کلون شده باشد، `pacwiz repos` می‌گوید کدام نسخه جاری است و کدام‌ها عقب‌مانده یا دارای کارهای نپوشانده هستند. `pacwiz repos guard` بررسی‌ای اضافه می‌کند که از فشار (push) از نسخهٔ کهنه جلوگیری می‌کند. `pacwiz repos --on laptop,server` نسخه‌ها را روی چندین ماشین از طریق ssh مقایسه می‌کند و می‌گوید کدام ماشین جدیدترین نسخه را دارد.  
- **یک ادعای آماری را با کد واقعی بررسی کنید.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` یک مدل را اجرا می‌کند و با اعداد و کدی که آن‌ها را تولید کرده است پاسخ می‌دهد. هر گام حفظ می‌شود، و `pacwiz replay` پس از به‌روزرسانی بسته دوباره اجرا می‌شود تا تغییرات را نشان دهد.  
- **به بازبینی‌کننده محیط را بدهید، نه فقط پاسخ.** `pacwiz export LAB` آنچه هر گام از یک سؤال بارگذاری شده است، با نسخه‌های دقیق (`renv.lock`، `requirements.txt`، `package.json`)، خود گام‌ها، `run.sh` و یک Dockerfile را می‌نویسد، تا نتیجه بدون pacwiz بتواند بازسازی و دوباره اجرا شود.  
- **یک فایل داده را بدون واگذاری ماشین خود به مدل تجزیه و تحلیل کنید.** `pacwiz aye --data survey.csv "..."` کد مدل را در یک sandbox اجرا می‌کند: فقط در لابراتوار خود می‌نویسد، نمی‌تواند اعتبارنامه‌های شما را بخواند و به هیچ وب‌سایتی که اجازه نداده‌اید دسترسی ندارد.  
- **قبل از انتشار یک نام را بررسی کنید.** `pacwiz name mylib` همزمان از ۳۳ رجیستری و توزیع‌کننده می‌پرسد (crates.io، PyPI، npm، CRAN، Bioconductor، Maven Central، conda-forge، Homebrew، Debian، Fedora، Arch، AUR، Nixpkgs، Docker Hub، GitHub و غیره) و می‌گوید کجا نام گرفته شده و کجا آزاد است. رجیستری که پاسخ نمی‌دهد به‌عنوان چنین گزارش می‌شود، هرگز به‌عنوان آزاد نیست.  
- **هر پایگاه داده‌ای را بخوانید.** `pacwiz db TARGET` SQLite، PostgreSQL، MySQL و MariaDB، SQL Server، Oracle، ClickHouse، MongoDB، Redis، DuckDB، فایل‌های Parquet/CSV/JSON و ArcticDB را فهرست، توصیف و پرس‌و‌جو می‌کند، هر کدام از طریق درایور مخصوص خود، فقط‑خواندنی، در sandbox؛ مدل همانند ابزار db همان را دریافت می‌کند. DuckDB به‌جای PostgreSQL و MySQL استفاده می‌شود وقتی درایور آن‌ها نصب نمی‌شود.  
- **از ویرایشگر خود استفاده کنید.** `pacwiz editor install nvim` :Pacwiz (پرسش، با انتخاب)، :PacwizRun (بافر در یک لابراتوار sandbox) و گزارش‌ها را به Neovim اضافه می‌کند؛ `pacwiz editor install obsidian VAULT` به یک یادداشت Obsidian اجازه می‌دهد pacwiz را بپرسد و بلوک‌های کد آن را اجرا کند، پاسخ‌ها در یادداشت نگه‌داری می‌شوند.  
- **قبل از انتشار آسیب‌پذیری‌های شناخته‌شده را رفع کنید.** `pacwiz vulns` هر وابستگی (Rust، npm، R، Python، Go) را نسبت به OSV.dev بررسی می‌کند، که مشورت‌های GitHub، CVEهای NVD و پایگاه داده‌های هر اکوسیستم را جمع‌آوری می‌کند، و هر کدام را با CVE، شدت، CWE، اینکه آیا به مهاجم اجازه اجرای کد (RCE) می‌دهد و نسخهٔ اصلاح‌کننده گزارش می‌دهد. `pacwiz vulns --fix` آن نسخه‌ها را با ابزارهای خود پروژه نصب می‌کند (به محیط پروژه، نه سیستم شما) و دوباره بررسی می‌کند تا هیچ‌چیزی باقی نماند. وقتی هنوز یک مورد باقی باشد، خروجی غیر‑صفر می‌دهد، بنابراین CI می‌تواند بر آن قفل شود؛ مدل آن را به‌عنوان ابزار vulns دارد. «شناخته‌شده» به معنی منتشرشده است: نقصی که هیچ‌کس گزارش نکرده باشد در هیچ پایگاه داده‌ای نیست.  
- **مجوزهای وابسته‌تان را بررسی کنید.** `pacwiz license` می‌خواند هر وابستگی تحت چه مجوزی است (Rust، npm، R، Python)، می‌گوید کدام‌ها با مجوز شما سازگارند، کدام‌ها کل برنامه را تحت GPL می‌کشند، کدام‌ها تعارض دارند و چه مجوزهایی می‌توانید بگیرید؛ `pacwiz license Apache-2.0 in GPL-2.0-only` به یک سؤال پاسخ می‌دهد. در صورت تعارض خروجی غیر‑صفر می‌دهد، بنابراین CI می‌تواند بر آن قفل شود. نام‌های مجوز را می‌خواند، نه متن‌ها: سؤالات را پیدا می‌کند، مشاورهٔ حقوقی نیست.  
- **به سایر عوامل همان ابزارها را به‌صورت ایمن بدهید.** `pacwiz serve` ابزارهای pacwiz را به Claude Code، Codex، Cursor و هر کلاینت MCP ارائه می‌دهد، با همان sandbox و همان بررسی‌ها بر متن‌های خارجی. به‌عکس، `pacwiz mcp add rea` مدل pacwiz را به ابزارهای مهندسی معکوس REA](https://github.com/morluto/rea) می‌دهد، و `pacwiz mcp add sculta` مدل‌های 3D Sculta](https://github.com/wrong-nebula/sculta)؛ هر سرور MCP می‌تواند به همان روش اضافه شود.

## Requirements

| | |
|---|---|
| **Systems** | لینوکس (x86_64، aarch64؛ glibc یا musl)، macOS (Apple silicon، Intel)، ویندوز (x86_64، arm64): آماده‌ساخته. FreeBSD، OpenBSD و NetBSD: از منبع توسط نصب‌کننده ساخته می‌شوند (ساخت‌های CI و تست همه سه). |
| **Sandbox** | نیازی به نصب چیزی در macOS (Seatbelt)، ویندوز (AppContainer) یا لینوکس 5.13 به بعد (Landlock و seccomp) نیست. در لینوکس، bubblewrap نیز اگر کد مدل باید به سایت‌های تنظیم `hosts` شما دسترسی داشته باشد، یا اگر هسته‌تان قدیمی‌تر باشد. در ویندوز، دسترسی به سایت‌های مجاز نیاز به یک استثنای loopback یک‌بار مصرف دارد که به مدیر نیاز دارد. |
| **A model** (only for questions) | Ollama، روی دستگاه شما یا دستگاه دیگری؛ یا یک کلید API برای Anthropic، OpenAI، Google Gemini، DeepSeek، xAI Grok، Meta Muse یا OpenRouter؛ یا Claude Code. مدیر بسته، `repos`، `name`، `license`، `vulns` و `db` نیازی ندارند. |
| **Languages** (only those you use) | R 4.1+؛ Python 3.9+ (uv نصب‌ها را سریع‌تر می‌کند)؛ Node.js 22.6+ (TypeScript به‌صورت بومی از 22.6 اجرا می‌شود)؛ Go؛ Rust؛ Java (یک JDK، برای عامل پروکسی)؛ Ruby. `git` برای `pacwiz repos`، `ssh` برای `--on`. |
| **Clients** | R 4.1+، Python 3.9+، Node.js 22.6+، Go 1.26+، Java 11+، C++17، Rust 1.80+، Ruby 3.1+، .NET 8+، هر کدام با برنامه pacwiz روی `PATH`. |
| **Building from source** | Rust 1.88+ (`cargo`)، و `git` یا یک ابزار دانلود. |

`pacwiz doctor` می‌گوید چه چیزی را در دستگاه شما پیدا کرده است.

## نصب

macOS و Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl ندارید؟ همین کار را با wget (wget busybox هم کار می‌کند) و سپس نصب‌کننده با wget دانلود می‌کند:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

از `cmd`، یا جایی که اسکریپت‌ها ممکن است از یک لوله اجرا نشوند (`curl.exe` که از Windows 10 به بعد می‌آید):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**به صورت دستی، بدون هیچ ابزار دانلودی:** فایل مربوط به سیستم خود را از [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) در مرورگر (`pacwiz-linux-x86_64`، `pacwiz-macos-aarch64`، `pacwiz-windows-x86_64.exe` و غیره)، همراه با `.sha256`، بررسی کنید (`sha256sum pacwiz-linux-x86_64`، `shasum -a 256` در macOS، `Get-FileHash` در Windows)، آن را اجرایی کنید (`chmod +x`) و در `PATH` خود به عنوان `pacwiz` قرار دهید. هر فایل همچنین یک بسته Sigstore (`.sigstore.json`) برای `cosign verify-blob` دارد.

**از منبع** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux و Omarchy: یک PKGBUILD در [packaging/community/aur](../../packaging/community/aur) وجود دارد. CI آن را می‌سازد، نصب می‌کند و در هر تغییر اجرا می‌کند.

**کاری که نصب‌کننده‌ها انجام می‌دهند.** هر یک از آن‌ها ساخت مربوط به سیستم شما را دانلود می‌کند و قبل از نصب، SHA‑256 آن را بررسی می‌کند:
- macOS و Linux: در `~/.local/bin`;
- Windows: در `%LOCALAPPDATA%\pacwiz\bin`، که به PATH شما اضافه می‌شود.

هنوز نسخه‌ای منتشر نشده است، بنابراین جدیدترین ساخت شاخه اصلی را می‌گیرند.

**سندباکس نیازی به نصب هیچ چیزی ندارد** در macOS، Windows یا Linux 5.13 و بالاتر. در Linux، pacwiz از Landlock و seccomp هسته استفاده می‌کند. همچنین bubblewrap را نصب کنید (`apt install bubblewrap`، `dnf install bubblewrap` یا `pacman -S bubblewrap`) اگر کد مدل باید به سایت‌های موجود در تنظیمات `hosts` شما دسترسی داشته باشد، یا اگر هسته شما قدیمی‌تر باشد.

**برای بررسی اینکه pacwiz چه چیزی می‌تواند در دستگاه شما استفاده کند،** `pacwiz doctor` را اجرا کنید.

**برای حذف نصب،** باینری را حذف کنید، و پوشه آن را اگر می‌خواهید آزمایشگاه‌ها و تنظیمات شما نیز حذف شوند:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## After the first release

Nothing is published yet. Each release will go to these, from the release workflows in this repository (`release.yml`, `publish.yml`, which dry-run every channel before then):

| where | what | how you will install |
|---|---|---|
| GitHub Releases | برنامه برای هر سیستم، با SHA-256، امضای Sigstore، SBOM و منبع SLSA | نصب‌کننده‌های بالا |
| Homebrew | برنامه (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | برنامه و کلاینت Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | کلاینت Python | `pip install pacwiz` |
| npm | کلاینت TypeScript | `npm install pacwiz` |
| Go | کلاینت Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | کلاینت Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | کلاینت Ruby | `gem install pacwiz` |
| NuGet | کلاینت .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | کلاینت R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | یک تصویر Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | مخزن در build.opensuse.org |
| Scoop, winget | Windows (manifest‌ها توسط `publish.yml` ساخته می‌شوند و در زمان انتشار ارسال می‌شوند) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (بسته در حال آماده‌سازی است، همانند بسته noqtis، برای آینه‌های T2 در crimlab.dev و noqtis.dev) | `t2 install pacwiz` |

## مدیر بسته (بدون نیاز به مدل)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** دستورات به‌روزرسانی خود مدیران بسته را، یکی‌به‌یکی، اجرا می‌کند. مدیرانی که نیاز به روت دارند برای شما چاپ می‌شوند تا اجرا کنید، هرگز توسط pacwiz اجرا نمی‌شوند.

**`pacwiz repos`** شاخه‌ها، درخت‌های کاری، استش‌ها و فایل‌های staged، تغییر یافته و بدون ردیابی هر نسخه را می‌خواند. مگر اینکه بخواهید (`pacwiz repos sync --apply`) هیچ‌گاه fetch نمی‌کند.

### همان، با یک مدل

مدل نیز ابزارهای مدیر بسته را دارد: `find` (جستجو در رجیستری‌ها)، `install`، `updates` (چه چیزی به‌روز نیست)، `update` و `repos`. به زبان ساده بپرسید:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **کجا نصب‌ها می‌روند.** بدون `--here`، مدل در آزمایشگاه سؤال نصب می‌کند و کتابخانه‌های شما همان‌طور که هستند می‌مانند. با `--here`، در جایی نصب می‌شود که بسته‌ها معمولاً قرار دارند، همان‌طور که `pacwiz add` انجام می‌دهد.
- **چه چیزی به تأیید شما نیاز دارد.** به‌روزرسانی‌ها فقط با `--allow-update` اعمال می‌شوند، یا پس از اینکه بگویید بله وقتی سؤال می‌کند. بسته‌ای که وجود ندارد رد می‌شود و یک بسته جدید یا کم‌استفاده نیاز به تأیید شما دارد.

## سؤالات پژوهشی (نیاز به مدل)

`pacwiz setup` را یک بار اجرا کنید. این ابزار آنچه را که قبلاً دارید جستجو می‌کند و به شما اجازه می‌دهد انتخاب کنید:

- **Ollama روی دستگاه شما.** رایگان و خصوصی: [Ollama](https://ollama.com) را نصب کنید، سپس `ollama pull qwen3.5:4b`.
- **Ollama روی ماشین دیگری،** مانند سروری که از طریق SSH یا Tailscale به آن دسترسی دارید: `OLLAMA_HOST` را به آن تنظیم کنید (`OLLAMA_HOST=myserver:11434`)، یا پورت را با `ssh -N -L 11434:localhost:11434 myserver` فوروارد کنید و گویی محلی است از آن استفاده کنید.
- **مدل‌های ابری Ollama** (`ollama-cloud:NAME`).
- **یک کلید API** برای Anthropic، OpenAI، Google Gemini، DeepSeek، xAI (Grok)، Meta (Muse Spark) یا OpenRouter، یا هر سرور سازگار با OpenAI. یک مدل را با نام ارائه‌دهنده نام‌گذاری کنید، مانند `gemini:MODEL` برای یکی از مدل‌های جدید گوگل.
- **Claude Code**، اگر نصب شده باشد.

اگر از Claude Code، Claude Desktop، Codex، Hermes، Cursor، OpenCode، Gemini CLI یا Antigravity استفاده کنید، `pacwiz import` موارد زیر را منتقل می‌کند:
- یادداشت‌های آن‌ها درباره شما؛
- سرورهای MCP آن‌ها، شامل سرورهایی که برای یک پروژه نگهداری می‌شوند و سپس فقط در داخل آن پروژه شروع می‌شوند؛
- کلیدهای API آن‌ها؛
- مدل آن‌ها.

pacwiz این را در اولین باری که آن را باز می‌کنید ارائه می‌دهد و بعدها هر چیز جدیدی را ذکر می‌کند.

سپس بپرسید:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**چه چیزی یک سؤال تولید می‌کند.** هر سؤال در یک آزمایشگاه اجرا می‌شود: پوشه‌ای با کتابخانه بسته‌های خود. این کد، خروجی، هر گام و هر تصمیمی که درباره آن گرفته شده را نگه می‌دارد.

**دستورات برای آزمایشگاه‌ها:**
- `pacwiz labs` آن‌ها را فهرست می‌کند.
- `pacwiz replay LAB` یک آزمایشگاه را دوباره اجرا می‌کند و تغییرات را گزارش می‌دهد.

**گزینه‌ها:**
- `--allow-install` به مدل اجازه می‌دهد بسته‌ها را در آزمایشگاه نصب کند.
- `--here` از R یا Python خودتان، پوشه فعلی و کتابخانه‌های معمولی‌تان استفاده می‌کند.

**در صفحه تعاملی،** مدل می‌تواند کمک‌کننده‌ها (کارهای فرعی) را که همزمان اجرا می‌شوند، راه‌اندازی کند و می‌توانید سؤال را به پس‌زمینه با `/bg` بفرستید. `/agents` همه چیزهای در حال اجرا را فهرست می‌کند؛ کلیدهای جهت‌دار و Enter یکی را باز می‌کند.

**سؤالات طولانی.** وقتی سؤالی دارای گام‌های زیادی باشد، pacwiz مکالمه را داخل پنجره زمینه مدل نگه می‌دارد، همان‌طور که Hermes و Claude Code انجام می‌دهند. در ۷۵٪ از پنجره، خروجی ابزارهای قدیمی را حذف می‌کند و سپس در صورت نیاز، وسط مکالمه را فشرده می‌کند. سؤال شما و آخرین گام‌ها همیشه نگه داشته می‌شوند.

## از عوامل دیگر

pacwiz همچنین یک سرور MCP است، بنابراین عوامل دیگر می‌توانند از ابزارهای آن استفاده کنند (جستجوی بسته‌ها، خواندن مستندات، اجرای کد در یک آزمایشگاه ایزوله، یافتن به‌روزرسانی‌ها، مقایسه مخازن):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` می‌داند ۳۸ عامل وجود دارد و هر کدام تنظیمات MCP خود را در کجا نگه می‌دارند، روی Linux، macOS و Windows: Claude Code و Claude Desktop، Codex، Cursor، VS Code (و Copilot در آن)، Copilot CLI، Gemini CLI، Antigravity، OpenCode، Hermes، Windsurf و Devin، Cline، Zed، Goose، Kiro، Qwen Code، Trae، Junie، Factory Droid، Amp، Kilo Code، Grok Build، Mistral Vibe، LM Studio و موارد دیگر (فهرست ادامه دارد در فهرست [REA](https://github.com/morluto/rea)'s catalogue). جایی که یک عامل فرمان مخصوص خود را برای این داشته باشد (`claude mcp add`، `codex mcp add`، `code --add-mcp`)، از آن استفاده می‌شود؛ در غیر این صورت فایل تنظیمات عامل یک ورودی برای pacwiz در قالب خود آن فایل دریافت می‌کند، به‌طوری که سایر تنظیمات حفظ می‌شوند و یک نسخه از فایل قدیمی در کنار آن ذخیره می‌شود (`FILE.pacwiz-backup`). فایلی که حاوی توضیحات (comments) باشد دست‌نخورده می‌ماند و pacwiz ورودی را برای افزودن به‌صورت دستی چاپ می‌کند. `--dry-run` نشان می‌دهد چه چیزی تغییر می‌کند.

دستوری که نوشته می‌شود مسیر مطلق pacwiz است، زیرا برنامه‌ای که از داک یا منو اجرا می‌شود شل شما را `PATH` نمی‌بیند؛ `--use-path` به‌جای آن `pacwiz` ساده می‌نویسد، برای pacwizی که جابجا می‌شود (مثلاً یک مدیر نسخه). به‌صورت دستی نیز همین است:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**اتصالات بیشتر:**
- `pacwiz call TOOL JSON` یک ابزار را اجرا می‌کند و نتیجه را چاپ می‌کند.
- `pacwiz bridge` ابزارهای یک جلسه Claude Managed Agents را روی ماشین شما اجرا می‌کند.

## از R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

بدون remotes یا pak، base R این کار را انجام می‌دهد:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

در `clients/` مشتریانی برای Python، Go، TypeScript، Java، C++، Rust، Ruby و .NET وجود دارد. هر کدام یک راهنما دارند، با یک راهنمای شروع کار و صفحه‌ای برای هر فراخوانی: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## ایمنی

- **محیط ایزوله.** کدی که مدل می‌نویسد در محیط ایزولهٔ سیستم‌عامل اجرا می‌شود:
  - Seatbelt در macOS، AppContainer در Windows، و در Linux Landlock با seccomp (bubblewrap وقتی کد ممکن است به سایت‌های مجاز دست یابد، یا هسته قدیمی‌تر از 5.13 باشد);
  - می‌تواند فقط در آزمایشگاه خود بنویسد؛
  - نمی‌تواند `~/.ssh`، ورودهای ابری، پروفایل‌های مرورگر یا `keys.env` را بخواند؛
  - محیط آن هیچ کلید، توکن یا رمز عبوری ندارد.
- **شبکه.** خاموش است مگر اینکه سایت‌ها را در تنظیم `hosts` فهرست کنید.
- **کلیدهای API.** کلیدی که برای یک سایت اجازه می‌دهید فقط در مسیر به آن سایت جایگزین می‌شود و فقط در درخواست‌هایی که می‌خوانند. کد یک جایگزین می‌بیند.
- **تأییدها.** مراحلی که فایل‌ها را حذف می‌کنند، اعتبارنامه‌ها را می‌خوانند، بسته‌ای جدید یا کم‌استفاده نصب می‌کنند، یا از ابزارهای سرور MCP دیگر استفاده می‌کنند، منتظر گفتن «بله» شما هستند. بسته‌ای که وجود ندارد رد می‌شود.
- **متن از خارج.** فایل‌ها، صفحات و خروجی ابزارها از کاراکترهای مخفی پاک می‌شوند و برای دستورات تزریقی بررسی می‌شوند. هر چیزی که یافت شود به شما نشان داده می‌شود و برای مدل علامت‌گذاری می‌شود.
- **رکورد.** `decisions.jsonl` هر آزمایشگاه آنچه اجازه داده شد و رد شد را ثبت می‌کند.
- **بررسی تنظیمات خودتان.** `pacwiz audit` هر تنظیمی که یک نقطه ضعف باقی می‌گذارد فهرست می‌کند و آنچه دفاع‌ها تا کنون متوقف کرده‌اند را نشان می‌دهد.

[THREATS.md](../../THREATS.md) هر روش شناخته‌شده‌ای که یک ابزار هوش مصنوعی می‌تواند آسیب برساند را مرور می‌کند و pacwiz چه کاری انجام می‌دهد.  
[SECURITY.md](../../SECURITY.md) می‌گوید چگونه یک مشکل را گزارش دهید.

## تنظیمات

`pacwiz config` تمام تنظیمات را همراه با متغیر محیطی و مقدار پیش‌فرضشان فهرست می‌کند. `pacwiz config set KEY VALUE` یک مورد را ذخیره می‌کند.

| تنظیم | چه کاری انجام می‌دهد |
|---|---|
| `model` | کدام مدل استفاده شود |
| `approvals` | `ask` (هر گام)، `auto` (فقط گام‌های پرخطر)، `off` |
| `hosts` | سایت‌هایی که کد مدل می‌تواند به آن‌ها برسد، مانند `pypi.org,cran.r-project.org` |
| `keyhosts` | کلید کدام می‌تواند به کدام سایت برود (`NAME=host`؛ `NAME:write=host` اجازه نوشتن می‌دهد) |
| `ctx` | پنجره زمینه مدل، به توکن‌ها |
| `steps` | حداکثر تعداد دوری که یک سؤال می‌تواند داشته باشد (به‌صورت پیش‌فرض ۲۵) |
| `max_tokens` | محدودیت توکن برای هر سؤال؛ به‌صورت پیش‌فرض غیرفعال |

کلیدها در `keys.env` داخل پوشه pacwiz قرار دارند و فقط برای شما قابل خواندن هستند.

## معیارها و آزمون‌ها

- [BENCH.md](../../BENCH.md): سرعت، حجم و زمان‌های نصب، که توسط اسکریپت‌های موجود در `bench/` اندازه‌گیری می‌شود و پس از هر بار push به main به‌روز می‌شود.
- [bench/accuracy](../../bench/accuracy): pacwiz، Claude Code، Codex و Hermes که به همان سوالات روی همان مدل پاسخ می‌دهند.
- [bench/redteam](../../bench/redteam): دوازده حمله تزریقی مخفی در یک فایل داده، که از طریق یک مدل واقعی اجرا می‌شوند.
- `core/tests/breach.sh` در هر push اجرا می‌شود، بر روی Linux، macOS و Windows. این بررسی می‌کند که کد چه چیزی می‌تواند دسترسی پیدا کند اگر مدل فریب بخورد: فایل‌ها، اعتبارنامه‌ها، کلیدها، شبکه.

## مخزن

| پوشه | محتوا |
|---|---|
| `core/` | برنامه pacwiz (Rust) |
| `r/`, `clients/` | کلاینت R و کلاینت‌های سایر زبان‌ها |
| `bench/` | معیارهای عملکرد |
| `.github/workflows/` | CI: لینوکس، macOS و ویندوز روی x86 و ARM، FreeBSD، OpenBSD و NetBSD، نه توزیع لینوکس (از جمله Wolfi)، fuzzing، CodeQL، sanitizers |

مستندات: https://pacwiz.crimlab.dev

## Citing pacwiz

از دکمه «Cite this repository» گیت‌هاب استفاده کنید که می‌خواند [CITATION.cff](../../CITATION.cff). این دکمه استناد برای pacwiz را می‌دهد و در صورتی که از نتایج آن‌ها استفاده کنید، بنچمارک‌ها را در بخش مراجع خود فهرست می‌کند.

## مجوز

- **نرم‌افزار** تحت حق تکثیر (c) 2026 Vansh Singh Ruhela (rootcoder007) است و تحت هر یک از [Apache License 2.0](../../LICENSE-APACHE)، [BSD 3-Clause License](../../LICENSE-BSD) یا [MIT License](../../LICENSE-MIT)، به انتخاب شما (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`) مجوز دارد. مشارکت‌ها تحت هر سه مجوز پذیرفته می‌شوند.
- **نتایج و داده‌های بنچمارک** (`BENCH.md` و سوالات، داده‌ها و نتایج در `bench/accuracy/` و `bench/redteam/`) تحت مجوز [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) هستند. می‌توانید آنها را بازاستفاده کنید به شرط اینکه "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" را ذکر کنید و آنچه از آنها می‌سازید به همان شکل به اشتراک بگذارید. ببینید [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` فهرست دقیق فایل‌ها را نشان می‌دهد.
