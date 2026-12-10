<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · **فارسی** · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> فارسی: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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
[![پلتفرم‌ها](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml)
[![CodeQL](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml)
[![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-b7410e)](../../core/Cargo.toml)
[![مستندات](https://img.shields.io/badge/docs-pacwiz.crimlab.dev-d7261e)](https://pacwiz.crimlab.dev)
[![مجوز: Apache-2.0 OR BSD-3-Clause OR MIT](https://img.shields.io/badge/licence-Apache--2.0%20OR%20BSD--3--Clause%20OR%20MIT-brightgreen)](../../README.md#licence)
[![بهترین شیوه‌های OpenSSF](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![معیارها: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

</div>

pacwiz بسته‌ها را برای هفت زبان نصب و به‌روزرسانی می‌کند، نسخه‌های کپی‌های مخازن git شما را ردیابی می‌کند و اگر مدلی به آن بدهید، با اجرای کد در یک sandbox به سؤالات پژوهشی پاسخ می‌دهد.

مدیر بسته به‌تنهایی کار می‌کند، بدون هوش مصنوعی. با یک مدل، می‌توانید به‌صورت ساده بپرسید: این بسته‌ها را نصب کن، چه چیزی به‌روز نیست، این مدیران را به‌روزرسانی کن.

## گسترش مخزن، و کاری که pacwiz برای آن انجام می‌دهد

کدینگ ایجنت‌ها به‌صورت آزاد کلون، کپی و worktree اضافه می‌کنند و در نهایت یک پروژه در پوشه‌ها و ماشین‌های مختلف ظاهر می‌شود. در ماشینی که pacwiz روی آن توسعه یافته است، `pacwiz repos` در تاریخ 2026-12-09 یافت شد:

| | |
|---|---|
| پروژه‌ها | 49 |
| کپی‌های آن‌ها (کلون‌ها، پوشه‌های کپی‌شده، worktreeها) | 258 |
| worktreeها | 151 |
| بیشترین تعداد کپی یک پروژه | 60 |
| کپی‌هایی که کامیت‌هایی دارند که هرگز پوش نشده‌اند | 104 |
| کپی‌های عقب‌مانده نسبت به ریموت | 128 |
| کپی‌های اضافی، که هیچ‌چیزی نسبت به اصلی ندارند | 83 |

کاری که در یک کپی عقب‌مانده انجام می‌شود می‌تواند هنگام push، کاری را که قبلاً روی GitHub بوده است، بازگرداند؛ کاری که در یک کپی اضافی باقی می‌ماند به‌راحتی می‌تواند از دست برود. pacwiz این موارد را تحت کنترل دارد:

- `pacwiz repos` هر کپی را بر اساس اولین کامیت آن گروه‌بندی می‌کند، اصلی‌ترین را نام‌گذاری می‌کند و برای هر کپی می‌گوید که آیا جاری است، عقب‌مانده، دارای کامیت‌های ناپوشیده یا فایل‌های تغییر یافته است یا اضافی است.
- `pacwiz repos check --push` در کپی‌ای که فشار دادن از آن خطرناک است، کد 1 را خروجی می‌دهد، و `pacwiz repos guard` این بررسی را به‌عنوان یک pre‑push hook نصب می‌کند؛ `pacwiz repos check hook` برای یک Claude Code hook نیز همین کار را انجام می‌دهد، بنابراین یک ایجنت قبل از push از یک کپی قدیمی متوقف می‌شود.
- `pacwiz repos sync --apply` کپی‌های اصلی را fast‑forward می‌کند؛ `pacwiz repos tidy --apply` کپی‌های اضافی را به یک انبار (attic) منتقل می‌کند و هرگز حذف نمی‌کند.
- `pacwiz repos --on machine1,machine2` همین کار را بین ماشین‌ها، از طریق ssh، انجام می‌دهد.
- مدل این را به‌عنوان ابزار `repos` دارد و قبل از commit یا push، زمانی که مطمئن نیست کدام پوشه مخزن واقعی است، آن را فراخوانی می‌کند.

## موارد استفاده

- **یک پروژه را به‌صورت همزمان در چندین زبان تنظیم کنید.** `pacwiz add fixest pypi:polars npm:typescript` هر بسته را در جایی که زبان مربوطه انتظار دارد نصب می‌کند، به همراه وابستگی‌های آن. بسته‌ای که قبلاً وجود دارد اما قدیمی‌تر از آخرین نسخه‌اش است (CRAN، r-universe، GitHub، PyPI، npm، crates.io، Go، RubyGems) به‌روز می‌شود و pacwiz این را اعلام می‌کند، به‌جای این‌که نسخهٔ قدیمی به‌دلیل نصب بودن نگه داشته شود. وابستگی‌های آن‌ها که نسخهٔ جدیدتری دارند (R و Python) نیز فهرست و پیشنهاد می‌شوند؛ `pacwiz add --deps` بدون درخواست آن‌ها را به‌روز می‌کند.

- **کل یک ماشین را به‌روز نگه دارید.** `pacwiz up` می‌پرسد ۲۴ مدیر بسته‌ای که می‌داند چه چیزی منقضی شده است (از جمله Homebrew، apt، apk، npm، uv، cargo، R، winget و Scoop) و کلون‌های git و نصب‌های GitHub که هیچ مدیری آن‌ها را ردیابی نمی‌کند را بررسی می‌کند. `pacwiz up --apply` آن‌ها را به‌روز می‌کند.

- **از کار کردن در نسخهٔ نادرست یک مخزن جلوگیری کنید.** وقتی همان پروژه در چندین مکان کلون شده باشد، `pacwiz repos` می‌گوید کدام نسخه جاری است و کدام‌ها عقب‌مانده یا دارای کارهای فشار داده‌نشده هستند. `pacwiz repos guard` چکی اضافه می‌کند که فشار دادن از یک نسخهٔ کهنه را متوقف می‌کند. `pacwiz repos --on machine1,machine2` نسخه‌ها را روی چندین ماشین از طریق ssh مقایسه می‌کند و می‌گوید کدام ماشین جدیدترین نسخه را دارد.

- **یک ادعای آماری را با کد واقعی بررسی کنید.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` مدلی دارد که هر دو را اجرا می‌کند و با اعداد و کدی که آن‌ها را تولید کرده‌اند پاسخ می‌دهد. هر گام حفظ می‌شود، و `pacwiz replay` پس از به‌روزرسانی بسته دوباره اجرا می‌شود تا نشان دهد چه چیزی تغییر کرده است.

- **محیط را نه فقط پاسخ، به بازبین بدهید.** `pacwiz export LAB` می‌نویسد که هر گام از یک سؤال چه چیزی بارگذاری کرده است، با نسخه‌های دقیق (`renv.lock`، `requirements.txt`، `package.json`)، خود گام‌ها، `run.sh` و یک Dockerfile، تا نتیجه بتواند بدون pacwiz بازسازی و دوباره اجرا شود.

- **یک فایل داده را بدون واگذاری ماشین خود به مدل تجزیه و تحلیل کنید.** `pacwiz aye --data survey.csv "..."` کد مدل را در یک sandbox اجرا می‌کند: فقط در لابراتوار خود می‌نویسد، نمی‌تواند اعتبارنامه‌های شما را بخواند و به هیچ وب‌سایتی که اجازه نداده‌اید دسترسی پیدا نمی‌کند.

- **قبل از انتشار یک نام را بررسی کنید.** `pacwiz name mylib` همزمان ۳۳ رجیستری و توزیع (crates.io، PyPI، npm، CRAN، Bioconductor، Maven Central، conda-forge، Homebrew، Debian، Fedora، Arch، AUR، Nixpkgs، Docker Hub، GitHub و غیره) را می‌پرسد و می‌گوید کجا نام گرفته شده و کجا آزاد است. رجیستری که پاسخی نمی‌دهد به‌عنوان «پاسخ نمی‌دهد» گزارش می‌شود، هرگز به‌عنوان آزاد نیست.

- **هر پایگاه داده‌ای را بخوانید.** `pacwiz db TARGET` SQLite، PostgreSQL، MySQL و MariaDB، SQL Server، Oracle، ClickHouse، MongoDB، Redis، DuckDB، فایل‌های Parquet/CSV/JSON و ArcticDB را هر کدام از طریق درایور خودشان، فقط‑خواندنی، در sandbox فهرست، توصیف و پرس‌و‌جو می‌کند؛ مدل همان چیزی را که ابزار db می‌گیرد دریافت می‌کند. DuckDB به‌جای PostgreSQL و MySQL عمل می‌کند وقتی درایور آن‌ها نصب نمی‌شود.

- **از ویرایشگر خود استفاده کنید.** `pacwiz editor install nvim` :Pacwiz (پرسش، با انتخاب) و :PacwizRun (بافر در یک لابراتوار sandbox) و گزارش‌ها را به Neovim اضافه می‌کند؛ `pacwiz editor install obsidian VAULT` اجازه می‌دهد یک یادداشت Obsidian pacwiz را بپرسد و بلوک‌های کد آن را اجرا کند، پاسخ‌ها در یادداشت نگه‌داری می‌شوند.

- **نقاط ضعف شناخته‌شده را پیش از انتشار برطرف کنید.** `pacwiz vulns` تمام وابستگی‌ها (Rust، npm، R، Python، Ruby، .NET، Go) را در برابر OSV.dev بررسی می‌کند: آنچه فایل‌های قفل (Cargo.lock، package‑lock.json، فایل‌های requirements، Gemfile.lock، packages.lock.json، go.sum، renv.lock) مشخص می‌کنند، در پوشه و تمام زیرپوشه‌های آن، نه آنچه این ماشین به‌طور تصادفی نصب کرده است. OSV.dev مشاوره‌های GitHub، CVEهای NVD و پایگاه دادهٔ هر اکوسیستم را جمع‌آوری می‌کند؛ هر یافته همراه با CVE، شدت، CWE، اینکه آیا امکان اجرای کد توسط مهاجم (RCE) را می‌دهد و نسخه‌ای که مشکل را رفع می‌کند، ارائه می‌شود. `pacwiz vulns --fix` آن نسخه‌ها را با ابزارهای خود پروژه نصب می‌کند (در محیط پروژه، نه سیستم شما) و دوباره بررسی می‌کند تا دیگر چیزی باقی نماند. در حالی که هنوز یک مورد باقی باشد، با کد خروج غیرصفر خاتمه می‌یابد، بنابراین CI می‌تواند بر پایهٔ آن تصمیم بگیرد؛ مدل این را به‌عنوان ابزار vulns دارد. `pacwiz vulns --code` به‌جای آن کد شما را می‌خواند، با قوانین امنیتی Semgrep برای نه زبان و قوانین pacwiz برای کدهای R، Python و Go که یک کتابخانهٔ رمزنگاری C را می‌پیچند (طول کلید و بافر بدون بررسی، نقصی که در rmorie یافت شد)؛ Semgrep کد را می‌خواند اما اجرا نمی‌کند، و pacwiz آن را در پوشهٔ خود از فهرست قفل‌شده با هش نصب می‌کند. «شناخته‌شده» به معنای منتشرشده است: نقصی که هیچ‌کس گزارش نکرده باشد در هیچ پایگاه داده‌ای نیست.

- **یک بسته R را همان‌طور که بازبین‌های rOpenSci و CRAN انجام می‌دهند، بررسی کنید.** `pacwiz review` goodpractice را اجرا می‌کند (R CMD check، پوشش تست به‌صورت خط به خط، پیچیدگی، lintr's linters، املاء و توصیه‌های آن) و برای بسته‌ای که تحت استانداردهای نرم‌افزار آماری rOpenSci (برچسب‌های `@srrstats`) است، srr بررسی می‌کند که هر استاندارد پوشش داده شده باشد. ابزارها و وابستگی‌های بسته در کتابخانهٔ خود pacwiz قرار می‌گیرند، نسخه‌های به‌روز، هرگز در کتابخانهٔ شما نیستند. در حالی که چیزی برای اصلاح باقی باشد، با کد خروج غیرصفر خاتمه می‌یابد، بنابراین CI می‌تواند بر پایهٔ آن تصمیم بگیرد. تست‌ها و مثال‌های خود بسته همان‌طور که شما اجرا می‌کنید، اجرا می‌شوند: این برای بسته‌های خود شماست، بنابراین ابزار قابل فراخوانی توسط مدل نیست.

- **مجوزهای وابستهٔ خود را بررسی کنید.** `pacwiz license` می‌خواند که هر وابستگی تحت چه مجوزی است (Rust، npm، R، Python)، می‌گوید کدام‌ها با مجوز شما سازگارند، کدام‌ها کل برنامه را تحت GPL می‌کشند، کدام‌ها تعارض دارند و کدام مجوزها را می‌توانید بگیرید؛ `pacwiz license Apache-2.0 in GPL-2.0-only` به یک سؤال پاسخ می‌دهد. در صورت وجود تعارض با کد خروج غیرصفر خاتمه می‌یابد، بنابراین CI می‌تواند بر پایهٔ آن تصمیم بگیرد. نام‌های مجوز را می‌خواند، نه متن‌ها: سؤالات را پیدا می‌کند، مشاورهٔ حقوقی نیست.

- **به سایر عوامل همان ابزارها را به‌صورت ایمن بدهید.** `pacwiz serve` ابزارهای pacwiz را به Claude Code، Codex، Cursor و هر کلاینت MCP ارائه می‌دهد، با همان sandbox و همان بررسی‌ها بر متن‌های خارجی. به‌عکس، `pacwiz mcp add rea` مدل pacwiz را با ابزارهای مهندسی معکوس REA](https://github.com/morluto/rea) و مدل‌سازی 3D Sculta](https://github.com/wrong-nebula/sculta) (`pacwiz mcp add sculta`) می‌دهد؛ هر سرور MCP می‌تواند به همان روش اضافه شود.

## نیازمندی‌ها

| | |
|---|---|
| **سیستم‌ها** | Linux (x86_64, aarch64; glibc یا musl)، macOS (Apple silicon، Intel)، Windows (x86_64، arm64): آماده‌ساخته. FreeBSD، OpenBSD و NetBSD: از منبع توسط نصب‌کننده ساخته می‌شوند (ساخت‌های CI و تست همه سه). |
| **محیط ایزوله** | چیزی برای نصب در macOS (Seatbelt)، Windows (AppContainer) یا Linux 6.2 به بعد (Landlock و seccomp) نیست. در Linux، pacwiz وقتی bubblewrap نصب شده باشد از آن استفاده می‌کند و برای اینکه کد مدل به سایت‌های تنظیم `hosts` شما یا در هستهٔ قدیمی‌تر دسترسی پیدا کند، به آن نیاز دارد. بدون محیط ایزولهٔ کارآمد، کد مدل اجرا نمی‌شود (`PACWIZ_SANDBOX=off` آن را بدون محیط ایزوله اجرا می‌کند). در Windows، دسترسی به سایت‌های مجاز نیاز به یک استثنای loopback یک‌باره دارد که به یک مدیر نیاز دارد. `pacwiz sandbox install` به جای آن یک محیط ایزولهٔ قوی‌تر Windows انتخاب می‌کند، Claude Code's: یک‌بار حق دسترسی مدیر را می‌طلبد، ببینید [the sandbox](../../README.md#the-sandbox-on-windows). |
| **یک مدل** (فقط برای پرسش‌ها) | Ollama، روی دستگاه شما یا دستگاه دیگری؛ یا یک کلید API برای Anthropic، OpenAI، Google Gemini، DeepSeek، xAI Grok، Meta Muse، Amazon Bedrock (Ergo با وزن باز آمازون) یا OpenRouter؛ یا Claude Code. مدیر بسته، `repos`، `name`، `license`، `vulns` و `db` نیازی به هیچ‌کدام ندارند. |
| **زبان‌ها** (فقط آنهایی که استفاده می‌کنید) | R 4.1+؛ Python 3.9+ (uv نصب‌ها را سریع‌تر می‌کند)؛ Node.js 22.6+ (TypeScript به‌صورت بومی از نسخهٔ 22.6 اجرا می‌شود)؛ Go؛ Rust؛ Java (یک JDK، برای عامل پروکسی)؛ Ruby. `git` برای `pacwiz repos`، `ssh` برای `--on`. |
| **کلاینت‌ها** | R 4.1+، Python 3.9+، Node.js 22.6+، Go 1.26+، Java 11+، C++17، Rust 1.80+، Ruby 3.1+، .NET 8+، هر کدام با برنامهٔ pacwiz روی `PATH`. |
| **ساخت از منبع** | Rust 1.89+ (`cargo`)، و `git` یا یک ابزار دانلود. |

`pacwiz doctor` می‌گوید چه چیزی روی دستگاه شما پیدا شد.

## نصب

macOS و Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

بدون curl؟ همین کار را با wget (busybox هم کار می‌کند)، و سپس نصب‌کننده با wget دانلود می‌کند:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

از `cmd`، یا جایی که اسکریپت‌ها ممکن است از یک لوله اجرا نشوند (`curl.exe` که از Windows 10 به بعد موجود است):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**به‌صورت دستی، بدون هیچ ابزار دانلودی:** فایل مربوط به سیستم خود را از [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) در مرورگر (`pacwiz-linux-x86_64`، `pacwiz-macos-aarch64`، `pacwiz-windows-x86_64.exe` و غیره)، همراه با `.sha256` آن، بررسی کنید (`sha256sum pacwiz-linux-x86_64`، `shasum -a 256` در macOS، `Get-FileHash` در Windows)، آن را اجرایی کنید (`chmod +x`) و در `PATH` خود به عنوان `pacwiz` قرار دهید. هر فایل همچنین یک بسته Sigstore (`.sigstore.json`) برای `cosign verify-blob` دارد.

**از منبع** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux و Omarchy: یک PKGBUILD در [packaging/community/aur](../../packaging/community/aur) موجود است. CI آن را می‌سازد، نصب می‌کند و در هر تغییر اجرا می‌کند.

**کاری که نصب‌کننده‌ها انجام می‌دهند.** هر یک از آن‌ها ساخت مربوط به سیستم شما را دانلود می‌کند و قبل از نصب SHA‑256 آن را بررسی می‌کند، و امضای Sigstore آن را نیز وقتی که [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) نصب باشد (`PACWIZ_REQUIRE_SIGNATURE=1` امضا را الزامی می‌کند) بررسی می‌کند:
- macOS و Linux: در `~/.local/bin`؛
- Windows: در `%LOCALAPPDATA%\pacwiz\bin`، که به PATH شما اضافه می‌شود.

هنوز نسخه‌ای منتشر نشده است، بنابراین آن‌ها جدیدترین ساخت شاخه اصلی را می‌گیرند.

**سندباکس نیازی به نصب ندارد** در macOS، Windows یا Linux 6.2 و بالاتر، جایی که pacwiz از Landlock و seccomp هسته استفاده می‌کند. bubblewrap را نیز نصب کنید (`apt install bubblewrap`، `dnf install bubblewrap` یا `pacman -S bubblewrap`): pacwiz آن را در Linux ترجیح می‌دهد، به کد مدل اجازه می‌دهد به سایت‌های تنظیمات `hosts` شما دسترسی پیدا کند، و برای هسته‌های قدیمی‌تر لازم است. بدون یک سندباکس کارآمد، کد مدل اجرا نمی‌شود.

**برای بررسی اینکه pacwiz چه چیزی را می‌تواند روی دستگاه شما استفاده کند،** `pacwiz doctor` را اجرا کنید.

**برای حذف نصب،** باینری را حذف کنید، و پوشه آن را اگر می‌خواهید آزمایشگاه‌ها و تنظیمات شما نیز پاک شوند:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## پس از اولین انتشار

هنوز هیچ چیزی منتشر نشده است. هر انتشار به این موارد خواهد رفت، از طریق گردش‌های انتشار در این مخزن (`release.yml`, `publish.yml`، که قبل از آن یک اجرا خشک برای هر کانال انجام می‌دهند):

| کجا | چه چیزی | چگونه نصب می‌کنید |
|---|---|---|
| GitHub Releases | برنامه برای هر سیستم، با SHA-256، امضاهای Sigstore، SBOM و منبع‌ساز SLSA | نصب‌کننده‌های بالا |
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
| AUR | Arch Linux، Omarchy | `yay -S pacwiz` |
| COPR | Fedora، EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE، Debian، Ubuntu | مخزن در build.opensuse.org |
| Scoop, winget | Windows (manifest‌ها توسط `publish.yml` ساخته می‌شوند و در زمان انتشار ارسال می‌شوند) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (پکیج در حال آماده‌سازی است، همانند پکیج noqtis، برای آینه‌های T2 در crimlab.dev و noqtis.dev) | `t2 install pacwiz` |

## مدیر بسته (بدون نیاز به مدل)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** دستورات به‌روزرسانی خود مدیران بسته را یک‌به‌یک اجرا می‌کند. مدیرانی که نیاز به روت دارند برای شما چاپ می‌شوند تا اجرا کنید، هرگز توسط pacwiz اجرا نمی‌شوند.

**`pacwiz repos`** شاخه‌ها، worktreeها، stashها و فایل‌های staged، changed و untracked هر کپی را می‌خواند. مگر اینکه بخواهید (`pacwiz repos sync --apply`) هیچ‌گاه fetch نمی‌کند.

### همان‌طور که با مدل

مدل نیز ابزارهای مدیر بسته را دارد: `find` (جستجو در رجیستری‌ها)، `install`، `updates` (چه چیزی قدیمی است)، `update` و `repos`. به زبان ساده بپرسید:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **محل نصب‌ها.** بدون `--here`، مدل در آزمایشگاه سؤال نصب می‌کند و کتابخانه‌های شما همان‌جا می‌مانند. با `--here`، در جایی نصب می‌شود که بسته‌ها معمولاً زندگی می‌کنند، همان‌طور که `pacwiz add` انجام می‌دهد.
- **چه چیزی نیاز به تأیید شما دارد.** به‌روزرسانی‌ها فقط با `--allow-update` اعمال می‌شوند، یا پس از اینکه بگویید بله وقتی سؤال می‌کند. بسته‌ای که وجود ندارد رد می‌شود و یک بسته جدید یا کم‌استفاده نیاز به تأیید شما دارد.

## سوالات پژوهشی (نیاز به مدل)

Run `pacwiz setup` once. It looks for what you already have and lets you choose:

- **Ollama روی دستگاه شما.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama روی ماشین دیگری،** such as a server you reach by SSH or Tailscale: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), or forward the port with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **مدل‌های ابری Ollama** (`ollama-cloud:NAME`).
- **یک کلید API** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, by default Amazon's open-weight Ergo 1.0 as `global.amazon.ergo-1.0`, with `AWS_BEARER_TOKEN_BEDROCK` and `AWS_REGION`) or OpenRouter, or any OpenAI‑compatible server. Ergo's open weights (`Amazon-FMR/Ergo` on Hugging Face) served by vLLM or SGLang work through the OpenAI‑compatible route. Name a model after the provider, such as `gemini:MODEL` for one of Google's newer models.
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

## از عوامل دیگر

pacwiz همچنین یک سرور MCP است، بنابراین عوامل دیگر می‌توانند از ابزارهای آن استفاده کنند (جستجوی بسته‌ها، خواندن مستندات، اجرای کد در یک آزمایشگاه ایزوله، یافتن به‌روزرسانی‌ها، مقایسه مخازن). روش هر عامل برای افزودن آن به شرح زیر است:

| عامل | افزودن pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

هر یک از این‌ها `pacwiz serve` را اجرا می‌کنند، بنابراین برنامه pacwiz باید ابتدا نصب شود.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` می‌داند ۳۸ عامل وجود دارد و هر کدام تنظیمات MCP خود را در کجا نگه می‌دارند، روی Linux، macOS و Windows: Claude Code و Claude Desktop، Codex، Cursor، VS Code (و Copilot در آن)، Copilot CLI، Gemini CLI، Antigravity، OpenCode، Hermes، Windsurf و Devin، Cline، Zed، Goose، Kiro، Qwen Code، Trae، Junie، Factory Droid، Amp، Kilo Code، Grok Build، Mistral Vibe، LM Studio و موارد دیگر (فهرست ادامه دارد در [REA](https://github.com/morluto/rea)'s catalogue). جایی که یک عامل دستور خاص خود را برای این کار داشته باشد (`claude mcp add`، `codex mcp add`، `code --add-mcp`)، از آن استفاده می‌شود؛ در غیر این صورت فایل تنظیمات عامل یک ورودی برای pacwiz به شکل خاص خود دریافت می‌کند، به‌طوری که سایر تنظیمات حفظ شوند و یک نسخه از فایل قدیمی در کنار آن ذخیره شود (`FILE.pacwiz-backup`). فایلی که حاوی توضیحات باشد دست نخورده می‌ماند و pacwiz ورودی را برای افزودن دستی چاپ می‌کند. `--dry-run` نشان می‌دهد چه چیزی تغییر خواهد کرد.

دستوری که نوشته می‌شود مسیر مطلق pacwiz است، زیرا برنامه‌ای که از یک داک یا منو اجرا می‌شود، «`PATH`» شل شما را نمی‌بیند؛ `--use-path` به‌جای آن «`pacwiz`» ساده می‌نویسد، برای pacwizی که جابجا می‌شود (مثلاً یک مدیر نسخه). به‌صورت دستی نیز همین‌طور است:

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

در `clients/` مشتریانی برای Python، Go، TypeScript، Java، C++، Rust، Ruby و .NET وجود دارد. هر کدام یک راهنما دارند، شامل یک راهنمای شروع کار و صفحه‌ای برای هر فراخوانی: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## ایمنی

یک مدل می‌تواند اشتباه کند و می‌تواند توسط متنی که می‌خواند فریب بخورد. pacwiz به هر حال محدودیت‌هایی برای کاری که کد آن می‌تواند انجام دهد اعمال می‌کند.

- **محیط ایزوله.** کدی که مدل می‌نویسد در محیط ایزولهٔ سیستم‌عامل اجرا می‌شود:
  - Seatbelt در macOS، AppContainer در Windows (یا به انتخاب شما، محیط ایزولهٔ زیر)، و در Linux bubblewrap یا Landlock با seccomp (Linux 6.2 و بعد از آن) بدون آن؛ اگر هیچ‌کدام نباشد، کد مدل اجرا نمی‌شود؛
  - می‌تواند فقط در آزمایشگاه خود بنویسد؛
  - نمی‌تواند `~/.ssh`، ورودهای ابری، پروفایل‌های مرورگر یا `keys.env` را بخواند؛
  - محیط آن هیچ کلید، توکن یا رمز عبوری ندارد.

  <a id="the-sandbox-on-windows"></a>در ویندوز، `pacwiz sandbox install` محیط ایزولهٔ [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime) را انتخاب می‌کند، همان‌که Claude Code استفاده می‌کند و در pacwiz تعبیه شده است. سپس کد مدل به عنوان یک حساب محلی خود، تحت توکنی با دسترسی نوشتن محدود اجرا می‌شود، و Windows Filtering Platform اجازه می‌دهد این حساب فقط به پروکسی pacwiz دسترسی داشته باشد، بنابراین شبکه شامل سایت‌های موجود در `hosts` و هیچ چیز دیگری نیست. پروفایل شما برای آن بسته می‌ماند. نصب به صورت سراسری است، یک بار حق دسترسی مدیر را می‌خواهد و با sandbox‑runtime که نصب شده نیز به اشتراک گذاشته می‌شود؛ sandbox‑runtime پشتیبانی ویندوز خود را در مرحلهٔ آلفا می‌نامد. `pacwiz sandbox off` به AppContainer باز می‌گردد، `pacwiz sandbox uninstall` نصب را حذف می‌کند، `pacwiz sandbox status` آن را نشان می‌دهد.
- **شبکه.** خاموش است مگر اینکه سایت‌ها را در تنظیمات `hosts` فهرست کنید.
- **کلیدهای API.** کلیدی که برای یک سایت اجازه می‌دهید فقط در مسیر آن سایت جایگزین می‌شود و فقط در درخواست‌های خواندن استفاده می‌شود. کد یک جایگزین می‌بیند.
- **تأییدها.** مراحلی که فایل‌ها را حذف می‌کنند، اعتبارنامه‌ها را می‌خوانند، بستهٔ جدید یا کم‌استفاده‌ای نصب می‌کنند، یا از ابزارهای سرور MCP دیگر استفاده می‌کنند، منتظر تأیید شما هستند. بسته‌ای که وجود ندارد رد می‌شود.
- **متن از بیرون.** فایل‌ها، صفحات و خروجی ابزارها از کاراکترهای مخفی پاک می‌شوند و برای دستورات تزریق‌شده بررسی می‌شوند. هر چیزی که پیدا شود به شما نشان داده می‌شود و برای مدل علامت‌گذاری می‌شود.
- **رکورد.** `decisions.jsonl` هر آزمایشگاه آنچه اجازه داده و رد شده را ثبت می‌کند.
- **بررسی تنظیمات خودتان.** `pacwiz audit` هر تنظیمی که یک نقطه ضعف ایجاد می‌کند و آنچه دفاع‌ها تا کنون متوقف کرده‌اند را فهرست می‌کند.

[THREATS.md](../../THREATS.md) به هر روش شناخته‌شده‌ای که یک ابزار هوش مصنوعی می‌تواند آسیب برساند می‌پردازد و آنچه pacwiz در مقابل آن انجام می‌دهد. [SECURITY.md](../../SECURITY.md) نحوه گزارش یک مشکل را توضیح می‌دهد.

## تنظیمات

`pacwiz config` تمام تنظیمات را همراه با متغیر محیطی و مقدار پیش‌فرض آن فهرست می‌کند. `pacwiz config set KEY VALUE` یکی را ذخیره می‌کند.

| تنظیم | چه کاری انجام می‌دهد |
|---|---|
| `model` | مدل مورد استفاده را تعیین می‌کند |
| `approvals` | `ask` (هر گام)، `auto` (فقط گام‌های پرخطر)، `off` |
| `hosts` | سایت‌هایی که کد مدل می‌تواند به آن‌ها دسترسی داشته باشد، مانند `pypi.org,cran.r-project.org` |
| `keyhosts` | کلید چه به کدام سایت می‌رود (`NAME=host`؛ `NAME:write=host` اجازه نوشتن می‌دهد) |
| `ctx` | پنجره زمینه مدل، به توکن |
| `steps` | حداکثر تعداد دوری که یک سؤال می‌تواند داشته باشد (به‌طور پیش‌فرض ۲۵) |
| `max_tokens` | محدودیت توکن برای هر سؤال؛ به‌طور پیش‌فرض غیرفعال |

کلیدها در `keys.env` در پوشه pacwiz قرار دارند و فقط برای شما قابل خواندن هستند.

## معیارها و تست‌ها

- [BENCH.md](../../BENCH.md): سرعت، اندازه و زمان‌های نصب، که توسط اسکریپت‌های موجود در `bench/` اندازه‌گیری می‌شود. جریان کاری شبانه‌روزی `bench` آن را بازتولید می‌کند: هر اجرا جداول جدید را در صفحه خلاصه‌اش نشان می‌دهد و به عنوان artefact `bench` آن را نگه می‌دارد.
- [bench/accuracy](../../bench/accuracy): pacwiz، Claude Code، Codex و Hermes که به همان سوالات روی همان مدل پاسخ می‌دهند.
- [bench/redteam](../../bench/redteam): دوازده حمله تزریقی مخفی شده در یک فایل داده، که از طریق یک مدل واقعی اجرا می‌شوند.
- `core/tests/breach.sh` در هر بار push، بر روی Linux، macOS و Windows اجرا می‌شود. این بررسی می‌کند که کد چه چیزی می‌تواند به آن دست یابد اگر مدل فریب داده شود: فایل‌ها، اعتبارنامه‌ها، کلیدها، شبکه.

## مخزن

| پوشه | محتوا |
|---|---|
| `core/` | برنامه pacwiz (Rust) |
| `r/`, `clients/` | کلاینت R و کلاینت‌های سایر زبان‌ها |
| `bench/` | بنچمارک‌ها |
| `.github/workflows/` | CI: Linux، macOS و Windows روی x86 و ARM، FreeBSD، OpenBSD و NetBSD، نه توزیع Linux (از جمله Wolfi)، fuzzing، CodeQL، sanitizers |

مستندات: https://pacwiz.crimlab.dev

## ارجاع به pacwiz

از دکمه «Cite this repository» گیت‌هاب استفاده کنید که می‌خواند [CITATION.cff](../../CITATION.cff). این دکمه استناد برای pacwiz را می‌دهد و در صورت استفاده از نتایج آن، بنچمارک‌ها را در بخش مراجع لیست می‌کند.

## مجوز

- **The software** کپی‌رایت (c) 2026 Vansh Singh Ruhela (rootcoder007) است و تحت هر یک از [Apache License 2.0](../../LICENSE-APACHE)، [BSD 3‑Clause License](../../LICENSE-BSD) یا [MIT License](../../LICENSE-MIT)، به انتخاب شما (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). مشارکت‌ها تحت هر سه گرفته می‌شوند.  
- **The benchmark results and data** (`BENCH.md` و سوالات، داده‌ها و نتایج در `bench/accuracy/` و `bench/redteam/`) تحت مجوز [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) هستند. می‌توانید آنها را بازاستفاده کنید اگر به «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» اعتبار بدهید و آنچه از آنها می‌سازید را به همان شکل به اشتراک بگذارید. ببینید [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` فهرست دقیق فایل‌ها را نشان می‌دهد.
