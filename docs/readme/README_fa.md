<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · **فارسی** · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> فارسی: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 12f4cde8143b8c44 -->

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

pacwiz بسته‌ها را برای هفت زبان نصب و به‌روزرسانی می‌کند، نسخه‌های کپی‌های مخازن گیت شما را ردیابی می‌کند، و اگر به آن یک مدل بدهید، با اجرای کد در یک sandbox به سؤالات پژوهشی پاسخ می‌دهد.

مدیر بسته به‌تنهایی کار می‌کند، بدون هوش مصنوعی. با یک مدل، می‌توانید به زبان ساده از آن بخواهید: این بسته‌ها را نصب کن، چه چیزی به‌روز نیست، این مدیرها را به‌روزرسانی کن.

## گسترش مخزن‌ها و کاری که pacwiz برای آن انجام می‌دهد

کدینگ ایجنت‌ها به‌راحتی کلون، کپی و worktree اضافه می‌کنند و همان پروژه در پوشه‌های متعدد و روی چندین ماشین ظاهر می‌شود. در ماشینی که pacwiz توسعه یافته است، `pacwiz repos` در تاریخ 2026-12-09 یافت شد:

| | |
|---|---|
| پروژه‌ها | 49 |
| کپی‌های آن‌ها (کلون‌ها، پوشه‌های کپی‌شده، worktreeها) | 258 |
| worktreeها | 151 |
| بیشترین تعداد کپی از یک پروژه | 60 |
| کپی‌هایی که شامل commitهایی هستند که هرگز push نشده‌اند | 104 |
| کپی‌هایی که پشت سر remote خود هستند | 128 |
| کپی‌های اضافی، که هیچ‌چیزی که نسخه اصلی نداشته باشد ندارند | 83 |

- `pacwiz repos` هر کپی را بر اساس اولین commit آن گروه‌بندی می‌کند، نسخه اصلی را نامگذاری می‌کند و برای هر کپی می‌گوید که آیا فعلی است، پشت سر است، شامل commitهای نپوشیده یا فایل‌های تغییر یافته است، یا اضافی است.
- `pacwiz repos check --push` در یک کپی که فشار دادن از آن خطرناک است، کد خروج 1 می‌دهد، و `pacwiz repos guard` این بررسی را به‌عنوان یک pre‑push hook نصب می‌کند؛ `pacwiz repos check hook` برای یک hook Claude Code نیز به همین شکل است، به‌طوری که یک ایجنت قبل از push از یک کپی کهنه متوقف می‌شود.
- `pacwiz repos sync --apply` نسخه‌های اصلی را fast‑forward می‌کند؛ `pacwiz repos tidy --apply` کپی‌های اضافی را به یک انبار (attic) منتقل می‌کند و هرگز حذف نمی‌کند.
- `pacwiz repos --on machine1,machine2` همین کار را بین ماشین‌ها، از طریق ssh انجام می‌دهد.
- مدل این را به‌عنوان ابزار `repos` دارد و قبل از commit یا push آن را فراخوانی می‌کند وقتی که مطمئن نیست کدام پوشه مخزن واقعی است.

## موارد استفاده

- **یک پروژه را هم‌زمان در چندین زبان تنظیم کنید.** `pacwiz add fixest pypi:polars npm:typescript` هر بسته را در جایی که زبان مربوطه انتظار دارد نصب می‌کند و وابستگی‌های آن را نیز می‌آورد. بسته‌ای که از قبل وجود دارد اما نسخهٔ قدیمی‌تری نسبت به آخرین انتشار دارد (CRAN، r-universe، GitHub، PyPI، npm، crates.io، Go، RubyGems) به‌روز می‌شود و pacwiz این را اعلام می‌کند، به‌جای این‌که نسخهٔ قدیمی به‌دلیل نصب بودن نگه داشته شود. وابستگی‌هایی که نسخهٔ جدیدتری دارند (R و Python) نیز فهرست و پیشنهاد می‌شوند؛ `pacwiz add --deps` بدون پرسش آن‌ها را به‌روز می‌کند.  

