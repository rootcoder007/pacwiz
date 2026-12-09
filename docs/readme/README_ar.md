<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · **العربية** · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> العربية: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 345937ead18c783d -->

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

pacwiz يثبت ويحدّث الحزم لسبع لغات، يتتبع نسخ مستودعات git الخاصة بك، وإذا زوّدته بنموذج، يجيب على أسئلة البحث عن طريق تشغيل الكود في بيئة معزولة.  

مدير الحزم يعمل بمفرده، دون أي ذكاء اصطناعي. مع نموذج، يمكنك أيضًا طلب ذلك بكلمات بسيطة: تثبيت هذه الحزم، ما الذي قديم، تحديث هذه المديرات.

## انتشار المستودعات، وما يفعله pacwiz حيال ذلك

يقوم وكلاء البرمجة باستنساخ، نسخ وإضافة worktrees بحرية، وينتهي بالمشروع نفسه في العديد من المجلدات وعلى عدة أجهزة. على الحاسوب المحمول الذي يُطوَّر عليه pacwiz، تم العثور على `pacwiz repos` في 2026-12-09:

| | |
|---|---|
| المشاريع | 49 |
| نسخ منها (استنساخات، مجلدات منقولة، worktrees) | 258 |
| worktrees | 151 |
| أكثر عدد نسخ لمشروع واحد | 60 |
| نسخ تحتوي على عمليات commit لم تُدفع أبداً | 104 |
| نسخ متأخرة عن الريموت | 128 |
| نسخ احتياطية، لا تفتقر إلى شيء يفتقر إليه النسخة الرئيسية | 83 |

- `pacwiz repos` يجمع كل نسخة حسب أول commit لها، يطلق اسمًا على النسخة الرئيسية، ويحدد لكل منها ما إذا كانت حالية، متأخرة، تحتوي على commits غير مدفوعة أو ملفات مُعدَّلة، أو أنها نسخة احتياطية.  
- `pacwiz repos check --push` يخرج برمز 1 في نسخة يكون من الخطورة الدفع منها، و`pacwiz repos guard` يثبت هذا الفحص كـ pre‑push hook؛ `pacwiz repos check hook` هو نفسه لخطاف Claude Code، بحيث يتم إيقاف الوكيل قبل أن يدفع من نسخة قديمة.  
- `pacwiz repos sync --apply` يقدّم النسخ الرئيسية إلى الأمام (fast‑forward)؛ `pacwiz repos tidy --apply` ينقل النسخ الاحتياطية إلى مخزن (attic) ولا يحذفها أبداً.  
- `pacwiz repos --on laptop,server` يقوم بنفس العملية عبر الأجهزة، عبر ssh.  
- النموذج يمتلكه كأداة `repos`، ويستدعيه قبل الـ commit أو الـ push عندما يكون غير متأكد أي مجلد هو المستودع الحقيقي.

## الاستخدامات

