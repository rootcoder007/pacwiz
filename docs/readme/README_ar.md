<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · **العربية** · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> العربية: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz يثبت ويحدّث الحزم لسبع لغات، يتتبع نسخ مستودعات git الخاصة بك، وإذا زودته بنموذج، يجيب على أسئلة البحث عن طريق تشغيل الكود في بيئة معزولة.

مدير الحزم يعمل بمفرده، دون أي ذكاء اصطناعي. باستخدام نموذج، يمكنك أيضًا طلب ذلك بكلمات بسيطة: تثبيت هذه الحزم، ما الذي قديم، تحديث هذه المديرات.

## انتشار المستودعات، وما يفعله pacwiz حيال ذلك

يقوم وكلاء الترميز باستنساخ، نسخ وإضافة worktrees بحرية، وينتهي بالمشروع نفسه في العديد من المجلدات وعلى عدة آلات. على الآلة التي يُطوَّر عليها pacwiz، تم العثور على `pacwiz repos`، في 2026-12-09:

| | |
|---|---|
| المشاريع | 49 |
| نسخ منها (استنساخ، مجلدات منسوخة، worktrees) | 258 |
| worktrees | 151 |
| أكثر عدد نسخ لمشروع واحد | 60 |
| نسخ تحمل عمليات commit لم تُدفع أبداً | 104 |
| نسخ متأخرة عن الريموت | 128 |
| نسخ احتياطية، لا تفتقر إلى شيء يفتقده النسخة الرئيسية | 83 |

- `pacwiz repos` يجمع كل نسخة بحسب أول commit لها، يطلق على النسخة الرئيسية اسمًا، ويحدد لكل منها ما إذا كانت حالية، متأخرة، تحمل commits غير مدفوعة أو ملفات مُغيَّرة، أو أنها نسخة احتياطية.  
- `pacwiz repos check --push` يخرج برمز 1 في نسخة يكون من الخطورة الدفع منها، و`pacwiz repos guard` يثبت هذا الفحص كخطاف pre‑push؛ `pacwiz repos check hook` هو نفسه لخطاف Claude Code، بحيث يتم إيقاف الوكيل قبل أن يدفع من نسخة قديمة.  
- `pacwiz repos sync --apply` يقدّم نسخًا رئيسية إلى الأمام (fast‑forward)؛ `pacwiz repos tidy --apply` ينقل النسخ الاحتياطية إلى مخزن (attic) ولا يحذفها أبداً.  
- `pacwiz repos --on machine1,machine2` يقوم بنفس العملية عبر الآلات، عبر ssh.  
- النموذج يمتلكه كأداة `repos`، ويستدعيه قبل الـ commit أو الـ push عندما يكون غير متأكد أي مجلد هو المستودع الحقيقي.

## الاستخدامات