- **کل یک ماشین را به‌روز نگه دارید.** `pacwiz up` از ۲۴ مدیر بسته‌ای که می‌شناسد می‌پرسد کدام‌ها منقضی شده‌اند (Homebrew، apt، apk، npm، uv، cargo، R، winget و Scoop در میان آن‌ها) و کلون‌های git و نصب‌های GitHub را که هیچ مدیری آن‌ها را ردیابی نمی‌کند، بررسی می‌کند. `pacwiz up --apply` آن‌ها را به‌روز می‌کند.  

- **از کار در نسخهٔ اشتباه یک مخزن جلوگیری کنید.** وقتی همان پروژه در چندین مکان کلون شده باشد، `pacwiz repos` می‌گوید کدام نسخه جاری است و کدام‌ها عقب‌مانده یا دارای کارهای هنوز‑پوش نشده هستند. `pacwiz repos guard` چک‌ای اضافه می‌کند که از پوش کردن از یک نسخهٔ کهنه جلوگیری می‌کند. `pacwiz repos --on machine1,machine2` نسخه‌ها را روی چندین ماشین از طریق ssh مقایسه می‌کند و می‌گوید کدام ماشین جدیدترین نسخه را دارد.  

- **یک ادعای آماری را با کد واقعی بررسی کنید.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` مدل را اجرا می‌کند و با اعداد و کدی که آن‌ها را تولید کرده است پاسخ می‌دهد. هر گام حفظ می‌شود و `pacwiz replay` پس از به‌روزرسانی بسته، دوباره اجرا می‌شود تا نشان دهد چه تغییری رخ داده است.  

- **به بازبین محیط را بدهید، نه فقط پاسخ.** `pacwiz export LAB` می‌نویسد که هر گام از یک سؤال چه چیزی بارگذاری کرده، با نسخه‌های دقیق (`renv.lock`، `requirements.txt`، `package.json`)، خود گام‌ها، `run.sh` و یک Dockerfile، تا نتیجه بدون نیاز به pacwiz بتواند بازسازی و دوباره اجرا شود.  

- **یک فایل داده را بدون واگذاری ماشین خود به مدل تجزیه و تحلیل کنید.** `pacwiz aye --data survey.csv "..."` کد مدل را در یک sandbox اجرا می‌کند: فقط در لابراتوار خود می‌نویسد، نمی‌تواند اعتبارنامه‌های شما را بخواند و به هیچ وب‌سایتی که اجازه نداده‌اید دسترسی پیدا نمی‌کند.  

- **قبل از انتشار نامی را بررسی کنید.** `pacwiz name mylib` هم‌زمان از ۳۳ رجیستری و توزیع‌کننده (crates.io، PyPI، npm، CRAN، Bioconductor، Maven Central، conda-forge، Homebrew، Debian، Fedora، Arch، AUR، Nixpkgs، Docker Hub، GitHub و غیره) می‌پرسد و می‌گوید کجا نام گرفته شده و کجا آزاد است. رجیستری که پاسخی نمی‌دهد به‌عنوان «پاسخ نداده» گزارش می‌شود، نه به‌عنوان آزاد.  

- **هر پایگاه داده‌ای را بخوانید.** `pacwiz db TARGET` SQLite، PostgreSQL، MySQL و MariaDB، SQL Server، Oracle، ClickHouse، MongoDB، Redis، DuckDB، فایل‌های Parquet/CSV/JSON و ArcticDB را فهرست، توصیف و پرس‌و‌جو می‌کند؛ هر کدام از طریق درایور مخصوص خود، به‌صورت فقط‑خواندنی، در sandbox؛ مدل همان خروجی ابزار db را دریافت می‌کند. DuckDB به‌جای PostgreSQL و MySQL استفاده می‌شود وقتی درایور آن‌ها قابل نصب نیست.  

- **از ویرایشگر خود استفاده کنید.** `pacwiz editor install nvim` دستورات :Pacwiz (پرسش، با انتخاب)، :PacwizRun (بافر در یک لابراتوار sandbox) و گزارش‌ها را به Neovim اضافه می‌کند؛ `pacwiz editor install obsidian VAULT` به یک یادداشت Obsidian اجازه می‌دهد pacwiz را بپرسد و بلوک‌های کدش را اجرا کند، پاسخ‌ها در همان یادداشت نگه‌داری می‌شوند.  

- **قبل از انتشار، آسیب‌پذیری‌های شناخته‌شده را رفع کنید.** `pacwiz vulns` تمام وابستگی‌ها (Rust، npm، R، Python، Ruby، .NET، Go) را در برابر OSV.dev بررسی می‌کند: چه چیزهایی توسط lockfile‌ها قفل شده‌اند، در پوشه و تمام زیرپوشه‌ها (Cargo.lock، package-lock.json، فایل‌های requirements، Gemfile.lock، packages.lock.json، go.sum، renv.lock)، نه آنچه این ماشین به‌طور تصادفی نصب کرده است. OSV.dev مشورت‌های GitHub، CVEهای NVD و پایگاه دادهٔ هر اکوسیستم را جمع‌آوری می‌کند؛ هر یافته شامل CVE، شدت، CWE، این که آیا به مهاجم اجازه اجرای کد (RCE) می‌دهد و نسخهٔ اصلاح‌کننده است. `pacwiz vulns --fix` آن نسخه‌ها را با ابزارهای خود پروژه (در محیط پروژه، نه سیستم شما) نصب می‌کند و دوباره بررسی می‌کند تا هیچ‌چیزی باقی نماند. اگر هنوز یک مورد باقی باشد، خروجی غیر‑صفر می‌دهد تا CI بتواند بر پایهٔ آن gate کند؛ مدل این ابزار را به عنوان vulns tool دارد. «شناخته‌شده» به معنای منتشرشده است: نقصی که هیچ‌کس گزارش نکرده باشد در هیچ پایگاه داده‌ای نیست.  

- **یک بستهٔ R را همان‌طور که بازبینان rOpenSci و CRAN انجام می‌دهند، بررسی کنید.** `pacwiz review` goodpractice (R CMD check، پوشش تست خط به خط، پیچیدگی، lintr، املا و توصیه‌های آن) را اجرا می‌کند و برای بسته‌ای که تحت استانداردهای نرم‌افزار آماری rOpenSci (برچسب‌های `@srrstats`) است، بررسی srr را انجام می‌دهد تا مطمئن شود هر استاندارد پوشش داده شده است. ابزارها و وابستگی‌های بسته در کتابخانهٔ خود pacwiz، با نسخه‌های جاری، وارد می‌شوند و هرگز به کتابخانهٔ شما اضافه نمی‌شوند. اگر چیزی برای اصلاح باشد، خروجی غیر‑صفر می‌دهد تا CI بتواند بر پایهٔ آن gate کند. تست‌ها و مثال‌های بسته همان‌طور که شما اجرا می‌کنید، اجرا می‌شوند؛ این برای بسته‌های خود شماست، بنابراین ابزار مدل نمی‌تواند آن را فراخوانی کند.  

- **مجوزهایی که به آن‌ها وابسته‌اید را بررسی کنید.** `pacwiz license` می‌خواند هر وابستگی تحت چه مجوزی است (Rust، npm، R، Python)، می‌گوید کدام‌ها با مجوز شما سازگارند، کدام‌ها کل برنامه را تحت GPL می‌گذارند، کدام‌ها تضاد دارند و چه مجوزهایی می‌توانید بگیرید؛ `pacwiz license Apache-2.0 in GPL-2.0-only` به یک سؤال پاسخ می‌دهد. اگر تضادی وجود داشته باشد، خروجی غیر‑صفر می‌دهد تا CI بتواند بر پایهٔ آن gate کند. این فقط نام‌های مجوز را می‌خواند، نه متن آن‌ها؛ سؤال‌ها را پیدا می‌کند، مشاورهٔ حقوقی نیست.  

- **ابزارهای یکسان را به عوامل دیگر به‌صورت ایمن بدهید.** `pacwiz serve` ابزارهای pacwiz را به Claude Code، Codex، Cursor و هر کلاینت MCP دیگری ارائه می‌دهد، با همان sandbox و همان چک‌ها بر متن‌های خارجی. به‌عکس، `pacwiz mcp add rea` مدل pacwiz را به ابزارهای مهندسی معکوس REA](https://github.com/morluto/rea) و به Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling `pacwiz mcp add sculta` می‌دهد؛ هر سرور MCP می‌تواند به همان روش اضافه شود.

## Requirements

| | |
|---|---|
| **سیستم‌ها** | Linux (x86_64, aarch64؛ glibc یا musl)، macOS (Apple silicon، Intel)، Windows (x86_64، arm64): آماده‌ساخته. FreeBSD، OpenBSD و NetBSD: از منبع توسط نصب‌کننده ساخته می‌شوند (ساخت‌های CI و تست همهٔ سه). |
| **محیط‌ایزوله** | هیچ چیزی برای نصب در macOS (Seatbelt)، Windows (AppContainer) یا Linux 5.13 و بالاتر (Landlock و seccomp) نیست. در Linux، bubblewrap نیز در صورتی که کد مدل باید به سایت‌های تنظیم `hosts` شما دسترسی داشته باشد، یا اگر هستهٔ شما قدیمی‌تر باشد، مورد نیاز است. در Windows، دسترسی به سایت‌های مجاز نیاز به یک استثنای loopback یک‌باره دارد که به یک مدیر نیاز دارد. |
| **یک مدل** (فقط برای پرسش‌ها) | Ollama، روی دستگاه شما یا دستگاه دیگری؛ یا یک کلید API برای Anthropic، OpenAI، Google Gemini، DeepSeek، xAI Grok، Meta Muse یا OpenRouter؛ یا Claude Code. مدیر بسته، `repos`، `name`، `license`، `vulns` و `db` نیازی به هیچ‌کدام ندارند. |
| **زبان‌ها** (فقط آنهایی که استفاده می‌کنید) | R 4.1+؛ Python 3.9+ (uv نصب‌ها را سریع‌تر می‌کند)؛ Node.js 22.6+ (TypeScript به‌صورت بومی از نسخهٔ 22.6 اجرا می‌شود)؛ Go؛ Rust؛ Java (یک JDK، برای عامل پروکسی)؛ Ruby. `git` برای `pacwiz repos`، `ssh` برای `--on`. |
| **کلاینت‌ها** | R 4.1+، Python 3.9+، Node.js 22.6+، Go 1.26+، Java 11+، C++17، Rust 1.80+، Ruby 3.1+، .NET 8+، هر کدام با برنامهٔ pacwiz روی `PATH`. |
| **ساخت از منبع** | Rust 1.88+ (`cargo`)، و `git` یا یک ابزار دانلود. |

`pacwiz doctor` می‌گوید چه چیزی را روی دستگاه شما یافت.

## نصب

macOS و Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

بدون curl؟ همین کار را با wget (busybox هم کار می‌کند) انجام دهید، سپس نصب‌کننده با wget دانلود می‌کند:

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

**به‌صورت دستی، بدون هیچ ابزار دانلودی:** فایل مربوط به سیستم خود را از [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] در مرورگر (`pacwiz-linux-x86_64`، `pacwiz-macos-aarch64`، `pacwiz-windows-x86_64.exe` و غیره) دریافت کنید، همراه با `.sha256` آن، آن را بررسی کنید (`sha256sum pacwiz-linux-x86_64`، `shasum -a 256` در macOS، `Get-FileHash` در Windows)، آن را اجرایی کنید (`chmod +x`) و به عنوان `pacwiz` در `PATH` خود قرار دهید. هر فایل همچنین یک بسته Sigstore (`.sigstore.json`) برای `cosign verify-blob` دارد.

**از منبع** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux و Omarchy: یک PKGBUILD در [packaging/community/aur](../../packaging/community/aur)] قرار دارد. CI آن را می‌سازد، نصب می‌کند و در هر تغییر اجرا می‌کند.

**نقشی که نصب‌کننده‌ها انجام می‌دهند.** هر یک از آن‌ها ساخت مربوط به سیستم شما را دانلود می‌کند و قبل از نصب SHA‑256 آن را بررسی می‌کند:
- macOS و Linux: در `~/.local/bin`;
- Windows: در `%LOCALAPPDATA%\pacwiz\bin`، که به PATH شما اضافه می‌شود.

هنوز نسخه‌ای منتشر نشده است، بنابراین جدیدترین ساخت شاخه اصلی را می‌گیرند.

**محیط ایزوله (sandbox) نیازی به نصب هیچ‌چیزی ندارد** در macOS، Windows یا Linux 5.13 و بالاتر. در Linux، pacwiz از Landlock و seccomp هسته استفاده می‌کند. همچنین bubblewrap را نصب کنید (`apt install bubblewrap`، `dnf install bubblewrap` یا `pacman -S bubblewrap`) اگر کد مدل باید به سایت‌های موجود در تنظیمات `hosts` شما دسترسی داشته باشد، یا اگر هسته شما قدیمی‌تر باشد.

**برای بررسی اینکه pacwiz چه چیزی می‌تواند در دستگاه شما استفاده کند،** `pacwiz doctor` را اجرا کنید.

**برای حذف نصب،** باینری را حذف کنید، و پوشه آن را اگر می‌خواهید آزمایشگاه‌ها و تنظیمات شما نیز پاک شوند:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## پس از اولین انتشار

هنوز چیزی منتشر نشده است. هر انتشار به این موارد خواهد رفت، از طریق گردش‌های انتشار در این مخزن (`release.yml`، `publish.yml`، که قبل از آن هر کانال را به‌صورت dry‑run اجرا می‌کند):

| محل | چه چیزی | چگونه نصب می‌کنید |
|---|---|---|
| GitHub Releases | برنامه برای هر سیستم، با SHA‑256، امضای Sigstore، SBOM و منبع SLSA | نصب‌کننده‌های بالا |
| Homebrew | برنامه (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | برنامه و کلاینت Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | کلاینت Python | `pip install pacwiz` |
| npm | کلاینت TypeScript | `npm install pacwiz` |
| Go | کلاینت Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | کلاینت Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | کلاینت Ruby | `gem install pacwiz` |
| NuGet | کلاینت .NET | `dotnet add package Pacwiz` |
| r-universe، سپس CRAN | کلاینت R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | یک تصویر Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux، Omarchy | `yay -S pacwiz` |
| COPR | Fedora، EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE، Debian، Ubuntu | مخزن در build.opensuse.org |
| Scoop، winget | Windows (manifest‌ها توسط `publish.yml` ساخته می‌شوند و در زمان انتشار ارسال می‌شوند) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (پکیج در حال آماده‌سازی است، همانند پکیج noqtis، برای آینه‌های T2 در crimlab.dev و noqtis.dev) | `t2 install pacwiz` |

## مدیر بسته (بدون نیاز به مدل)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** اجرا می‌کند دستورات به‌روزرسانی خود مدیران بسته، یکی‌به‌یکی. مدیرانی که به روت نیاز دارند برای شما چاپ می‌شوند تا اجرا کنید، هرگز توسط pacwiz اجرا نمی‌شوند.

**`pacwiz repos`** شاخه‌ها، درخت‌های کاری، استش‌ها و فایل‌های staged، تغییر یافته و بدون ردیابی هر نسخه را می‌خواند. مگر اینکه بخواهید (`pacwiz repos sync --apply`) هیچ‌گاه fetch نمی‌کند.

### همان، با مدل

مدل نیز ابزارهای مدیر بسته را دارد: `find` (جستجو در رجیستری‌ها)، `install`، `updates` (چه چیزی به‌روز نیست)، `update` و `repos`. به‌صورت ساده بپرسید:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **محل نصب‌ها.** بدون `--here`، مدل در آزمایشگاه سؤال نصب می‌کند و کتابخانه‌های شما همان‌جا می‌مانند. با `--here`، در جایی که بسته‌ها معمولاً قرار دارند نصب می‌کند، همان‌طور که `pacwiz add` انجام می‌دهد.
- **چه چیزی به تأیید شما نیاز دارد.** به‌روزرسانی‌ها فقط با `--allow-update` اعمال می‌شوند، یا پس از اینکه بله گفتید وقتی سؤال می‌کند. بسته‌ای که وجود ندارد رد می‌شود، و بسته‌ای جدید یا کم‌استفاده به تأیید شما نیاز دارد.

## سؤالات پژوهشی (نیاز به مدل)

`pacwiz setup` را یک بار اجرا کنید. این برنامه آنچه را که قبلاً دارید جستجو می‌کند و به شما اجازه انتخاب می‌دهد:

- **Ollama روی دستگاه شما.** رایگان و خصوصی: نصب [Ollama](https://ollama.com)، سپس `ollama pull qwen3.5:4b`.
- **Ollama روی ماشین دیگری،** مانند سروری که از طریق SSH یا Tailscale به آن دسترسی دارید: `OLLAMA_HOST` را به آن تنظیم کنید (`OLLAMA_HOST=myserver:11434`)، یا پورت را با `ssh -N -L 11434:localhost:11434 myserver` فوروارد کنید و گویی محلی است از آن استفاده کنید.
- **مدل‌های ابری Ollama** (`ollama-cloud:NAME`).
- **یک کلید API** برای Anthropic، OpenAI، Google Gemini، DeepSeek، xAI (Grok)، Meta (Muse Spark) یا OpenRouter، یا هر سرور سازگار با OpenAI. یک مدل را به نام ارائه‌دهنده نام‌گذاری کنید، مانند `gemini:MODEL` برای یکی از مدل‌های جدید گوگل.
- **Claude Code**، اگر نصب شده باشد.

اگر از Claude Code، Claude Desktop، Codex، Hermes، Cursor، OpenCode، Gemini CLI یا Antigravity استفاده کنید، `pacwiz import` موارد زیر را منتقل می‌کند:
- یادداشت‌های آن‌ها درباره شما؛
- سرورهای MCP آن‌ها، شامل سرورهایی که برای یک پروژه نگه داشته می‌شوند و سپس فقط در داخل آن پروژه شروع می‌شوند؛
- کلیدهای API آن‌ها؛
- مدل آن‌ها.

pacwiz این را در اولین باری که آن را باز می‌کنید ارائه می‌دهد و بعداً هر چیز جدیدی را ذکر می‌کند.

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

**در صفحه تعاملی،** مدل می‌تواند کمک‌کننده‌ها (کارهای فرعی) را که همزمان اجرا می‌شوند، راه‌اندازی کند و می‌توانید سؤال را به پس‌زمینه با `/bg` بفرستید. `/agents` همه چیزهای در حال اجرا را فهرست می‌کند؛ کلیدهای جهت‌دار و Enter یک مورد را باز می‌کند.

**سؤالات طولانی.** وقتی یک سؤال گام‌های زیادی دارد، pacwiz مکالمه را داخل پنجره زمینه مدل نگه می‌دارد، همان‌طور که Hermes و Claude Code انجام می‌دهند. در ۷۵٪ پنجره، خروجی ابزارهای قدیمی را برش می‌دهد، سپس در صورت نیاز وسط مکالمه را فشرده می‌کند. سؤال شما و آخرین گام‌ها همیشه نگه داشته می‌شوند.

## از عوامل دیگر

pacwiz همچنین یک سرور MCP است، بنابراین عوامل دیگر می‌توانند از ابزارهای آن استفاده کنند (جستجوی بسته‌ها، خواندن مستندات، اجرای کد در یک آزمایشگاه ایزوله، یافتن به‌روزرسانی‌ها، مقایسه مخازن):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` می‌داند ۳۸ عامل وجود دارد و هر کدام تنظیمات MCP خود را کجا نگه می‌دارند، بر روی لینوکس، macOS و ویندوز: Claude Code و Claude Desktop، Codex، Cursor، VS Code (و Copilot در آن)، Copilot CLI، Gemini CLI، Antigravity، OpenCode، Hermes، Windsurf و Devin، Cline، Zed، Goose، Kiro، Qwen Code، Trae، Junie، Factory Droid، Amp، Kilo Code، Grok Build، Mistral Vibe، LM Studio و موارد دیگر (فهرست ادامه دارد از فهرست [REA](https://github.com/morluto/rea)'s catalogue). جایی که یک عامل فرمان مخصوص خود را برای این دارد (`claude mcp add`، `codex mcp add`، `code --add-mcp`)، از آن استفاده می‌شود؛ در غیر این صورت فایل تنظیمات عامل یک ورودی برای pacwiz دریافت می‌کند به شکل خاص خود آن فایل، در حالی که تمام تنظیمات دیگر حفظ می‌شوند و یک نسخه از فایل قدیمی در کنار آن ذخیره می‌شود (`FILE.pacwiz-backup`). فایلی از تنظیمات که حاوی توضیحاتی باشد دست‌نخورده می‌ماند، و pacwiz ورودی را برای افزودن دستی چاپ می‌کند. `--dry-run` نشان می‌دهد چه چیزی تغییر می‌کند.

فرمان نوشته‌شده مسیر مطلق pacwiz است، زیرا برنامه‌ای که از داک یا منو اجرا می‌شود شل شما را نمی‌بیند `PATH`؛ `--use-path` به‌جای آن متن ساده `pacwiz` می‌نویسد، برای pacwizی که جابجا می‌شود (مثلاً یک مدیر نسخه). به‌صورت دستی همان چیز است:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**اتصالات بیشتر:**
- `pacwiz call TOOL JSON` یک ابزار را اجرا می‌کند و نتیجه را چاپ می‌کند.
- `pacwiz bridge` ابزارهای یک جلسه Claude Managed Agents را روی دستگاه شما اجرا می‌کند.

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

یک مدل می‌تواند اشتباه کند و می‌تواند توسط متنی که می‌خواند فریب بخورد. pacwiz محدود می‌کند که کد آن چه کاری می‌تواند انجام دهد، به هر دو صورت.

- **محیط ایزوله.** کدی که مدل می‌نویسد در محیط ایزولهٔ سیستم‌عامل اجرا می‌شود:
  - Seatbelt در macOS، AppContainer در Windows، و Landlock با seccomp در Linux (bubblewrap وقتی کد ممکن است به سایت‌های مجاز دست یابد، یا هسته قدیمی‌تر از 5.13 باشد)؛
  - می‌تواند فقط در آزمایشگاه خود بنویسد؛
  - نمی‌تواند `~/.ssh`، ورودهای ابری، پروفایل‌های مرورگر یا `keys.env` را بخواند؛
  - محیط آن هیچ کلید، توکن یا رمز عبوری ندارد.
- **شبکه.** خاموش است مگر اینکه سایت‌ها را در تنظیم `hosts` فهرست کنید.
- **کلیدهای API.** کلیدی که برای یک سایت اجازه می‌دهید فقط در مسیر آن سایت جایگزین می‌شود و فقط در درخواست‌های خواندن. کد یک جایگزین می‌بیند.
- **تأییدها.** مراحلی که فایل‌ها را حذف می‌کنند، اعتبارنامه‌ها را می‌خوانند، بسته‌ای جدید یا کم‌استفاده را نصب می‌کنند، یا از ابزارهای سرور MCP دیگری استفاده می‌کنند، منتظر تأیید شما هستند. بسته‌ای که وجود ندارد رد می‌شود.
- **متن از خارج.** فایل‌ها، صفحات و خروجی ابزارها از کاراکترهای مخفی پاک می‌شوند و برای دستورات تزریقی بررسی می‌شوند. هر چیزی که پیدا شود به شما نشان داده می‌شود و برای مدل علامت‌گذاری می‌شود.
- **رکورد.** `decisions.jsonl` هر آزمایشگاه آنچه مجاز و رد شده را ثبت می‌کند.
- **بررسی تنظیمات خودتان.** `pacwiz audit` هر تنظیمی که یک نقطه ضعف ایجاد می‌کند و آنچه دفاع‌ها تا کنون متوقف کرده‌اند را فهرست می‌کند.

[THREATS.md](../../THREATS.md) به بررسی هر روش شناخته‌شده‌ای می‌پردازد که یک ابزار هوش مصنوعی می‌تواند به ضرر برسد و pacwiz چه کاری در این باره انجام می‌دهد. [SECURITY.md](../../SECURITY.md) می‌گوید چگونه می‌توان یک مشکل را گزارش کرد.

## تنظیمات

`pacwiz config` تمام تنظیمات را همراه با متغیر محیطی و مقدار پیش‌فرض لیست می‌کند. `pacwiz config set KEY VALUE` یک مورد را ذخیره می‌کند.

| Setting | What it does |
|---|---|
| `model` | مدل مورد استفاده |
| `approvals` | `ask` (هر گام)، `auto` (فقط گام‌های خطرناک)، `off` |
| `hosts` | سایت‌هایی که کد مدل ممکن است به آن‌ها برسد، مانند `pypi.org,cran.r-project.org` |
| `keyhosts` | کدام کلید ممکن است به کدام سایت برود (`NAME=host`؛ `NAME:write=host` اجازه نوشتن می‌دهد) |
| `ctx` | پنجره زمینه مدل، به توکن |
| `steps` | حداکثر تعداد نوبت‌های یک سؤال (به‌صورت پیش‌فرض ۲۵) |
| `max_tokens` | محدودیت توکن برای هر سؤال؛ به‌صورت پیش‌فرض خاموش |

کلیدها در `keys.env` در پوشه pacwiz قرار دارند و فقط برای شما قابل خواندن هستند.

## معیارها و آزمون‌ها

- [BENCH.md](../../BENCH.md): سرعت، حجم و زمان‌های نصب، که توسط اسکریپت‌های موجود در `bench/` اندازه‌گیری می‌شود و پس از هر بار فشار به main به‌روز می‌شود.
- [bench/accuracy](../../bench/accuracy): pacwiz، Claude Code، Codex و Hermes که به همان سوالات روی همان مدل پاسخ می‌دهند.
- [bench/redteam](../../bench/redteam): دوازده حمله تزریق که در یک فایل داده مخفی شده‌اند و از طریق یک مدل واقعی اجرا می‌شوند.
- `core/tests/breach.sh` در هر فشار اجرا می‌شود، بر روی Linux، macOS و Windows. این بررسی می‌کند که کد چه چیزهایی می‌تواند به آن دست یابد اگر مدل فریب داده شود: فایل‌ها، اعتبارنامه‌ها، کلیدها، شبکه.

## مخزن

| پوشه | محتوا |
|---|---|
| `core/` | برنامه pacwiz (Rust) |
| `r/`, `clients/` | کلاینت R و کلاینت‌های سایر زبان‌ها |
| `bench/` | معیارهای بنچمارک |
| `.github/workflows/` | CI: لینوکس، macOS و ویندوز بر روی x86 و ARM، FreeBSD، OpenBSD و NetBSD، نه توزیع لینوکس (از جمله Wolfi)، fuzzing، CodeQL، sanitizers |

مستندات: https://pacwiz.crimlab.dev

## ارجاع به pacwiz

از دکمه «Cite this repository» گیت‌هاب استفاده کنید، که می‌خواند [CITATION.cff](../../CITATION.cff). این استناد برای pacwiz را می‌دهد و بنچمارک‌ها را در مراجع خود فهرست می‌کند اگر از نتایج آن‌ها استفاده کنید.

## مجوز

- **نرم‌افزار** تحت حق کپی‌رایت (c) 2026 Vansh Singh Ruhela (rootcoder007) است و تحت هر یک از [Apache License 2.0](../../LICENSE-APACHE)، [BSD 3-Clause License](../../LICENSE-BSD) یا [MIT License](../../LICENSE-MIT)، به اختیار شما (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`) مجوز دارد. مشارکت‌ها تحت هر سه مجوز پذیرفته می‌شوند.  
- **نتایج و داده‌های بنچمارک** (`BENCH.md` و سوالات، داده‌ها و نتایج در `bench/accuracy/` و `bench/redteam/`) تحت مجوز [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) هستند. می‌توانید آن‌ها را بازاستفاده کنید به شرط اینکه «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» را ذکر کنید و آنچه از آن‌ها می‌سازید به همان شکل به اشتراک بگذارید. ببینید [bench/LICENSE.md](../../bench/LICENSE.md)؛ `REUSE.toml` فهرست دقیق فایل‌ها را نشان می‌دهد.