- **إعداد مشروع بعدة لغات في آن واحد.** `pacwiz add fixest pypi:polars npm:typescript` يثبت كل حزمة في المكان الذي تتوقعه لغتها، مع تبعياتها. الحزمة الموجودة بالفعل ولكن أقدم من أحدث إصدار لها (CRAN، r-universe، GitHub، PyPI، npm، crates.io، Go، RubyGems) يتم تحديثها، ويُظهر pacwiz ذلك، بدلاً من الاحتفاظ بالنسخة القديمة لأن شيئًا ما تم تثبيته.  
- **إبقاء الجهاز بأكمله محدثًا.** `pacwiz up` يطلب من 24 مدير حزم يعرفها ما هو غير محدث (Homebrew، apt، apk، npm، uv، cargo، R، winget و Scoop من بينها)، ويتحقق من نسخ git وتثبيتات GitHub التي لا يتتبعها أي مدير. `pacwiz up --apply` يقوم بتحديثها.  
- **توقف عن العمل في نسخة خاطئة من المستودع.** عندما يتم استنساخ المشروع نفسه في عدة أماكن، `pacwiz repos` يحدد أي نسخة هي الحالية وأيها متأخرة أو تحتوي على عمل غير مدفوع. `pacwiz repos guard` يضيف فحصًا يمنع الدفع من نسخة قديمة. `pacwiz repos --on laptop,server` يقارن النسخ على عدة آلات عبر ssh ويخبر أي آلة تملك الأحدث.  
- **تحقق من ادعاء إحصائي باستخدام كود حقيقي.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` يحتوي على نموذج يُشغل كلاهما ويجيب بالأرقام والكود الذي أنتجهما. يتم الاحتفاظ بكل خطوة، و`pacwiz replay` يعيد تشغيله بعد تحديث حزمة لإظهار ما تغير.  
- **قدّم للمراجع البيئة، لا مجرد الإجابة.** `pacwiz export LAB` يكتب ما تم تحميله في كل خطوة من سؤال، بالإصدارات الدقيقة (`renv.lock`، `requirements.txt`، `package.json`)، الخطوات نفسها، `run.sh` وملف Dockerfile، بحيث يمكن إعادة بناء النتيجة وتشغيلها مرة أخرى دون pacwiz.  
- **تحليل ملف بيانات دون تسليم جهازك إلى نموذج.** `pacwiz aye --data survey.csv "..."` يشغل كود النموذج في صندوق عزل: يكتب فقط في مختبره، لا يمكنه قراءة بيانات الاعتماد الخاصة بك، ولا يصل إلى أي موقع لم تسمح به.  
- **تحقق من اسم قبل النشر.** `pacwiz name mylib` يطلب من 33 سجلًا وتوزيعًا في آن واحد (crates.io، PyPI، npm، CRAN، Bioconductor، Maven Central، conda-forge، Homebrew، Debian، Fedora، Arch، AUR، Nixpkgs، Docker Hub، GitHub والمزيد) ويخبر أين الاسم محجوز وأين هو متاح. السجل الذي لا يرد يُبلغ عنه كذلك، ولا يُعتبر متاحًا.  
- **قراءة أي قاعدة بيانات.** `pacwiz db TARGET` يسرد، يصف ويستعلم عن SQLite، PostgreSQL، MySQL و MariaDB، SQL Server، Oracle، ClickHouse، MongoDB، Redis، DuckDB، ملفات Parquet/CSV/JSON و ArcticDB، كلٌ عبر برنامج تشغيل خاص به، للقراءة فقط، داخل صندوق العزل؛ يحصل النموذج على نفس ما يحصل عليه أداة قاعدة البيانات. DuckDB يحل محل PostgreSQL و MySQL عندما لا يمكن تثبيت برنامج تشغيلهما.  
- **استخدمه من محررك.** `pacwiz editor install nvim` يضيف :Pacwiz (سؤال، مع الاختيار)، :PacwizRun (المخزن المؤقت في مختبر معزول) والتقارير إلى Neovim؛ `pacwiz editor install obsidian VAULT` يسمح لملاحظة Obsidian أن تسأل pacwiz وتنفذ كتل الكود الخاصة بها، وتُحفظ الإجابات في الملاحظة.  
- **إصلاح الثغرات المعروفة قبل الإطلاق.** `pacwiz vulns` يتحقق من كل تبعية (Rust، npm، R، Python، Ruby، .NET، Go) مقابل OSV.dev: ما الذي تحدده ملفات القفل، في المجلد وكل المجلدات الفرعية (Cargo.lock، package-lock.json، ملفات المتطلبات، Gemfile.lock، packages.lock.json، go.sum، renv.lock)، ولا يتحقق مما هو مثبت على هذا الجهاز. OSV.dev يجمع تنبيهات GitHub، CVE من NVD، وقواعد بيانات كل نظام بيئي؛ كل نتيجة تأتي مع CVE الخاص بها، الخطورة، CWE، ما إذا كانت تسمح للمهاجم بتنفيذ كود (RCE)، والإصدار الذي يصلحه. `pacwiz vulns --fix` يثبت تلك الإصدارات بأدوات المشروع نفسها (في بيئة المشروع، لا في نظامك) ويتحقق مرة أخرى حتى لا يبقى شيء. يخرج برمز غير صفر إذا بقي شيء، بحيث يمكن لـ CI الاعتماد عليه؛ النموذج يمتلكه كأداة vulns. المعروف يعني منشور: عيب لم يبلغه أحد ليس في أي قاعدة بيانات.  
- **مراجعة حزمة R كما يفعل مراجعو rOpenSci وCRAN.** `pacwiz review` يشغل goodpractice (R CMD check، تغطية الاختبارات سطرًا بسطر، التعقيد، lintr's linters، التدقيق الإملائي ونصائحه) و، بالنسبة لحزمة تحت معايير برنامج rOpenSci الإحصائي (`@srrstats` علامات)، يتحقق srr من أن كل معيار تم معالجته. الأدوات وتبعيات الحزمة تُوضع في مكتبة pacwiz الخاصة، بأحدث الإصدارات، ولا تدخل مكتبتك. يخرج برمز غير صفر طالما هناك شيء يحتاج إلى إصلاح، بحيث يمكن لـ CI الاعتماد عليه. تُشغل اختبارات الحزمة وأمثلتها الخاصة، كما تفعل أنت: هي مخصصة لحزمك الخاصة، لذا ليست أداة يمكن للنموذج استدعاؤها.  
- **تحقق من التراخيص التي تعتمد عليها.** `pacwiz license` يقرأ تحت أي ترخيص كل تبعية (Rust، npm، R، Python)، يحدد أي منها يتوافق مع ترخيصك، أي سيجعل البرنامج كله تحت GPL، أي يتعارض، وأي تراخيص يمكنك استخدامها؛ `pacwiz license Apache-2.0 in GPL-2.0-only` يجيب على سؤال واحد. يخرج برمز غير صفر عند حدوث تعارض، بحيث يمكن لـ CI الاعتماد عليه. يقرأ أسماء التراخيص، لا النصوص: يحدد الأسئلة، لكنه ليس استشارة قانونية.  
- **قدّم للوكالات الأخرى نفس الأدوات بأمان.** `pacwiz serve` يوفّر أدوات pacwiz لـ Claude Code، Codex، Cursor وأي عميل MCP، مع نفس صندوق العزل ونفس الفحوصات على النصوص الخارجية. والعكس بالعكس، `pacwiz mcp add rea` يمنح نموذج pacwiz أدوات الهندسة العكسية لـ [REA](https://github.com/morluto/rea)]، و`pacwiz mcp add sculta` أدوات النمذجة ثلاثية الأبعاد لـ [Sculta](https://github.com/wrong-nebula/sculta)]؛ يمكن إضافة أي خادم MCP بنفس الطريقة.

## المتطلبات

| | |
|---|---|
| **الأنظمة** | Linux (x86_64، aarch64؛ glibc أو musl)، macOS (Apple silicon، Intel)، Windows (x86_64، arm64): جاهزة مبنية. FreeBSD و OpenBSD و NetBSD: تُبنى من المصدر بواسطة المثبت (بُنيات CI وتختبر الثلاثة). |
| **صندوق الرمل** | لا شيء لتثبيته على macOS (Seatbelt)، Windows (AppContainer) أو Linux 5.13 وما بعده (Landlock و seccomp). على Linux، bubblewrap أيضًا إذا كان يجب على شفرة النموذج الوصول إلى المواقع في إعداد `hosts` الخاص بك، أو إذا كان نواة النظام أقدم. على Windows، الوصول إلى المواقع المسموح بها يحتاج إلى استثناء حلقة رجوع لمرة واحدة، والذي يتطلب مسؤولًا. |
| **نموذج** (فقط للأسئلة) | Ollama، على جهازك أو على جهاز آخر؛ أو مفتاح API لـ Anthropic، OpenAI، Google Gemini، DeepSeek، xAI Grok، Meta Muse أو OpenRouter؛ أو Claude Code. مدير الحزم، `repos`، `name`، `license`، `vulns` و`db` لا يحتاج إلى أي شيء. |
| **اللغات** (فقط التي تستخدمها) | R 4.1+؛ Python 3.9+ (uv يجعل التثبيت أسرع)؛ Node.js 22.6+ (TypeScript يعمل أصليًا من 22.6)؛ Go؛ Rust؛ Java (JDK، للوكيل الوكيل)؛ Ruby. `git` لـ `pacwiz repos`، `ssh` لـ `--on`. |
| **العملاء** | R 4.1+، Python 3.9+، Node.js 22.6+، Go 1.26+، Java 11+، C++17، Rust 1.80+، Ruby 3.1+، .NET 8+، كل ذلك مع برنامج pacwiz على `PATH`. |
| **البناء من المصدر** | Rust 1.88+ (`cargo`)، و`git` أو أداة تحميل. |

`pacwiz doctor` يوضح ما وجده على جهازك.

## Install

macOS و Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

لا curl؟ نفس الأمر مع wget (يعمل أيضًا busybox)، ثم يقوم المثبت بالتنزيل باستخدام wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

من `cmd`، أو عندما لا يمكن تشغيل السكريبتات من خلال أنبوب (`curl.exe` يأتي مع Windows 10 وما بعده):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**يدويًا، دون أي أداة تنزيل على الإطلاق:** احصل على الملف المناسب لنظامك من [أحدث بناء](https://github.com/rootcoder007/pacwiz/releases/tag/dev) في المتصفح (`pacwiz-linux-x86_64`، `pacwiz-macos-aarch64`، `pacwiz-windows-x86_64.exe` وما إلى ذلك)، مع `.sha256` الخاص به، تحقق منه (`sha256sum pacwiz-linux-x86_64`، `shasum -a 256` على macOS، `Get-FileHash` على Windows)، اجعله قابلًا للتنفيذ (`chmod +x`) وضعه في `PATH` الخاص بك كـ `pacwiz`. كل ملف يحتوي أيضًا على حزمة Sigstore (`.sigstore.json`) لـ `cosign verify-blob`.

**من المصدر** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux و Omarchy: يوجد PKGBUILD في [packaging/community/aur](../../packaging/community/aur). يقوم CI ببنائه، تثبيته وتشغيله عند كل تغيير.

**ما يفعله المثبتون.** كل واحد منهم ينزل البناء المناسب لنظامك ويتحقق من SHA‑256 قبل تثبيته:
- macOS و Linux: إلى `~/.local/bin`;
- Windows: إلى `%LOCALAPPDATA%\pacwiz\bin`، والذي يضيفه إلى PATH الخاص بك.

لا يوجد إصدار بعد، لذا يستخدمون أحدث بناء للفرع الرئيسي.

**الصندوق الرمل لا يحتاج إلى أي شيء مثبت** على macOS أو Windows أو Linux 5.13 وما بعده. على Linux، يستخدم pacwiz Landlock و seccomp المدمجين في النواة. ثبّت bubblewrap أيضًا (`apt install bubblewrap`، `dnf install bubblewrap` أو `pacman -S bubblewrap`) إذا كان يجب أن يصل كود النموذج إلى المواقع في إعداد `hosts` الخاص بك، أو إذا كانت نواتك أقدم.

**للتحقق مما يمكن لـ pacwiz استخدامه على جهازك،** شغّل `pacwiz doctor`.

**لإلغاء التثبيت،** احذف الملف التنفيذي، ومجلده إذا أردت إزالة مختبراتك وإعداداتك أيضًا:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## بعد الإصدار الأول

لم يتم نشر أي شيء بعد. كل إصدار سيذهب إلى هذه القنوات، من سير عمل الإصدارات في هذا المستودع (`release.yml`, `publish.yml`، التي تقوم بتجربة جافة لكل قناة قبل ذلك):

| المكان | ما هو | كيف ستقوم بالتثبيت |
|---|---|---|
| GitHub Releases | البرنامج لكل نظام، مع SHA-256، توقيعات Sigstore، SBOM وإثبات SLSA | المثبتات أعلاه |
| Homebrew | البرنامج (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | البرنامج وعميل Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | عميل Python | `pip install pacwiz` |
| npm | عميل TypeScript | `npm install pacwiz` |
| Go | عميل Go (الوسم `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | عميل Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | عميل Ruby | `gem install pacwiz` |
| NuGet | عميل .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | عميل R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | صورة Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux، Omarchy | `yay -S pacwiz` |
| COPR | Fedora، EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | المستودع على build.opensuse.org |
| Scoop, winget | Windows (البيانات التعريفية تم إنشاؤها بواسطة `publish.yml` وإرسالها عند الإصدار) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (الحزمة قيد الإعداد، كما هو الحال مع حزمة noqtis، لمرآة T2 على crimlab.dev و noqtis.dev) | `t2 install pacwiz` |