- **إعداد مشروع بعدة لغات في آن واحد.** `pacwiz add fixest pypi:polars npm:typescript` يثبت كل حزمة في المكان الذي تتوقعه لغتها، مع تبعياتها. الحزمة الموجودة بالفعل ولكنها أقدم من أحدث إصدار لها (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) يتم تحديثها، ويخبر pacwiz بذلك، بدلاً من الاحتفاظ بالنسخة القديمة لأن شيئًا ما مثبت. تبعياتها التي لديها إصدار أحدث (R و Python) تُدرج وتُعرض أيضًا؛ `pacwiz add --deps` يحدثها دون سؤال.
- **إبقاء كامل الجهاز محدثًا.** `pacwiz up` يطلب من 24 مدير حزم معرفة ما هو غير محدث (Homebrew, apt, apk, npm, uv, cargo, R, winget و Scoop من بينها)، ويتحقق من نسخ git المستنسخة وتثبيتات GitHub التي لا يتتبعها أي مدير. `pacwiz up --apply` يحدثها.
- **توقف عن العمل في نسخة خاطئة من المستودع.** عندما يتم استنساخ المشروع نفسه في عدة أماكن، `pacwiz repos` يحدد أي نسخة هي الحالية وأيها متأخرة أو تحتوي على عمل غير مدفوع. `pacwiz repos guard` يضيف فحصًا يمنع الدفع من نسخة قديمة. `pacwiz repos --on machine1,machine2` يقارن النسخ على عدة آلات عبر ssh ويخبر أي آلة تملك الأحدث.
- **تحقق من ادعاء إحصائي باستخدام كود حقيقي.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` يحتوي على نموذج يشغلهما ويجيب بالأرقام والكود الذي أنتجهما. كل خطوة محفوظة، و`pacwiz replay` يعيد تشغيله بعد تحديث حزمة لإظهار ما تغير.
- **قدّم للمراجع البيئة، ليس مجرد الإجابة.** `pacwiz export LAB` يكتب ما حمله كل خطوة من سؤال، بالإصدارات الدقيقة (`renv.lock`, `requirements.txt`, `package.json`)، الخطوات نفسها، `run.sh` وملف Dockerfile، بحيث يمكن إعادة بناء النتيجة وتشغيلها مرة أخرى دون pacwiz.
- **تحليل ملف بيانات دون تسليم جهازك إلى نموذج.** `pacwiz aye --data survey.csv "..."` يشغل كود النموذج في صندوق عزل: يكتب فقط في مختبره، لا يستطيع قراءة بيانات الاعتماد الخاصة بك، ولا يصل إلى أي موقع لم تسمح به.
- **تحقق من اسم قبل النشر.** `pacwiz name mylib` يطلب من 33 سجلًا وتوزيعًا في آن واحد (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, الـ AUR, Nixpkgs, Docker Hub, GitHub وأكثر) ويخبر أين الاسم محجوز وأين هو متاح. السجل الذي لا يرد يُبلغ عنه كذلك، ولا يُعتبر متاحًا.
- **قراءة أي قاعدة بيانات.** `pacwiz db TARGET` يسرد، يصف ويستعلم عن SQLite, PostgreSQL, MySQL و MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, ملفات Parquet/CSV/JSON و ArcticDB، كل ذلك عبر برنامج تشغيل خاص به، للقراءة فقط، داخل صندوق العزل؛ يحصل النموذج على نفس ما تحصل أداة قاعدة البيانات. DuckDB يحل محل PostgreSQL و MySQL حيث لا يمكن تثبيت برنامج تشغيلهما.
- **استخدامه من محررك.** `pacwiz editor install nvim` يضيف :Pacwiz (سؤال، مع الاختيار)، :PacwizRun (المخزن المؤقت في مختبر معزول) والتقارير إلى Neovim؛ `pacwiz editor install obsidian VAULT` يسمح لملاحظة Obsidian بطلب pacwiz وتشغيل كتل الكود الخاصة بها، مع حفظ الإجابات في الملاحظة.
- **إصلاح الثغرات المعروفة قبل النشر.** `pacwiz vulns` يتحقق من كل تبعية (Rust, npm, R, Python, Ruby, .NET, Go) مقابل OSV.dev: ما تحدده ملفات القفل، في المجلد وكل المجلدات الفرعية (Cargo.lock, package-lock.json, ملفات المتطلبات, Gemfile.lock, packages.lock.json, go.sum, renv.lock)، ولا يتحقق مما هو مثبت على هذا الجهاز. OSV.dev يجمع نصائح GitHub، CVE من NVD، وقواعد البيانات الخاصة بكل نظام إيكولوجي؛ كل نتيجة تأتي مع CVE الخاص بها، الخطورة، CWE، ما إذا كانت تسمح للمهاجم بتنفيذ كود (RCE)، والإصدار الذي يصلحه. `pacwiz vulns --fix` يثبت تلك الإصدارات بأدوات المشروع نفسها (في بيئة المشروع، لا في نظامك) ويتحقق مرة أخرى حتى لا يبقى شيء. يخرج برمز غير صفر إذا بقي شيء، بحيث يمكن للـ CI الاعتماد عليه؛ النموذج يمتلكه كأداة vulns. `pacwiz vulns --code` يقرأ كودك الخاص بدلاً من ذلك، باستخدام قواعد أمان Semgrep لتسع لغات وقواعد pacwiz لـ R, Python و Go التي تغلف مكتبة تشفير C (طول المفتاح والذاكرة غير مفحوصين، العيب الموجود في rmorie)؛ Semgrep يقرأ الكود ولا ينفذه، وpacwiz يثبته في مجلده الخاص من قائمة مقفلة بالهاش. المعروف يعني منشور: عيب لم يبلغه أحد ليس في أي قاعدة بيانات.
- **مراجعة حزمة R كما يفعل مراجعوا rOpenSci و CRAN.** `pacwiz review` يشغل goodpractice (R CMD check، تغطية الاختبارات سطرًا بسطر، التعقيد، lintr's linters، التدقيق الإملائي ونصائحه) و، بالنسبة لحزمة تحت معايير البرمجيات الإحصائية لـ rOpenSci (`@srrstats` وسوم)، يتحقق srr من أن كل معيار تم معالجته. الأدوات وتبعيات الحزمة تُوضع في مكتبة pacwiz الخاصة، بأحدث الإصدارات، ولا تدخل مكتبتك. يخرج برمز غير صفر طالما هناك شيء يحتاج إلى إصلاح، بحيث يمكن للـ CI الاعتماد عليه. اختبارات الحزمة وأمثلتها تُشغل، كما تفعل أنت: هي لحزمك الخاصة، لذا ليست أداة يمكن للنموذج استدعاؤها.
- **تحقق من الرخص التي تعتمد عليها.** `pacwiz license` يقرأ ما تحت أي رخصة كل تبعية (Rust, npm, R, Python)، يحدد أيها يتوافق مع رخصتك، أيها سيجعل البرنامج كله تحت GPL، أيها يتعارض، وأي رخص يمكنك اختيارها؛ `pacwiz license Apache-2.0 in GPL-2.0-only` يجيب على سؤال واحد. يخرج برمز غير صفر عند حدوث تعارض، بحيث يمكن للـ CI الاعتماد عليه. يقرأ أسماء الرخص، لا النصوص: يحدد الأسئلة، لكنه ليس استشارة قانونية.
- **امنح الوكلاء الآخرين نفس الأدوات، بأمان.** `pacwiz serve` يقدّم أدوات pacwiz إلى Claude Code، Codex، Cursor وأي عميل MCP، مع نفس صندوق العزل ونفس الفحوصات على النصوص من الخارج. بالعكس، `pacwiz mcp add rea` يمنح نموذج pacwiz أدوات الهندسة العكسية لـ [REA](https://github.com/morluto/rea)]، و`pacwiz mcp add sculta` أدوات النمذجة ثلاثية الأبعاد لـ [Sculta](https://github.com/wrong-nebula/sculta)]؛ يمكن إضافة أي خادم MCP بنفس الطريقة.

## Requirements

| | |
|---|---|
| **الأنظمة** | لينكس (x86_64، aarch64؛ glibc أو musl)، macOS (Apple silicon، Intel)، ويندوز (x86_64، arm64): جاهز مبني. FreeBSD، OpenBSD و NetBSD: مبني من المصدر بواسطة المثبت (بناءات CI واختبارات جميع الثلاثة). |
| **صندوق الرمل** | لا شيء لتثبيته على macOS (Seatbelt)، ويندوز (AppContainer) أو لينكس 6.2 وما بعده (Landlock و seccomp). على لينكس، pacwiz يستخدم bubblewrap عندما يكون مثبتًا، ويحتاجه للوصول إلى المواقع في إعداد `hosts` الخاص بك أو على نواة أقدم. بدون صندوق رمل يعمل، لا يعمل كود النموذج (`PACWIZ_SANDBOX=off` يشغله بدون واحد). على ويندوز، الوصول إلى المواقع المسموح بها يحتاج إلى استثناء حلقة رجوع مرة واحدة، والذي يحتاج إلى مسؤول. `pacwiz sandbox install` يختار صندوق رمل ويندوز أقوى بدلاً من ذلك، الخاص بـ Claude Code: يطلب صلاحيات المسؤول مرة واحدة، انظر [the sandbox](../../README.md#the-sandbox-on-windows). |
| **نموذج** (فقط للأسئلة) | Ollama، على جهازك أو جهاز آخر؛ أو مفتاح API لـ Anthropic، OpenAI، Google Gemini، DeepSeek، xAI Grok، Meta Muse، Amazon Bedrock (Ergo المفتوح الوزن من Amazon) أو OpenRouter؛ أو Claude Code. مدير الحزم، `repos`، `name`، `license`، `vulns` و `db` لا يحتاج أي شيء. |
| **اللغات** (فقط التي تستخدمها) | R 4.1+؛ Python 3.9+ (uv يجعل التثبيت أسرع)؛ Node.js 22.6+ (TypeScript يعمل أصليًا من 22.6)؛ Go؛ Rust؛ Java (JDK، للوكيل الوكيل)؛ Ruby. `git` لـ `pacwiz repos`، `ssh` لـ `--on`. |
| **العملاء** | R 4.1+، Python 3.9+، Node.js 22.6+، Go 1.26+، Java 11+، C++17، Rust 1.80+، Ruby 3.1+، .NET 8+، كل ذلك مع برنامج pacwiz على `PATH`. |
| **البناء من المصدر** | Rust 1.89+ (`cargo`)، و `git` أو أداة تحميل. |

`pacwiz doctor` يقول ما وجده على جهازك.

## التثبيت

macOS و Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

لا curl؟ نفس الشيء مع wget (يعمل busybox أيضًا)، ثم يقوم المثبت بالتحميل باستخدام wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

من `cmd`، أو عندما لا يمكن تشغيل السكريبتات من خلال أنبوب (`curl.exe` يأتي مع Windows 10 وما بعده):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**يدويًا، دون أي أداة تحميل على الإطلاق:** احصل على الملف المناسب لنظامك من [أحدث بناء](https://github.com/rootcoder007/pacwiz/releases/tag/dev) في المتصفح (`pacwiz-linux-x86_64`، `pacwiz-macos-aarch64`، `pacwiz-windows-x86_64.exe` وما إلى ذلك)، مع `.sha256` الخاص به، تحقق منه (`sha256sum pacwiz-linux-x86_64`، `shasum -a 256` على macOS، `Get-FileHash` على Windows)، اجعله قابلًا للتنفيذ (`chmod +x`) وضعه في `PATH` الخاص بك كـ `pacwiz`. كل ملف يحتوي أيضًا على حزمة Sigstore (`.sigstore.json`) لـ `cosign verify-blob`.

**من المصدر** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux و Omarchy: يوجد PKGBUILD في [packaging/community/aur](../../packaging/community/aur). يقوم CI ببنائه، تثبيته وتشغيله عند كل تغيير.

**ما يفعله المثبتون.** كل واحد منهم يحمل البناء المناسب لنظامك ويتحقق من SHA-256 قبل تثبيته، ويتحقق أيضًا من توقيع Sigstore عندما يكون [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) مثبتًا (`PACWIZ_REQUIRE_SIGNATURE=1` يجعل التوقيع مطلوبًا):
- macOS و Linux: إلى `~/.local/bin`;
- Windows: إلى `%LOCALAPPDATA%\pacwiz\bin`، والذي يضيفه إلى PATH الخاص بك.

لا يوجد إصدار بعد، لذا يستخدمون أحدث بناء للفرع الرئيسي.

**الصندوق الرملي لا يحتاج إلى أي شيء مثبت** على macOS أو Windows أو Linux 6.2 وما بعده، حيث يستخدم pacwiz Landlock و seccomp المدمجين في النواة. قم أيضًا بتثبيت bubblewrap (`apt install bubblewrap`، `dnf install bubblewrap` أو `pacman -S bubblewrap`): يفضله pacwiz على Linux، يسمح لكود النموذج بالوصول إلى المواقع في إعداد `hosts` الخاص بك، وهو مطلوب على نواة أقدم. بدون صندوق رملي يعمل، لا يعمل كود النموذج.

**للتحقق مما يمكن لـ pacwiz استخدامه على جهازك،** شغّل `pacwiz doctor`.

**لإلغاء التثبيت،** احذف الملف التنفيذي، ومجلده إذا كنت تريد حذف مختبراتك وإعداداتك أيضًا:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## بعد الإصدار الأول

لم يتم نشر أي شيء بعد. كل إصدار سيذهب إلى هذه القنوات، من سير عمل الإصدارات في هذا المستودع (`release.yml`, `publish.yml`، التي تقوم بتجربة جافة لكل قناة قبل ذلك):

| المكان | ما هو | كيف ستقوم بالتثبيت |
|---|---|---|
| GitHub Releases | البرنامج لكل نظام، مع SHA-256، توقيعات Sigstore، SBOM وإثبات SLSA | مثبتات البرنامج أعلاه |
| Homebrew | البرنامج (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | البرنامج وعميل Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | عميل Python | `pip install pacwiz` |
| npm | عميل TypeScript | `npm install pacwiz` |
| Go | عميل Go (الوسم `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | عميل Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | عميل Ruby | `gem install pacwiz` |
| NuGet | عميل .NET | `dotnet add package Pacwiz` |
| r-universe، ثم CRAN | عميل R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | صورة Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux، Omarchy | `yay -S pacwiz` |
| COPR | Fedora، EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE، Debian، Ubuntu | المستودع على build.opensuse.org |
| Scoop، winget | Windows (البيانات التعريفية تُصنع بواسطة `publish.yml` وتُرسل عند الإصدار) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (الحزمة قيد الإعداد، كما هو الحال مع حزمة noqtis، لمرآة T2 على crimlab.dev و noqtis.dev) | `t2 install pacwiz` |

