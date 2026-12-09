<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · **فارسی** · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> فارسی: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz بسته‌ها را برای هفت زبان نصب و به‌روزرسانی می‌کند، نسخه‌های کپی‌های مخازن git شما را ردیابی می‌کند و در صورتی که مدلی به آن بدهید، با اجرای کد در یک محیط ایزوله به سؤالات پژوهشی پاسخ می‌دهد.

مدیر بسته به‌تنهایی کار می‌کند، بدون هوش مصنوعی. با داشتن یک مدل، می‌توانید به زبان ساده از آن بخواهید: این بسته‌ها را نصب کن، چه چیزی به‌روز نیست، این مدیرها را به‌روزرسانی کن.

## گسترش مخازن، و کاری که pacwiz برای آن انجام می‌دهد

عامل‌های کدنویسی به‌راحتی مخازن را کلون، کپی و worktree اضافه می‌کنند، و همان پروژه در پوشه‌های متعدد و روی چندین دستگاه ظاهر می‌شود. در لپ‌تاپی که pacwiz روی آن توسعه می‌یابد، `pacwiz repos` در تاریخ 2026-12-09 یافت شد:

| | |
|---|---|
| پروژه‌ها | 49 |
| کپی‌های آن‌ها (کلون‌ها، پوشه‌های کپی‌شده، worktreeها) | 258 |
| worktreeها | 151 |
| بیشترین تعداد کپی از یک پروژه | 60 |
| کپی‌هایی که کامیت‌های هرگز پوش نشده را دارند | 104 |
| کپی‌هایی که نسبت به ریموت خود عقب هستند | 128 |
| کپی‌های اضافی، که هیچ‌چیزی که نسخه اصلی نداشته باشد ندارند | 83 |

کاری که در یک کپی عقب انجام می‌شود می‌تواند با push، کاری که قبلاً روی GitHub بوده را بازگرداند؛ کاری که در یک کپی اضافی باقی می‌ماند به‌راحتی می‌تواند گم شود. pacwiz این موارد را تحت کنترل دارد:

- `pacwiz repos` هر کپی را بر اساس اولین کامیتش گروه‌بندی می‌کند، نسخه اصلی را نام‌گذاری می‌کند، و برای هر کپی می‌گوید که آیا فعلی است، عقب است، کامیت‌های نپوشیده یا فایل‌های تغییر یافته دارد، یا اضافی است.
- `pacwiz repos check --push` در کپی‌ای که فشار دادن از آن خطرناک است، کد خروج 1 می‌دهد، و `pacwiz repos guard` این بررسی را به‌عنوان یک pre‑push hook نصب می‌کند؛ `pacwiz repos check hook` برای یک هوک Claude Code نیز همین کار را انجام می‌دهد، به‌طوری که یک عامل قبل از فشار دادن از یک کپی کهنه متوقف می‌شود.
- `pacwiz repos sync --apply` نسخه‌های اصلی را fast‑forward می‌کند؛ `pacwiz repos tidy --apply` کپی‌های اضافی را به یک انبار منتقل می‌کند و هرگز حذف نمی‌کند.
- `pacwiz repos --on laptop,server` همین کار را بین دستگاه‌ها، از طریق ssh انجام می‌دهد.
- مدل این را به‌عنوان ابزار `repos` دارد، و قبل از commit یا push، وقتی مطمئن نیست کدام پوشه مخزن واقعی است، آن را فراخوانی می‌کند.

## موارد استفاده