## مدير الحزم (لا حاجة للنموذج)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** ينفّذ أوامر التحديث الخاصة بمديري الحزم، واحدة تلو الأخرى. يتم طباعة المديرين الذين يحتاجون إلى صلاحيات الجذر لتشغيلها، ولا يتم تشغيلها أبداً بواسطة pacwiz.

**`pacwiz repos`** يقرأ فروع كل نسخة، وأشجار العمل، والاحتياطيات، والملفات المضافة، والمعدلة، وغير المتتبعة. لا يجلب أي شيء إلا إذا طلبت ذلك (`pacwiz repos sync --apply`).

### نفس الشيء، مع نموذج

النموذج يمتلك أدوات مدير الحزم أيضاً: `find` (البحث في السجلات)، `install`، `updates` (ما هو غير محدث)، `update` و`repos`. اسأل بكلمات بسيطة:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **أين تُثبت الحزم.** بدون `--here`، يثبت النموذج في مختبر السؤال، وتبقى مكتباتك كما هي. مع `--here`، يثبت في المكان الذي تعيش فيه الحزم عادةً، كما يفعل `pacwiz add`.
- **ما الذي يحتاج موافقتك.** يطبق التحديثات فقط مع `--allow-update`، أو بعد أن تقول نعم عندما يطلب ذلك. تُرفض الحزمة التي لا وجود لها، وتحتاج الحزمة الجديدة أو القليلة الاستخدام إلى موافقتك.