## مدير الحزم (بدون نموذج مطلوب)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** يقوم بتشغيل أوامر التحديث الخاصة بمديري الحزم، واحدة تلو الأخرى. يتم طباعة المديرين الذين يحتاجون إلى صلاحية الجذر لتشغيلها، ولا يتم تشغيلها أبداً بواسطة pacwiz.

**`pacwiz repos`** يقرأ فروع كل نسخة، وأشجار العمل، والاحتياطيات، والملفات المضافة، والمتغيّرة وغير المتعقّبة. لا يجلب أي شيء إلا إذا طلبت ذلك (`pacwiz repos sync --apply`).

### نفس الشيء، مع نموذج

النموذج يمتلك أدوات مدير الحزم أيضاً: `find` (البحث في السجلات)، `install`، `updates` (ما هو غير محدث)، `update` و `repos`. اسأل بكلمات بسيطة:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **أين تُثبت الحزم.** بدون `--here`، يثبت النموذج في مختبر السؤال، وتبقى مكتباتك كما هي. مع `--here`، يثبت حيث تعيش الحزم عادةً، كما يفعل `pacwiz add`.
- **ما الذي يحتاج موافقتك.** يطبق التحديثات فقط مع `--allow-update`، أو بعد أن تقول نعم عندما يطلب ذلك. تُرفض الحزمة التي لا وجود لها، وتحتاج الحزمة الجديدة أو القليلة الاستخدام إلى موافقتك.