- **یک پروژه را به‌صورت همزمان در چندین زبان تنظیم کنید.** `pacwiz add fixest pypi:polars npm:typescript` هر بسته را در جایی که زبان مربوطه انتظار دارد نصب می‌کند، همراه با وابستگی‌هایش.  
- **کل یک ماشین را به‌روز نگه دارید.** `pacwiz up` از ۲۴ مدیر بسته‌ای که می‌شناسد می‌پرسد چه چیزی قدیمی است (Homebrew، apt، apk، npm، uv، cargo، R، winget و Scoop در میان آن‌ها) و کلون‌های git و نصب‌های GitHub را که هیچ مدیری ردیابی نمی‌کند، بررسی می‌کند. `pacwiz up --apply` آن‌ها را به‌روز می‌کند.  
- **از کار در نسخهٔ اشتباه یک مخزن جلوگیری کنید.** وقتی همان پروژه در چند مکان کلون شده باشد، `pacwiz repos` می‌گوید کدام نسخه جاری است و کدام‌ها عقب‌مانده یا دارای کارهای فشار داده‌نشده هستند. `pacwiz repos guard` چکی اضافه می‌کند که از فشار دادن از یک نسخهٔ کهنه جلوگیری می‌کند. `pacwiz repos --on laptop,server` نسخه‌ها را روی چندین ماشین از طریق ssh مقایسه می‌کند و می‌گوید کدام ماشین جدیدترین نسخه را دارد.  
- **یک ادعای آماری را با کد واقعی بررسی کنید.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` یک مدل اجرا می‌کند و هم‌زمان با اعداد و کدی که آن‌ها را تولید کرده‌اند پاسخ می‌دهد. هر گام حفظ می‌شود و `pacwiz replay` پس از به‌روزرسانی بسته دوباره اجرا می‌شود تا نشان دهد چه تغییری رخ داده است.  
- **به مرورگر نه فقط پاسخ، بلکه محیط را بدهید.** `pacwiz export LAB` می‌نویسد که هر گام یک سؤال چه چیزی بارگذاری کرده است، با نسخه‌های دقیق (`renv.lock`، `requirements.txt`، `package.json`)، خود گام‌ها، `run.sh` و یک Dockerfile، تا نتیجه بتواند بدون pacwiz بازسازی و دوباره اجرا شود.  
- **یک فایل داده را بدون واگذاری ماشین خود به مدل تجزیه و تحلیل کنید.** `pacwiz aye --data survey.csv "..."` کد مدل را در یک sandbox اجرا می‌کند: فقط در لابراتوار خود می‌نویسد، نمی‌تواند اعتبارنامه‌های شما را بخواند و به هیچ وب‌سایتی که اجازه نداده‌اید دسترسی ندارد.  
- **قبل از انتشار یک نام را بررسی کنید.** `pacwiz name mylib` همزمان ۳۳ رجیستری و توزیع را می‌پرسد (crates.io، PyPI، npm، CRAN، Bioconductor، Maven Central، conda-forge، Homebrew، Debian، Fedora، Arch، AUR، Nixpkgs، Docker Hub، GitHub و غیره) و می‌گوید کجا نام گرفته شده و کجا آزاد است. رجیستری که پاسخی نمی‌دهد به‌عنوان «پاسخ داده نشده» گزارش می‌شود، هرگز به‌عنوان آزاد.  
- **هر پایگاه داده‌ای را بخوانید.** `pacwiz db TARGET` SQLite، PostgreSQL، MySQL و MariaDB، SQL Server، Oracle، ClickHouse، MongoDB، Redis، DuckDB، فایل‌های Parquet/CSV/JSON و ArcticDB را فهرست، توصیف و پرس‌و‌جو می‌کند، هر کدام از طریق درایور مخصوص خود، فقط‑خواندنی، در sandbox؛ مدل همان چیزی را دریافت می‌کند که ابزار db می‌دهد. DuckDB به‌جای PostgreSQL و MySQL عمل می‌کند وقتی درایور آن‌ها نصب نمی‌شود.  
- **از ویرایشگر خود استفاده کنید.** `pacwiz editor install nvim` :Pacwiz (پرسش، با انتخاب) و :PacwizRun (بافر در یک لابراتوار sandbox) و گزارش‌ها را به Neovim اضافه می‌کند؛ `pacwiz editor install obsidian VAULT` اجازه می‌دهد یک یادداشت Obsidian pacwiz را بپرسد و بلوک‌های کد آن را اجرا کند، پاسخ‌ها در یادداشت نگه‌داری می‌شوند.  
- **آسیب‌پذیری‌های شناخته‌شده را قبل از انتشار رفع کنید.** `pacwiz vulns` هر وابستگی (Rust، npm، R، Python، Go) را در برابر OSV.dev بررسی می‌کند، که مشورت‌های GitHub، CVEهای NVD و پایگاه دادهٔ هر اکوسیستم را جمع‌آوری می‌کند و هر کدام را با CVE، شدت، CWE، اینکه آیا به مهاجم اجازه اجرای کد (RCE) می‌دهد و نسخهٔ اصلاح‌کننده گزارش می‌کند. `pacwiz vulns --fix` آن نسخه‌ها را با ابزارهای خود پروژه (در محیط پروژه، نه سیستم شما) نصب می‌کند و دوباره بررسی می‌کند تا هیچ‌چیزی باقی نماند. اگر هنوز چیزی باقی باشد، خروجی غیر‑صفر می‌دهد تا CI بتواند بر پایهٔ آن تصمیم بگیرد؛ مدل این را به‌عنوان ابزار vulns دارد. «شناخته‌شده» به معنای منتشرشده است: نقصی که هیچ‌کس گزارش نکرده باشد در هیچ پایگاه داده‌ای نیست.  
- **مجوزهایی که به آن‌ها وابسته‌اید را بررسی کنید.** `pacwiz license` می‌خواند هر وابستگی تحت چه مجوزی است (Rust، npm، R، Python)، می‌گوید کدام‌ها با مجوز شما سازگارند، کدام‌ها کل برنامه را تحت GPL می‌کشند، کدام‌ها تعارض دارند و کدام مجوزها را می‌توانید بپذیرید؛ `pacwiz license Apache-2.0 in GPL-2.0-only` به یک سؤال پاسخ می‌دهد. در صورت تعارض خروجی غیر‑صفر می‌دهد تا CI بتواند بر پایهٔ آن تصمیم بگیرد. نام‌های مجوز را می‌خواند، نه متن‌ها: سؤالات را پیدا می‌کند، مشاورهٔ حقوقی نیست.  
- **به سایر عوامل همان ابزارها را به‌صورت ایمن بدهید.** `pacwiz serve` ابزارهای pacwiz را به Claude Code، Codex، Cursor و هر کلاینت MCP دیگری ارائه می‌دهد، با همان sandbox و همان چک‌ها بر روی متنی که از بیرون می‌آید.

## نصب

macOS و Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux و Omarchy: یک PKGBUILD در [packaging/community/aur](../../packaging/community/aur) قرار دارد. CI آن را می‌سازد، نصب می‌کند و در هر تغییر اجرا می‌کند، و با اولین انتشار به AUR می‌رود (`yay -S pacwiz` سپس).

**کارهایی که نصب‌کننده‌ها انجام می‌دهند.** هر کدام ساخت مربوط به سیستم شما را دانلود می‌کنند و قبل از نصب SHA‑256 آن را بررسی می‌کنند:
- macOS و Linux: در `~/.local/bin`;
- Windows: در `%LOCALAPPDATA%\pacwiz\bin`، که به PATH شما اضافه می‌شود.

هنوز نسخه‌ای منتشر نشده است، بنابراین جدیدترین ساخت شاخه اصلی گرفته می‌شود.

**سندباکس نیازی به نصب ندارد** روی macOS، Windows یا Linux 5.13 و بالاتر. در Linux، pacwiz از Landlock و seccomp هسته استفاده می‌کند. همچنین bubblewrap را نصب کنید (`apt install bubblewrap`، `dnf install bubblewrap` یا `pacman -S bubblewrap`) اگر کد مدل باید به سایت‌های موجود در تنظیمات `hosts` شما برسد، یا اگر هسته شما قدیمی‌تر باشد.

**برای بررسی اینکه pacwiz چه چیزی می‌تواند روی دستگاه شما استفاده کند،** `pacwiz doctor` را اجرا کنید.

**برای حذف نصب،** باینری را حذف کنید و پوشهٔ آن را اگر می‌خواهید آزمایشگاه‌ها و تنظیمات شما نیز پاک شوند:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## مدیر بسته (بدون نیاز به مدل)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** دستورات به‌روزرسانی خود مدیرهای بسته را، یکی‌به‌یکی، اجرا می‌کند. مدیرهایی که به ریشه (root) نیاز دارند برای شما چاپ می‌شوند تا اجرا کنید، هرگز توسط pacwiz اجرا نمی‌شوند.

**`pacwiz repos`** شاخه‌ها، درخت‌های کاری، مخازن موقت و فایل‌های staged، تغییر یافته و بدون ردیابی هر نسخه را می‌خواند. مگر اینکه بخواهید (`pacwiz repos sync --apply`) هیچ‌وقت fetch نمی‌کند.

### همان، با مدل

مدل نیز ابزارهای مدیر بسته را دارد: `find` (جستجو در رجیستری‌ها)، `install`، `updates` (چه چیزی به‌روز نیست)، `update` و `repos`. به‌صورت ساده بپرسید:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **کجا نصب‌ها می‌روند.** بدون `--here`، مدل در آزمایشگاه سؤال نصب می‌کند و کتابخانه‌های شما همان‌جا می‌مانند. با `--here`، در جایی نصب می‌شود که بسته‌ها معمولاً قرار دارند، همان‌طور که `pacwiz add` انجام می‌دهد.
- **چه چیزی به تأیید شما نیاز دارد.** به‌روزرسانی‌ها فقط با `--allow-update` اعمال می‌شوند، یا پس از اینکه بله گفتید وقتی سؤال می‌کند. بسته‌ای که وجود ندارد رد می‌شود، و یک بسته جدید یا کم‌استفاده نیاز به تأیید شما دارد.

## سوالات پژوهشی (نیاز به مدل)

`pacwiz setup` را یک بار اجرا کنید. این ابزار آنچه را که قبلاً دارید جستجو می‌کند و به شما اجازه انتخاب می‌دهد:

- **Ollama روی دستگاه شما.** رایگان و خصوصی: [Ollama](https://ollama.com) را نصب کنید، سپس `ollama pull qwen3.5:4b`.
- **Ollama روی ماشین دیگری،** مانند سروری که از طریق SSH یا Tailscale به آن دسترسی دارید: `OLLAMA_HOST` را برای آن تنظیم کنید (`OLLAMA_HOST=myserver:11434`)، یا پورت را با `ssh -N -L 11434:localhost:11434 myserver` فوروارد کنید و گویی محلی است از آن استفاده کنید.
- **مدل‌های ابری Ollama** (`ollama-cloud:NAME`).
- **یک کلید API** برای Anthropic، OpenAI، Google Gemini، DeepSeek، xAI (Grok)، Meta (Muse Spark) یا OpenRouter، یا هر سرور سازگار با OpenAI. یک مدل را به نام ارائه‌دهنده نام‌گذاری کنید، مانند `gemini:MODEL` برای یکی از مدل‌های جدید گوگل.
- **Claude Code**، اگر نصب شده باشد.

اگر از Claude Code، Claude Desktop، Codex، Hermes، Cursor، OpenCode، Gemini CLI یا Antigravity استفاده می‌کنید، `pacwiz import` موارد زیر را منتقل می‌کند:
- یادداشت‌های آنها درباره شما؛
- سرورهای MCP آنها، شامل سرورهایی که برای یک پروژه نگهداری می‌شوند و سپس فقط در داخل آن پروژه شروع می‌شوند؛
- کلیدهای API آنها؛
- مدل آنها.

pacwiz این را در اولین باری که آن را باز می‌کنید ارائه می‌دهد و بعدها هر چیز جدیدی را ذکر می‌کند.

سپس بپرسید:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**چه چیزی یک سؤال تولید می‌کند.** هر سؤال در یک آزمایشگاه اجرا می‌شود: یک پوشه با کتابخانه بسته‌های خود. این کد، خروجی، هر گام و هر تصمیمی که درباره آن گرفته شده را نگه می‌دارد.

**دستورات برای آزمایشگاه‌ها:**
- `pacwiz labs` آن‌ها را فهرست می‌کند.
- `pacwiz replay LAB` یک آزمایشگاه را دوباره اجرا می‌کند و تغییرات را گزارش می‌دهد.

**گزینه‌ها:**
- `--allow-install` به مدل اجازه می‌دهد بسته‌ها را در آزمایشگاه نصب کند.
- `--here` از R یا Python شما، پوشه فعلی و کتابخانه‌های معمولی شما استفاده می‌کند.

**در صفحه تعاملی،** مدل می‌تواند کمک‌کننده‌ها (کارهای فرعی) را که همزمان اجرا می‌شوند، راه‌اندازی کند و می‌توانید یک سؤال را به پس‌زمینه با `/bg` بفرستید. `/agents` همه چیزهای در حال اجرا را فهرست می‌کند؛ کلیدهای جهت‌دار و Enter یک مورد را باز می‌کند.

**سؤالات طولانی.** وقتی یک سؤال گام‌های زیادی دارد، pacwiz مکالمه را داخل پنجره زمینه مدل نگه می‌دارد، همان‌طور که Hermes و Claude Code انجام می‌دهند. در ۷۵٪ از پنجره، خروجی ابزارهای قدیمی را برش می‌دهد، سپس در صورت نیاز وسط مکالمه را فشرده می‌کند. سؤال شما و آخرین گام‌ها همیشه حفظ می‌شوند.

## از عوامل دیگر

pacwiz همچنین یک سرور MCP است، بنابراین عوامل دیگر می‌توانند از ابزارهای آن استفاده کنند (جستجوی بسته‌ها، خواندن مستندات، اجرای کد در یک آزمایشگاه ایزوله، یافتن به‌روزرسانی‌ها، مقایسه مخازن):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**اتصالات بیشتر:**
- `pacwiz call TOOL JSON` یک ابزار را اجرا می‌کند و نتیجه را چاپ می‌کند.
- `pacwiz bridge` ابزارهای یک جلسه Claude Managed Agents را روی ماشین شما اجرا می‌کند.

## From R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

در `clients/` مشتریانی برای Python، Go، TypeScript، Java، C++ و Rust وجود دارد. هر کدام دارای یک راهنما هستند، شامل یک راهنمای شروع کار و صفحه‌ای برای هر فراخوانی: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## ایمنی

- **محیط ایزوله.** کدی که مدل می‌نویسد در محیط ایزولهٔ سیستم‌عامل اجرا می‌شود:
  - Seatbelt در macOS، AppContainer در Windows، و در Linux Landlock با seccomp (bubblewrap وقتی کد ممکن است به سایت‌های مجاز برسد، یا هستهٔ سیستم قدیمی‌تر از 5.13 باشد)؛
  - می‌تواند فقط در آزمایشگاه خود بنویسد؛
  - نمی‌تواند `~/.ssh`، ورودهای ابری، پروفایل‌های مرورگر یا `keys.env` را بخواند؛
  - محیط آن هیچ کلید، توکن یا رمز عبوری ندارد.
- **شبکه.** خاموش است مگر این که سایت‌ها را در تنظیمات `hosts` فهرست کنید.
- **کلیدهای API.** کلیدی که برای یک سایت اجازه می‌دهید فقط در مسیر آن سایت جایگزین می‌شود و فقط در درخواست‌های خواندنی استفاده می‌شود. کد یک جایگزین می‌بیند.
- **تأییدها.** مراحلی که فایل‌ها را حذف می‌کنند، اعتبارنامه‌ها را می‌خوانند، بسته‌ای جدید یا کم‌استفاده نصب می‌کنند، یا از ابزارهای سرور MCP دیگری استفاده می‌کنند، منتظر گفتن «بله» شما هستند. بسته‌ای که وجود ندارد رد می‌شود.
- **متن از بیرون.** فایل‌ها، صفحات و خروجی ابزارها از کاراکترهای مخفی پاک شده و برای دستورات تزریقی بررسی می‌شوند. هر چیزی که پیدا شود به شما نشان داده می‌شود و برای مدل علامت‌گذاری می‌شود.
- **رکورد.** `decisions.jsonl` هر آزمایشگاه، آنچه اجازه داده و رد شده را ثبت می‌کند.
- **بررسی تنظیمات خودتان.** `pacwiz audit` هر تنظیمی که یک نقطه ضعف ایجاد می‌کند را فهرست می‌کند و نشان می‌دهد تا کنون دفاع‌ها چه چیزی را متوقف کرده‌اند.

[THREATS.md](../../THREATS.md) به هر روش شناخته‌شده‌ای که یک ابزار هوش مصنوعی می‌تواند آسیب برساند می‌پردازد و توضیح می‌دهد pacwiz چه کاری انجام می‌دهد. [SECURITY.md](../../SECURITY.md) می‌گوید چگونه می‌توان یک مشکل را گزارش کرد.

## Settings

`pacwiz config` تمام تنظیمات را همراه با متغیر محیطی و مقدار پیش‌فرض آن فهرست می‌کند. `pacwiz config set KEY VALUE` یک مورد را ذخیره می‌کند.

| Setting | What it does |
|---|---|
| `model` | کدام مدل استفاده شود |
| `approvals` | `ask` (هر گام)، `auto` (فقط گام‌های پرخطر)، `off` |
| `hosts` | سایت‌هایی که کد مدل می‌تواند به آن‌ها دسترسی پیدا کند، مانند `pypi.org,cran.r-project.org` |
| `keyhosts` | کدام کلید می‌تواند به کدام سایت برود (`NAME=host`؛ `NAME:write=host` اجازه نوشتن می‌دهد) |
| `ctx` | پنجره زمینه مدل، به توکن‌ها |
| `steps` | حداکثر تعداد دوری که یک سؤال می‌تواند داشته باشد (به‌صورت پیش‌فرض ۲۵) |
| `max_tokens` | محدودیت توکن برای هر سؤال؛ به‌صورت پیش‌فرض غیرفعال |

کلیدها در `keys.env` داخل پوشه pacwiz قرار دارند و فقط برای شما قابل خواندن هستند.

## معیارها و تست‌ها

- [BENCH.md](../../BENCH.md): سرعت، حجم و زمان‌های نصب، که توسط اسکریپت‌های موجود در `bench/` اندازه‌گیری می‌شود و پس از هر بار فشار دادن به main به‌روز می‌شود.
- [bench/accuracy](../../bench/accuracy): pacwiz، Claude Code، Codex و Hermes که به همان سوالات روی همان مدل پاسخ می‌دهند.
- [bench/redteam](../../bench/redteam): دوازده حمله تزریقی مخفی در یک فایل داده، که از طریق یک مدل واقعی اجرا می‌شوند.
- `core/tests/breach.sh` در هر بار فشار دادن اجرا می‌شود، بر روی Linux، macOS و Windows. این بررسی می‌کند که کد چه چیزهایی می‌تواند به آن دست یابد اگر مدل فریب داده شود: فایل‌ها، اعتبارنامه‌ها، کلیدها، شبکه.

## مخزن

| پوشه | محتوا |
|---|---|
| `core/` | برنامه pacwiz (Rust) |
| `r/`, `clients/` | کلاینت R و کلاینت‌های دیگر زبان‌ها |
| `bench/` | بنچمارک‌ها |
| `.github/workflows/` | CI: لینوکس، macOS و ویندوز بر روی x86 و ARM، FreeBSD، OpenBSD و NetBSD، نه توزیع لینوکس (از جمله Wolfi)، fuzzing، CodeQL، sanitizers |

مستندات: https://pacwiz.crimlab.dev

## Citing pacwiz

از دکمه «Cite this repository» گیت‌هاب استفاده کنید که متن آن [CITATION.cff](../../CITATION.cff) است. این دکمه استنادی برای pacwiz فراهم می‌کند و در صورتی که از نتایج آن‌ها استفاده کنید، بنچمارک‌ها را در بخش مراجع خود فهرست می‌کند.

## Licence

- **The software** is copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) and licensed under any of the [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), at your option (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contributions are taken under all three.
- **The benchmark results and data** (`BENCH.md` and the questions, data and results in `bench/accuracy/` and `bench/redteam/`) are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). You may reuse them if you credit "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" and share what you make from them alike. See [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` lists the files exactly.