## أسئلة البحث (تحتاج إلى نموذج)

شغّل `pacwiz setup` مرة واحدة. يبحث عما لديك بالفعل ويسمح لك بالاختيار:

- **Ollama على جهازك.** مجانية وخاصة: ثبّت [Ollama](https://ollama.com)، ثم `ollama pull qwen3.5:4b`.
- **Ollama على جهاز آخر،** مثل خادم تصل إليه عبر SSH أو Tailscale: اضبط `OLLAMA_HOST` عليه (`OLLAMA_HOST=myserver:11434`)، أو قم بإعادة توجيه المنفذ باستخدام `ssh -N -L 11434:localhost:11434 myserver` واستخدمه كما لو كان محليًا.
- **نماذج Ollama السحابية** (`ollama-cloud:NAME`).
- **مفتاح API** لـ Anthropic، OpenAI، Google Gemini، DeepSeek، xAI (Grok)، Meta (Muse Spark) أو OpenRouter، أو أي خادم متوافق مع OpenAI. سمّ نموذجًا باسم المزود، مثل `gemini:MODEL` لأحد النماذج الأحدث من Google.
- **Claude Code**، إذا كان مثبتًا.

إذا استخدمت Claude Code أو Claude Desktop أو Codex أو Hermes أو Cursor أو OpenCode أو Gemini CLI أو Antigravity، فإن `pacwiz import` يجلب:
- ملاحظاتهم عنك؛
- خوادم MCP الخاصة بهم، بما في ذلك الخوادم المحفوظة لمشروع واحد، والتي تبدأ فقط داخل ذلك المشروع؛
- مفاتيح API الخاصة بهم؛
- نموذجهم.

يقدّم pacwiz هذا في المرة الأولى التي تفتحه فيها، ويذكر أي شيء جديد لاحقًا.

ثم اسأل:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**ما ينتجه السؤال.** كل سؤال يُنفّذ في مختبر: مجلد يحتوي على مكتبة حزم خاصة به. يحتفظ بالكود، والمخرجات، وكل خطوة وكل قرار تم اتخاذه بشأنه.

**أوامر للمختبرات:**
- `pacwiz labs` يسردها.
- `pacwiz replay LAB` يُعيد تشغيل مختبر ويُبلغ عما تغير.

**خيارات:**
- `--allow-install` يسمح للنموذج بتثبيت الحزم في المختبر.
- `--here` يستخدم R أو Python الخاص بك، المجلد الحالي، ومكتباتك المعتادة.

**في الشاشة التفاعلية،** يمكن للنموذج بدء مساعدين (مهام فرعية) تعمل في نفس الوقت، ويمكنك إرسال سؤال إلى الخلفية باستخدام `/bg`. `/agents` يسرد كل ما يعمل؛ مفاتيح الأسهم وEnter تفتح أحدها.

**أسئلة طويلة.** عندما يحتوي سؤال على العديد من الخطوات، يحتفظ pacwiz بالمحادثة داخل نافذة سياق النموذج، كما يفعل Hermes وClaude Code. عند 75٪ من النافذة يزيل مخرجات الأدوات القديمة، ثم يلخص وسط المحادثة إذا لزم الأمر. يُحفظ سؤالك والخطوات الأخيرة دائمًا.

## من وكلاء آخرين

pacwiz هو أيضًا خادم MCP، لذا يمكن للوكلاء الآخرين استخدام أدواته (البحث عن الحزم، قراءة الوثائق، تشغيل الشيفرة في مختبر معزول، العثور على التحديثات، مقارنة المستودعات):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` يعرف 38 وكيلًا وأماكن حفظ كلٍ منها لإعدادات MCP، على Linux و macOS و Windows: Claude Code و Claude Desktop، Codex، Cursor، VS Code (مع Copilot فيه)، Copilot CLI، Gemini CLI، Antigravity، OpenCode، Hermes، Windsurf و Devin، Cline، Zed، Goose، Kiro، Qwen Code، Trae، Junie، Factory Droid، Amp، Kilo Code، Grok Build، Mistral Vibe، LM Studio والمزيد (القائمة تتبع كتالوج [REA](https://github.com/morluto/rea)). عندما يكون للوكيل أمر خاص به لهذا الغرض (`claude mcp add`، `codex mcp add`، `code --add-mcp`)، يُستخدم؛ وإلا فإن ملف إعدادات الوكيل يحصل على إدخال واحد لـ pacwiz بصيغته الخاصة في ذلك الملف، مع الحفاظ على جميع الإعدادات الأخرى وحفظ نسخة من الملف القديم بجانبه (`FILE.pacwiz-backup`). يُترك ملف الإعدادات الذي يحتوي على تعليقات كما هو، ويطبع pacwiz الإدخال لإضافته يدويًا. `--dry-run` يوضح ما سيتغير.

الأمر المكتوب هو المسار المطلق لـ pacwiz، لأن تطبيقًا يُشغَّل من شريط أو قائمة لا يرى ‎`PATH`‎ الخاص بالصدفة؛ `--use-path` يكتب ‎`pacwiz`‎ عاديًا بدلاً من ذلك، من أجل pacwiz المتنقل (مثل مدير إصدارات). يدويًا يكون الأمر نفسه:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**مزيد من الروابط:**
- `pacwiz call TOOL JSON` يشغِّل أداة واحدة ويطبع النتيجة.
- `pacwiz bridge` يشغِّل أدوات جلسة Claude Managed Agents على جهازك.

## من R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

بدون remotes أو pak، يقوم base R بذلك:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

هناك عملاء لـ Python و Go و TypeScript و Java و C++ و Rust و Ruby و .NET في `clients/`. كل منها لديه دليل، مع دليل البدء، وصفحة لكل استدعاء: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## السلامة

- **الصندوق الرملي.** الكود الذي يكتبه النموذج يُنفّذ في صندوق الرمل الخاص بنظام التشغيل:
  - حزام الأمان على macOS، AppContainer على Windows، وعلى Linux Landlock مع seccomp (bubblewrap عندما قد يصل الكود إلى المواقع المسموح بها، أو إذا كان النواة أقدم من 5.13);
  - يمكنه الكتابة فقط إلى مختبره;
  - لا يمكنه قراءة `~/.ssh`، تسجيلات الدخول السحابية، ملفات تعريف المتصفح أو `keys.env`;
  - بيئته لا تحمل أي مفتاح أو رمز أو كلمة مرور.
- **الشبكة.** مُعطلة ما لم تقم بإدراج المواقع في إعداد `hosts`.
- **مفاتيح API.** المفتاح الذي تسمح به لموقع ما يُستبدل فقط في الطريق إلى ذلك الموقع، وفقط في الطلبات التي تقرأ. يرى الكود بديلًا.
- **الموافقات.** الخطوات التي تحذف ملفات، تقرأ بيانات الاعتماد، تثبت حزمة جديدة أو قليلة الاستخدام، أو تستخدم أدوات خادم MCP آخر تنتظر موافقتك. تُرفض أي حزمة غير موجودة.
- **نص من الخارج.** يتم تنظيف الملفات والصفحات ومخرجات الأدوات من الأحرف المخفية وفحصها للبحث عن أوامر مُدخلة. أي شيء يُعثر عليه يُظهر لك ويُعلم النموذج.
- **السجل.** سجل `decisions.jsonl` لكل مختبر ما تم السماح به وما رُفض.
- **فحص إعدادك الخاص.** `pacwiz audit` يسرد أي إعداد يترك ثغرة، وما أوقفته الدفاعات حتى الآن.

[THREATS.md](../../THREATS.md) يمر على كل طريقة معروفة يمكن لأداة الذكاء الاصطناعي أن تُسبب بها ضرر وما يفعله pacwiz حيال ذلك. [SECURITY.md](../../SECURITY.md) يوضح كيفية الإبلاغ عن مشكلة.

## الإعدادات

`pacwiz config` يسرد كل إعداد مع متغيّر البيئة والافتراضي. `pacwiz config set KEY VALUE` يحفظ واحدًا.

| الإعداد | ما يفعله |
|---|---|
| `model` | أي نموذج يُستخدم |
| `approvals` | `ask` (كل خطوة)، `auto` (الخطوات الخطرة فقط)، `off` |
| `hosts` | المواقع التي قد يصل إليها شفرة النموذج، مثل `pypi.org,cran.r-project.org` |
| `keyhosts` | أي مفتاح قد يذهب إلى أي موقع (`NAME=host`؛ `NAME:write=host` يسمح له بالكتابة) |
| `ctx` | نافذة سياق النموذج، بعدد الرموز |
| `steps` | أقصى عدد أدوار قد تستغرقها سؤال (25 افتراضيًا) |
| `max_tokens` | حد الرموز لكل سؤال؛ غير مفعَّل افتراضيًا |

المفاتيح موجودة في `keys.env` داخل مجلد pacwiz، ويمكنك قراءتها فقط.

## المعايير والاختبارات

- [BENCH.md](../../BENCH.md): السرعة، الحجم وأوقات التثبيت، تم قياسها بواسطة السكريبتات في `bench/` وتُحدّث بعد كل دفعة إلى الفرع الرئيسي.
- [bench/accuracy](../../bench/accuracy): pacwiz، Claude Code، Codex و Hermes يجيبون على نفس الأسئلة على نفس النموذج.
- [bench/redteam](../../bench/redteam): اثنا عشر هجمة حقن مخفية في ملف بيانات، تُنفّذ عبر نموذج حقيقي.
- `core/tests/breach.sh` يُنفّذ عند كل دفعة، على Linux و macOS و Windows. يتحقق مما يمكن أن يصل إليه الكود إذا تم خداع النموذج: الملفات، الاعتمادات، المفاتيح، الشبكة.

## المستودع

| المجلد | المحتويات |
|---|---|
| `core/` | برنامج pacwiz (Rust) |
| `r/`, `clients/` | عميل R والعملاء للغات الأخرى |
| `bench/` | معايير الأداء |
| `.github/workflows/` | CI: Linux، macOS و Windows على x86 و ARM، FreeBSD، OpenBSD و NetBSD، تسع توزيعات Linux (من بينها Wolfi)، fuzzing، CodeQL، sanitizers |

التوثيق: https://pacwiz.crimlab.dev

## الاستشهاد بـ pacwiz

استخدم زر "Cite this repository" على GitHub، والذي يقرأ [CITATION.cff](../../CITATION.cff). يمنحك الاستشهاد لـ pacwiz، ويُدرج المعايير في مراجعها إذا استخدمت نتائجهم.

## الترخيص

- **البرنامج** محمي بحقوق النشر (c) 2026 Vansh Singh Ruhela (rootcoder007) ومرخص تحت أي من [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), حسب اختيارك (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). تُقبل المساهمات تحت الثلاثة جميعًا.
- **نتائج الاختبار والبيانات** (`BENCH.md` والأسئلة والبيانات والنتائج في `bench/accuracy/` و`bench/redteam/`) مرخصة تحت [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). يمكنك إعادة استخدامها إذا أشرت إلى "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" وشاركت ما تصنعه منها بالمثل. انظر [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` يسرد الملفات بدقة.