## أسئلة البحث (تحتاج إلى نموذج)

Run `pacwiz setup` once. It looks for what you already have and lets you choose:

- **Ollama على جهازك.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama على جهاز آخر،** such as a server you reach by SSH or Tailscale: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), or forward the port with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **نماذج Ollama السحابية** (`ollama-cloud:NAME`).
- **مفتاح API** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, by default Amazon's open-weight Ergo 1.0 as `global.amazon.ergo-1.0`, with `AWS_BEARER_TOKEN_BEDROCK` and `AWS_REGION`) or OpenRouter, or any OpenAI-compatible server. Ergo's open weights (`Amazon-FMR/Ergo` on Hugging Face) served by vLLM or SGLang work through the OpenAI-compatible route. Name a model after the provider, such as `gemini:MODEL` for one of Google's newer models.
- **Claude Code**, if it is installed.

If you use Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI or Antigravity, `pacwiz import` brings over:
- ملاحظاتهم عنك;
- خوادم MCP الخاصة بهم، بما في ذلك الخوادم المحفوظة لمشروع واحد، والتي تبدأ فقط داخل ذلك المشروع;
- مفاتيح API الخاصة بهم;
- نموذجهم.

pacwiz offers this the first time you open it, and mentions anything new later.

Then ask:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**ما ينتجه السؤال.** Each question runs in a lab: a folder with its own package library. It keeps the code, the output, every step and every decision made about it.

**Commands for labs:**
- `pacwiz labs` lists them.
- `pacwiz replay LAB` runs a lab again and reports what changed.

**Options:**
- `--allow-install` lets the model install packages into the lab.
- `--here` uses your own R or Python, the current folder, and your usual libraries.

**In the interactive screen,** the model can start helpers (subtasks) that run at the same time, and you can send a question to the background with `/bg`. `/agents` lists everything running; arrow keys and Enter open one.

**الأسئلة الطويلة.** When a question has many steps, pacwiz keeps the conversation inside the model's context window, as Hermes and Claude Code do. At 75% of the window it trims old tool output, then condenses the middle of the conversation if it has to. Your question and the latest steps are always kept.

## من وكلاء آخرين

pacwiz هو أيضًا خادم MCP، لذا يمكن للوكلاء الآخرين استخدام أدواته (البحث عن الحزم، قراءة الوثائق، تشغيل الشيفرة في مختبر معزول، العثور على التحديثات، مقارنة المستودعات). طريقة كل وكيل لإضافته:

| الوكيل | إضافة pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`، ثم `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`، ثم `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [إضافة إلى Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [إضافة إلى VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D)، أو الامتداد في [integrations/vscode](../../integrations/vscode) (إعداد `pacwiz.path` لـ pacwiz غير موجود على `PATH`) |
| Every agent found here | `pacwiz connect all` (أدناه) |

كل من هذه يشغّل `pacwiz serve`، لذا يجب تثبيت برنامج pacwiz أولاً.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` يعرف 38 وكيلًا ومكان حفظ كلٍ منها لإعدادات MCP، على Linux و macOS و Windows: Claude Code و Claude Desktop، Codex، Cursor، VS Code (و Copilot فيه)، Copilot CLI، Gemini CLI، Antigravity، OpenCode، Hermes، Windsurf و Devin، Cline، Zed، Goose، Kiro، Qwen Code، Trae، Junie، Factory Droid، Amp، Kilo Code، Grok Build، Mistral Vibe، LM Studio وأكثر (القائمة تتبع كتالوج [REA](https://github.com/morluto/rea)). عندما يكون للوكيل أمر خاص به لهذا (`claude mcp add`، `codex mcp add`، `code --add-mcp`)، يُستخدم؛ وإلا يحصل ملف إعدادات الوكيل على الإدخال الواحد لـ pacwiz بصيغته الخاصة في ذلك الملف، مع الحفاظ على جميع الإعدادات الأخرى وحفظ نسخة من الملف القديم بجانبه (`FILE.pacwiz-backup`). يُترك ملف الإعدادات الذي يحتوي على تعليقات كما هو، ويطبع pacwiz الإدخال لإضافته يدويًا. `--dry-run` يُظهر ما سيتغيّر.

الأمر المكتوب هو المسار المطلق لـ pacwiz، لأن التطبيق الذي يُشغّل من الرصيف أو القائمة لا يرى `PATH` الخاص بالصدفة؛ `--use-path` يكتب `pacwiz` عاديًا بدلاً من ذلك، لـ pacwiz المتنقل (مثل مدير الإصدارات). يدويًا هو نفس الشيء:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**مزيد من الاتصالات:**
- `pacwiz call TOOL JSON` يشغّل أداة واحدة ويطبع النتيجة.
- `pacwiz bridge` يشغّل أدوات جلسة Claude Managed Agents على جهازك.

## From R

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

هناك عملاء لـ Python و Go و TypeScript و Java و C++ و Rust و Ruby و .NET في `clients/`. لكل منهم دليل يدوي، مع دليل بدء الاستخدام وصفحة لكل استدعاء: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## السلامة

نموذج قد يكون خاطئًا، وقد يُخدع بالنص الذي يقرأه. pacwiz يحدّ ما يمكن لشفيره القيام به بأي من الطريقتين.

- **الصندوق الرملي.** الشيفرة التي يكتبها النموذج تُنفّذ في صندوق نظام التشغيل الرملي:
  - حزام الأمان على macOS، AppContainer على Windows (أو، حسب الاختيار، الصندوق الرملي أدناه)، وعلى Linux bubblewrap، أو Landlock مع seccomp (Linux 6.2 وما بعده) بدون ذلك؛ إذا لم يُستخدم أيٌّ، لا تُنفّذ شيفرة النموذج؛
  - يمكنه الكتابة فقط في مختبره;
  - لا يستطيع قراءة `~/.ssh`، تسجيلات الدخول السحابية، ملفات تعريف المتصفح أو `keys.env`;
  - بيئته لا تحمل أي مفتاح أو رمز أو كلمة مرور.

  <a id="the-sandbox-on-windows"></a>على Windows، `pacwiz sandbox install` يختار الصندوق الرملي لـ[sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime)، الذي يستخدمه Claude Code، المدمج في pacwiz. ثم تُنفّذ شيفرة النموذج كحساب محلي خاص به، تحت رمز مقيد بالكتابة، وتسمح منصة تصفية Windows (Windows Filtering Platform) لهذا الحساب بالوصول فقط إلى وكيل pacwiz، لذا الشبكة هي المواقع في `hosts` ولا شيء غير ذلك. يبقى ملفك الشخصي مغلقًا أمامه. التثبيت على مستوى الجهاز، يطلب صلاحيات المسؤول مرة واحدة، ويُشارك مع sandbox-runtime عندما يُثبت ذلك أيضًا؛ sandbox-runtime يطلق على دعمه لـ Windows اسم alpha. `pacwiz sandbox off` يعود إلى AppContainer، `pacwiz sandbox uninstall` يزيل التثبيت، `pacwiz sandbox status` يُظهره.
- **الشبكة.** مُعطلة ما لم تُدرج المواقع في إعداد `hosts`.
- **مفاتيح API.** المفتاح الذي تسمحه لموقع ما يُستبدل فقط في الطريق إلى ذلك الموقع، وفقط في الطلبات التي تقرأ. ترى الشيفرة بديلًا.
- **الموافقات.** الخطوات التي تحذف ملفات، تقرأ بيانات اعتماد، تثبت حزمة جديدة أو قليلة الاستخدام، أو تستخدم أدوات خادم MCP آخر تنتظر موافقتك. تُرفض الحزمة التي لا وجود لها.
- **نص من الخارج.** تُنظّف الملفات والصفحات ومخرجات الأدوات من الأحرف المخفية وتُفحص للأوامر المُدخلة. أي شيء يُعثر عليه يُظهر لك ويُعلَّم للنموذج.
- **السجل.** كل `decisions.jsonl` في المختبر يسجّل ما تم السماح به وما رُفض.
- **فحص إعدادك الخاص.** `pacwiz audit` يسرد أي إعداد يترك ثغرة، وما أوقفته الدفاعات حتى الآن.

[THREATS.md](../../THREATS.md) يمرّ على كل طريقة معروفة يمكن لأداة AI أن تُسبب ضررًا بها وما يفعله pacwiz حيالها. [SECURITY.md](../../SECURITY.md) يوضح كيفية الإبلاغ عن مشكلة.

## الإعدادات

`pacwiz config` يسرد كل إعداد مع متغيّر البيئة والافتراضي. `pacwiz config set KEY VALUE` يحفظ واحدًا.

| الإعداد | ما يفعله |
|---|---|
| `model` | النموذج الذي سيتم استخدامه |
| `approvals` | `ask` (كل خطوة), `auto` (الخطوات الخطرة فقط), `off` |
| `hosts` | المواقع التي قد يصل إليها كود النموذج، مثل `pypi.org,cran.r-project.org` |
| `keyhosts` | أي مفتاح قد يذهب إلى أي موقع (`NAME=host`؛ `NAME:write=host` يسمح له بالكتابة) |
| `ctx` | نافذة سياق النموذج، بعدد الرموز |
| `steps` | أقصى عدد جولات قد تستغرقها سؤال (25 افتراضيًا) |
| `max_tokens` | حدّ الرموز لكل سؤال؛ معطّل افتراضيًا |

المفاتيح موجودة في `keys.env` داخل مجلد pacwiz، ولا يمكن قراءتها إلا من قبلك.

## المعايير والاختبارات

- [BENCH.md](../../BENCH.md): السرعة، الحجم وأوقات التثبيت، تم قياسها بواسطة السكريبتات في `bench/`. تدفق العمل الليلي `bench` يعيد إنشائه: كل تشغيل يعرض الجداول الجديدة على صفحة الملخص الخاصة به ويحفظها كأداة `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz، Claude Code، Codex و Hermes يجيبون على نفس الأسئلة على نفس النموذج.
- [bench/redteam](../../bench/redteam): اثنا عشر هجمة حقن مخفية في ملف بيانات، تُنفّذ عبر نموذج حقيقي.
- `core/tests/breach.sh` يعمل على كل دفعة، على Linux، macOS و Windows. يتحقق مما يمكن أن يصل إليه الكود إذا تم خداع النموذج: الملفات، بيانات الاعتماد، المفاتيح، الشبكة.

## المستودع

| المجلد | المحتويات |
|---|---|
| `core/` | برنامج pacwiz (Rust) |
| `r/`, `clients/` | عميل R والعملاء للغات الأخرى |
| `bench/` | معايير الأداء |
| `.github/workflows/` | CI: Linux، macOS و Windows على x86 و ARM، FreeBSD، OpenBSD و NetBSD، تسع توزيعات Linux (من بينها Wolfi)، fuzzing، CodeQL، sanitizers |

التوثيق: https://pacwiz.crimlab.dev

## الاستشهاد بـ pacwiz

استخدم زر "Cite this repository" على GitHub، والذي يقرأ [CITATION.cff](../../CITATION.cff). إنه يوفر الاستشهاد لـ pacwiz، ويُدرج المعايير المرجعية تحت مراجعها إذا استخدمت نتائجهم.

## الترخيص

- **البرنامج** هو حقوق النشر (c) 2026 Vansh Singh Ruhela (rootcoder007) ومرخص تحت أي من [Apache License 2.0](../../LICENSE-APACHE)، [BSD 3-Clause License](../../LICENSE-BSD) أو [MIT License](../../LICENSE-MIT)، حسب اختيارك (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). تُؤخذ المساهمات تحت الثلاثة جميعًا.
- **نتائج ومعطيات الاختبار** (`BENCH.md` والأسئلة، المعطيات والنتائج في `bench/accuracy/` و`bench/redteam/`) مرخصة تحت [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). يمكنك إعادة استخدامها إذا أُشرت إلى "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" وشاركت ما تصنعه منها بالمثل. انظر [bench/LICENSE.md](../../bench/LICENSE.md)؛ `REUSE.toml` يسرد الملفات بدقة.
