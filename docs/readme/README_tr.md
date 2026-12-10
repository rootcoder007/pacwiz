<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · **Türkçe** · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Türkçe: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source e791ac631879e66c -->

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

pacwiz yedi dil için paketleri kurar ve günceller, git depolarınızın kopyalarını izler ve ona bir model verirseniz, bir sandbox içinde kod çalıştırarak araştırma sorularını yanıtlar.

Paket yöneticisi kendi başına çalışır, AI olmadan. Bir model ile, aynı zamanda sade bir dille de sorabilirsiniz: bu paketleri kur, neler güncel değil, bu yöneticileri güncelle.

## Depo yayılması ve pacwiz'in bu konuda yaptığı şey

Kodlama ajanları serbestçe klonlar, kopyalar ve çalışma ağaçları ekler, ve aynı proje birçok klasörde ve birkaç makinede bulunur. pacwiz'in geliştirildiği makinede, `pacwiz repos` bulundu, 2026-12-09 tarihinde:

| | |
|---|---|
| projeler | 49 |
| kopyaları (klonlar, kopyalanmış klasörler, çalışma ağaçları) | 258 |
| çalışma ağaçları | 151 |
| bir projeden en çok kopya | 60 |
| hiç itilmeyen commit'leri tutan kopyalar | 104 |
| uzak depolarının gerisinde olan kopyalar | 128 |
| yedek kopyalar, ana kopyanın eksik bir şeyine sahip olmayan | 83 |

Geride kalan bir kopyada yapılan iş, itildiğinde GitHub'da zaten olan işi geri alabilir; yedek bir kopyada bırakılan iş ise kolayca kaybolur. pacwiz bunu kontrol altında tutar:

- `pacwiz repos` her kopyayı ilk commit'ine göre gruplar, ana kopyayı adlandırır ve her biri için güncel mi, geride mi, itilmeyen commit'leri veya değişmiş dosyaları tutuyor mu, yoksa yedek mi olduğunu söyler.
- `pacwiz repos check --push` itme riskli olduğunda bir kopyada 1 çıkış verir ve `pacwiz repos guard` bu kontrolü bir pre‑push kancası olarak kurar; `pacwiz repos check hook` Claude Code kancası için aynı şeyi yapar, böylece bir ajan eski bir kopyadan itmeden önce durdurulur.
- `pacwiz repos sync --apply` ana kopyaları hızlı‑ileri alır; `pacwiz repos tidy --apply` yedek kopyaları bir çatıya taşır ve asla silmez.
- `pacwiz repos --on machine1,machine2` makineler arasında, ssh üzerinden aynı şeyi yapar.
- Model bunu `repos` aracı olarak sahiplenir ve gerçek deponun hangi klasör olduğu belli olmadığında commit veya push yapmadan önce çağırır.

## Kullanımlar

- **Aynı anda birden fazla dilde bir proje kurun.** `pacwiz add fixest pypi:polars npm:typescript` her paketi kendi dilinin beklediği yere, bağımlılıklarıyla birlikte kurar. Zaten mevcut ama en yeni sürümünden daha eski bir paket (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) güncellenir ve pacwiz bunu bildirir, bir şey yüklü olduğu için eski kopya tutulmaz. Daha yeni bir sürümü olan bağımlılıkları (R ve Python) da listelenir ve sunulur; `pacwiz add --deps` sorulmadan günceller.

- **Tüm bir makineyi güncel tutun.** `pacwiz up` bildiği 24 paket yöneticisine (Homebrew, apt, apk, npm, uv, cargo, R, winget ve Scoop gibi) neyin güncel olmadığını sorar ve hiçbir yöneticinin izlemediği git klonlarını ve GitHub kurulumlarını kontrol eder. `pacwiz up --apply` bunları günceller.

- **Bir depoyu yanlış kopyasında çalışmayı bırakın.** Aynı proje birkaç yerde klonlanmışken, `pacwiz repos` hangi kopyanın güncel, hangilerinin geride veya itilmeyen çalışması olduğunu söyler. `pacwiz repos guard` eski bir kopyadan itme yapılmasını durduran bir kontrol ekler. `pacwiz repos --on machine1,machine2` ssh üzerinden birkaç makinedeki kopyaları karşılaştırır ve hangi makinenin en yeni olduğunu söyler.

- **İstatistiksel bir iddiayı gerçek kodla kontrol edin.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` bir modelin her iki yönde de çalıştırılmasını sağlar ve sayılarla birlikte onları üreten kodu yanıt olarak verir. Her adım korunur ve `pacwiz replay` bir paket güncellemesinden sonra tekrar çalıştırılarak neyin değiştiği gösterilir.

- **Bir gözden geçiren kişiye sadece cevabı değil, ortamı da verin.** `pacwiz export LAB` bir sorunun her adımını, tam sürümlerle (`renv.lock`, `requirements.txt`, `package.json`), adımları kendisi, `run.sh` ve bir Dockerfile ile yazar, böylece sonuç pacwiz olmadan yeniden oluşturulup çalıştırılabilir.

- **Modeli makinenize vermeden bir veri dosyasını analiz edin.** `pacwiz aye --data survey.csv "..."` modelin kodunu bir sandbox içinde çalıştırır: sadece kendi laboratuvarına yazar, kimlik bilgilerinizi okuyamaz ve izin vermediğiniz hiçbir web sitesine erişmez.

- **Yayınlamadan önce bir ismi kontrol edin.** `pacwiz name mylib` aynı anda 33 kayıt defteri ve dağıtımı (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub ve daha fazlası) sorgular ve ismin alınıp alınmadığını, nerede boş olduğunu söyler. Cevap vermeyen bir kayıt defteri olduğu gibi raporlanır, asla boş olarak gösterilmez.

- **Herhangi bir veritabanını okuyun.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL ve MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON dosyaları ve ArcticDB gibi veritabanlarını, her biri kendi sürücüsü aracılığıyla, yalnızca okuma izniyle sandbox içinde listeler, tanımlar ve sorgular; model aynı veriyi db aracı gibi alır. DuckDB, sürücüsü kurulamadığında PostgreSQL ve MySQL yerine geçer.

- **Editörünüzden kullanın.** `pacwiz editor install nvim` Neovim’e :Pacwiz (seçimle sor), :PacwizRun (sandbox’ta bir tampon) ve raporları ekler; `pacwiz editor install obsidian VAULT` bir Obsidian notunun pacwiz’i sorup kod bloklarını çalıştırmasına izin verir, yanıtlar notta tutulur.

- **Gönderimden önce bilinen güvenlik açıklarını düzeltin.** `pacwiz vulns` her bağımlılığı (Rust, npm, R, Python, Ruby, .NET, Go) OSV.dev’e karşı kontrol eder: klasörde ve alt klasörlerdeki kilit dosyalarının (Cargo.lock, package-lock.json, requirements dosyaları, Gemfile.lock, packages.lock.json, go.sum, renv.lock) neyi sabitlediğini, bu makinede yüklü olanı değil. OSV.dev GitHub tavsiyelerini, NVD’nin CVE’lerini ve her ekosistemin kendi veritabanını toplar; her bulgu CVE, şiddet, CWE, saldırganın kod çalıştırıp çalıştıramayacağı (RCE) ve düzeltici sürüm bilgilerini içerir. `pacwiz vulns --fix` bu sürümleri projenin kendi araçlarıyla (proje ortamına, sisteminize değil) kurar ve hiçbir şey kalmayana kadar tekrar kontrol eder. Bir tane kaldığında sıfır olmayan bir çıkış verir, böylece CI bunu engelleyebilir; model bunu “vulns” aracı olarak taşır. `pacwiz vulns --code` bunun yerine kendi kodunuzu okur, Semgrep’in dokuz dil için güvenlik kuralları ve pacwiz’in R, Python ve Go kodu için (C kripto kütüphanesini saran, kontrol edilmemiş anahtar ve tampon uzunlukları, rmorie’de bulunan hata) kurallarıyla; Semgrep kodu okur ama çalıştırmaz ve pacwiz onu hash‑kilitli bir listeden kendi klasörüne kurar. “Known” yayımlanmış demektir: kimsenin rapor etmediği bir hata hiçbir veritabanında bulunmaz.

- **Bir R paketini rOpenSci ve CRAN inceleme ekibi gibi gözden geçirin.** `pacwiz review` goodpractice (R CMD check, satır satır test kapsamı, karmaşıklık, lintr’in denetleyicileri, yazım denetimi ve önerileri) çalıştırır ve rOpenSci’nin istatistiksel yazılım standartları (`@srrstats` etiketleri) altındaki bir paket için srr, her standardın karşılandığını kontrol eder. Araçlar ve paket bağımlılıkları pacwiz’in kendi kütüphanesine, güncel sürümlere konur, sizin ortamınıza dokunmaz. Bir şey düzeltilecekken sıfır olmayan çıkış verir, böylece CI bunu engelleyebilir. Paketin kendi testleri ve örnekleri sizin gibi çalıştırılır; bu sizin paketleriniz içindir, modelin çağırabileceği bir araç değildir.

- **Bağımlı olduğunuz lisansları kontrol edin.** `pacwiz license` her bağımlılığın hangi lisans altında olduğunu (Rust, npm, R, Python) okur, sizin lisansınızla uyumlu olanları, tüm programı GPL altına çekecekleri, çakışanları ve alabileceğiniz lisansları söyler; `pacwiz license Apache-2.0 in GPL-2.0-only` tek bir soruya yanıt verir. Çakışma olduğunda sıfır olmayan çıkış verir, böylece CI bunu engelleyebilir. Lisans adlarını, metinlerini değil, okur: soruları bulur, hukuki tavsiye değildir.

- **Diğer ajanlara aynı araçları güvenli bir şekilde verin.** `pacwiz serve` pacwiz’in araçlarını Claude Code, Codex, Cursor ve herhangi bir MCP istemcisine aynı sandbox ve dış metin kontrolleriyle sunar. Tersine, `pacwiz mcp add rea` pacwiz’in modeline [REA](https://github.com/morluto/rea)’nin ters‑mühendislik araçlarını ve `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)’nin 3D modellemesini verir; herhangi bir MCP sunucusu aynı şekilde eklenebilir.

## Gereksinimler

| | |
|---|---|
| **Sistemler** | Linux (x86_64, aarch64; glibc veya musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): hazır-derlenmiş. FreeBSD, OpenBSD ve NetBSD: kurucu tarafından kaynak kodundan derlenir (CI üçünü de oluşturur ve test eder). |
| **Kum Kutusu** | macOS (Seatbelt), Windows (AppContainer) veya Linux 5.13 ve üzeri (Landlock ve seccomp) için kurulacak bir şey yok. Linux'ta, model kodunun `hosts` ayarınızdaki sitelere ulaşması gerekiyorsa veya çekirdeğiniz daha eskiyse bubblewrap da gerekir. Windows'ta, izin verilen sitelere ulaşmak bir kez yapılan loopback muafiyeti gerektirir; bu bir yöneticiyi gerektirir. |
| **Bir model** (sadece sorular için) | Ollama, kendi makinenizde ya da başka birinde; ya da Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Amazon'un açık ağırlıklı Ergo) veya OpenRouter için bir API anahtarı; ya da Claude Code. Paket yöneticisi, `repos`, `name`, `license`, `vulns` ve `db` hiçbirine ihtiyaç duymaz. |
| **Diller** (sadece kullandıklarınız) | R 4.1+; Python 3.9+ (uv kurulumları hızlandırır); Node.js 22.6+ (TypeScript 22.6'dan itibaren yerel çalışır); Go; Rust; Java (bir JDK, proxy ajanı için); Ruby. `git` için `pacwiz repos`, `ssh` için `--on`. |
| **İstemciler** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, her biri `PATH` üzerindeki pacwiz programı ile. |
| **Kaynak Koddan Derleme** | Rust 1.88+ (`cargo`), ve `git` ya da bir indirme aracı. |

`pacwiz doctor` makinenizde ne bulduğunu söyler.

## Kurulum

macOS ve Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl yok mu? Aynı şey wget ile (busybox'ün de çalışır), ve kurucu daha sonra wget ile indirir:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd`'den, ya da betiklerin bir borudan çalışmayabileceği durumlarda (`curl.exe` Windows 10 ve sonrası ile birlikte gelir):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Elle, hiç indirme aracı kullanmadan:** tarayıcıda [en yeni yapı](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] üzerinden sisteminiz için dosyayı alın (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` vb.), onun `.sha256` ile, kontrol edin (`sha256sum pacwiz-linux-x86_64`, macOS'ta `shasum -a 256`, Windows'ta `Get-FileHash`), çalıştırılabilir yapın (`chmod +x`) ve `PATH`'nize `pacwiz` olarak koyun. Her dosyanın ayrıca `cosign verify-blob` için bir Sigstore paketi (`.sigstore.json`) vardır.

**Kaynağından** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux ve Omarchy: bir PKGBUILD [packaging/community/aur](../../packaging/community/aur)] içinde. CI bunu derler, kurar ve her değişiklikte çalıştırır.

**Kurucuların ne yaptığı.** Her biri sisteminiz için yapıyı indirir ve kurmadan önce SHA-256'sını kontrol eder, ayrıca [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) kuruluysa (`PACWIZ_REQUIRE_SIGNATURE=1` imzayı zorunlu kılar) Sigstore imzasını da kontrol eder:
- macOS ve Linux: `~/.local/bin` içine;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` içine, bu da PATH'inize eklenir.

Henüz bir sürüm yok, bu yüzden ana dalın en yeni yapısını alırlar.

**Sandbox, macOS, Windows veya Linux 5.13 ve üzeri üzerinde hiçbir şey kurulu olmasına ihtiyaç duymaz.** Linux'ta pacwiz, çekirdeğin kendi Landlock ve seccomp'ını kullanır. Model kodunun `hosts` ayarınızdaki sitelere ulaşması gerekiyorsa veya çekirdeğiniz daha eskiyse bubblewrap'i de kurun (`apt install bubblewrap`, `dnf install bubblewrap` veya `pacman -S bubblewrap`).

**pacwiz'in makinenizde ne kullanabileceğini kontrol etmek için** `pacwiz doctor` komutunu çalıştırın.

**Kaldırmak için,** ikili dosyayı silin ve laboratuvarlarınız ve ayarlarınız da gitmesini istiyorsanız klasörünü de silin:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## İlk sürümden sonra

Henüz bir şey yayınlanmadı. Her sürüm, bu depodaki sürüm iş akışlarından (`release.yml`, `publish.yml`, her kanalda önceden deneme çalıştırması yapar) bu yerlere gider:

| nerede | ne | nasıl kuracaksınız |
|---|---|---|
| GitHub Releases | her sistem için program, SHA-256, Sigstore imzaları, SBOM ve SLSA kaynaklarıyla | yukarıdaki kurulum dosyaları |
| Homebrew | program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | program ve Rust istemcisi | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python istemcisi | `pip install pacwiz` |
| npm | TypeScript istemcisi | `npm install pacwiz` |
| Go | Go istemcisi (etiket `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java istemcisi | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby istemcisi | `gem install pacwiz` |
| NuGet | .NET istemcisi | `dotnet add package Pacwiz` |
| r-universe, ardından CRAN | R istemcisi | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | bir Wolfi imajı | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org üzerindeki depo |
| Scoop, winget | Windows (manifestolar `publish.yml` tarafından hazırlanır ve sürümde gönderilir) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (paket, noqtis'in paketi gibi, crimlab.dev ve noqtis.dev üzerindeki T2 aynaları için hazırlanıyor) | `t2 install pacwiz` |

## Paket yöneticisi (model gerekmez)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** paket yöneticilerinin kendi güncelleme komutlarını birer birer çalıştırır. Root gerektiren yöneticiler sizin çalıştırmanız için yazdırılır, pacwiz tarafından asla çalıştırılmaz.

**`pacwiz repos`** her kopyanın dallarını, çalışma ağaçlarını, yığınlarını ve hazırlanmış, değişmiş ve izlenmeyen dosyalarını okur. Sadece siz ister (`pacwiz repos sync --apply`) istemediğiniz sürece hiçbir zaman fetch yapmaz.

### Aynısı, bir model ile

Modelin de paket yöneticisi araçları vardır: `find` (kayıtları arar), `install`, `updates` (neyin güncel olmadığını gösterir), `update` ve `repos`. Düz metinle sorun:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Kurulumların nereye gittiği.** `--here` olmadan model, sorunun laboratuvarına kurar ve kendi kütüphaneleriniz olduğu gibi kalır. `--here` ile paketlerin genellikle bulunduğu yere kurar, tıpkı `pacwiz add` gibi.
- **Ne onayınızı gerektirir.** Güncellemeleri yalnızca `--allow-update` ile ya da siz onay verdiğinizde uygular. Var olmayan bir paket reddedilir ve yeni ya da az kullanılan bir paket onayınızı ister.

## Araştırma soruları (bir modele ihtiyaç duyar)

`pacwiz setup`'yi bir kez çalıştırın. Sahip olduklarınızı arar ve seçmenize izin verir:

- **Makinenizde Ollama.** Ücretsiz ve özel: [Ollama](https://ollama.com)'yi kurun, ardından `ollama pull qwen3.5:4b`.
- **Başka bir makinede Ollama,** örneğin SSH veya Tailscale ile eriştiğiniz bir sunucu: `OLLAMA_HOST`'yi ona ayarlayın (`OLLAMA_HOST=myserver:11434`), ya da portu `ssh -N -L 11434:localhost:11434 myserver` ile yönlendirip yerelmiş gibi kullanın.
- **Ollama bulut modelleri** (`ollama-cloud:NAME`).
- **Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, varsayılan olarak Amazon'un açık ağırlıklı Ergo 1.0'i `global.amazon.ergo-1.0` olarak, `AWS_BEARER_TOKEN_BEDROCK` ve `AWS_REGION` ile) veya OpenRouter, ya da herhangi bir OpenAI‑uyumlu sunucu için bir API anahtarı. vLLM veya SGLang tarafından sunulan Ergo'nun açık ağırlıkları (`Amazon-FMR/Ergo` Hugging Face'te) OpenAI‑uyumlu yol üzerinden çalışır. Sağlayıcıya göre bir model adı verin, örneğin Google'ın yeni modellerinden biri için `gemini:MODEL`.
- **Claude Code**, kuruluysa.

Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI veya Antigravity kullanıyorsanız, `pacwiz import` şunları getirir:
- sizinle ilgili notları;
- bir proje için tutulan ve yalnızca o proje içinde başlayan MCP sunucuları;
- API anahtarları;
- model.

pacwiz bunu ilk kez açtığınızda sunar ve daha sonra yeni bir şey olduğunda belirtir.

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Bir sorunun ürettiği şey.** Her soru bir laboratuvarda çalışır: kendi paket kütüphanesine sahip bir klasör. Kod, çıktı, her adım ve onunla ilgili alınan tüm kararları saklar.

**Laboratuvar komutları:**
- `pacwiz labs` bunları listeler.
- `pacwiz replay LAB` bir laboratuvarı tekrar çalıştırır ve ne değiştiğini raporlar.

**Seçenekler:**
- `--allow-install` modelin laboratuvara paket kurmasına izin verir.
- `--here` kendi R veya Python'unuzu, geçerli klasörü ve alışık olduğunuz kütüphaneleri kullanır.

**Etkileşimli ekranda,** model aynı anda çalışan yardımcıları (alt görevleri) başlatabilir ve `/bg` ile bir soruyu arka plana gönderebilirsiniz. `/agents` çalışan her şeyi listeler; ok tuşları ve Enter birini açar.

**Uzun sorular.** Bir sorunun birçok adımı olduğunda, pacwiz konuşmayı modelin bağlam penceresi içinde tutar, Hermes ve Claude Code gibi. Pencerenin %75'ine ulaştığında eski araç çıktısını kırpar, gerekirse konuşmanın ortasını sıkıştırır. Sorunuz ve en son adımlar her zaman korunur.

## Diğer ajanlardan

pacwiz aynı zamanda bir MCP sunucusudur, bu yüzden diğer ajanlar araçlarını (paketleri arama, belgeleri okuma, kodu izole bir laboratuvarda çalıştırma, güncellemeleri bulma, depoları karşılaştırma) kullanabilir. Her ajanın bunu eklemenin kendi yolu:

| Ajan | pacwiz'i ekle |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Bunların her biri `pacwiz serve` çalıştırır, bu yüzden pacwiz programı önce kurulmalıdır.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` 38 ajanın ve her birinin MCP ayarlarını Linux, macOS ve Windows'ta nerede tuttuğunu bilir: Claude Code ve Claude Desktop, Codex, Cursor, VS Code (ve içindeki Copilot), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf ve Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio ve daha fazlası (liste, [REA](https://github.com/morluto/rea)'s catalogue)‘a dayanır). Bir ajanın bunun için kendi komutu (`claude mcp add`, `codex mcp add`, `code --add-mcp`) varsa, o kullanılır; aksi takdirde ajanın ayar dosyası, pacwiz için o dosyanın kendi biçiminde bir giriş alır, diğer tüm ayarlar korunur ve eski dosyanın bir kopyası yanına kaydedilir (`FILE.pacwiz-backup`). Yorum içeren bir ayar dosyası olduğu takdirde dokunulmaz, ve pacwiz elle eklemek için girişi yazdırır. `--dry-run` neyin değişeceğini gösterir.

Yazılan komut pacwiz'in mutlak yoludur, çünkü bir dock ya da menüden başlatılan bir uygulama sizin kabuğunuzun `PATH`'ini görmez; `--use-path` bunun yerine düz `pacwiz` yazar, hareket eden bir pacwiz için (örneğin bir sürüm yöneticisi). Elle aynı şeydir:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Daha fazla bağlantı:**
- `pacwiz call TOOL JSON` bir aracı çalıştırır ve sonucu yazdırır.
- `pacwiz bridge` makinenizde bir Claude Managed Agents oturumunun araçlarını çalıştırır.

## R'den

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

remotes veya pak olmadan, temel R bunu yapar:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/` içinde Python, Go, TypeScript, Java, C++, Rust, Ruby ve .NET için istemciler vardır. Her birinin bir kılavuzu vardır, içinde bir başlangıç rehberi ve her çağrı için bir sayfa bulunur: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Güvenlik

Bir model yanılabilir ve okuduğu metin tarafından aldatılabilir. pacwiz kodunun ne yapabileceğini her iki yönde de sınırlar.

- **Kum havuzu.** Modelin yazdığı kod işletim sisteminin kum havuzunda çalışır:
  - macOS'ta Seatbelt, Windows'ta AppContainer ve Linux'ta seccomp ile Landlock (kod izin verilen sitelere ulaşabilir veya çekirdek 5.13'ten eskiyse bubblewrap);
  - sadece kendi laboratuvarına yazabilir;
  - `~/.ssh`, bulut oturumları, tarayıcı profilleri veya `keys.env` okuyamaz;
  - ortamı hiçbir anahtar, token veya şifre taşımaz.
- **Ağ.** `hosts` ayarında siteleri listelemediğiniz sürece kapalıdır.
- **API anahtarları.** Bir siteye izin verdiğiniz anahtar sadece o siteye giden yolda takas edilir ve sadece okuma isteklerine eklenir. Kod bir geçici anahtar görür.
- **Onaylar.** Dosya silen, kimlik bilgilerini okuyan, yeni veya az kullanılan bir paketi kuran veya başka bir MCP sunucusunun araçlarını kullanan adımlar sizin onayınızı bekler. Var olmayan bir paket reddedilir.
- **Dışarıdan gelen metin.** Dosyalar, sayfalar ve araç çıktıları gizli karakterlerden temizlenir ve enjekte edilmiş komutlar için kontrol edilir. Bulunan her şey size gösterilir ve model için işaretlenir.
- **Kayıt.** Her laboratuvarın `decisions.jsonl` izin verilen ve reddedilenleri kaydeder.
- **Kendi kurulumunuzu kontrol etme.** `pacwiz audit` bir açıklık bırakan ayarları ve savunmaların şu ana kadar durdurduklarını listeler.

[THREATS.md](../../THREATS.md) bir AI aracının zarar verebileceği bilinen her yolu ve pacwiz'in bu konuda ne yaptığını açıklar. [SECURITY.md](../../SECURITY.md) bir sorunu nasıl raporlayacağınızı söyler.

## Ayarlar

`pacwiz config` her ayarı ortam değişkeni ve varsayılanıyla listeler. `pacwiz config set KEY VALUE` birini kaydeder.

| Ayar | Ne işe yarar |
|---|---|
| `model` | hangi modelin kullanılacağı |
| `approvals` | `ask` (her adım), `auto` (sadece riskli adımlar), `off` |
| `hosts` | model kodunun ulaşabileceği siteler, örneğin `pypi.org,cran.r-project.org` |
| `keyhosts` | hangi anahtarın hangi siteye gidebileceği (`NAME=host`; `NAME:write=host` yazmasına izin verir) |
| `ctx` | modelin bağlam penceresi, token cinsinden |
| `steps` | bir sorunun alabileceği en fazla tur sayısı (varsayılan 25) |
| `max_tokens` | soru başına token limiti; varsayılan olarak kapalı |

Anahtarlar `keys.env` içinde pacwiz'in klasöründe bulunur, sadece sizin okuyabileceğiniz şekilde.

## Ölçütler ve testler

- [BENCH.md](../../BENCH.md): hız, boyut ve kurulum süreleri, `bench/` içindeki betikler tarafından ölçülür. Gece `bench` iş akışı bunu yeniden oluşturur: her çalıştırma özet sayfasında yeni tabloları gösterir ve bunları `bench` yapıtı olarak saklar.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex ve Hermes aynı modelde aynı soruları yanıtlıyor.
- [bench/redteam](../../bench/redteam): bir veri dosyasında gizlenmiş on iki enjeksiyon saldırısı, gerçek bir model üzerinden çalıştırılır.
- `core/tests/breach.sh` her itme işleminde, Linux, macOS ve Windows'ta çalışır. Bir model aldatıldığında kodun neye ulaşabileceğini kontrol eder: dosyalar, kimlik bilgileri, anahtarlar, ağ.

## Depo

| Klasör | İçerik |
|---|---|
| `core/` | pacwiz programı (Rust) |
| `r/`, `clients/` | R istemcisi ve diğer diller için istemciler |
| `bench/` | benchmarklar |
| `.github/workflows/` | CI: Linux, macOS ve Windows x86 ve ARM üzerinde, FreeBSD, OpenBSD ve NetBSD, dokuz Linux dağıtımı (Wolfi dahil), fuzzing, CodeQL, sanitizers |

Dokümantasyon: https://pacwiz.crimlab.dev

## pacwiz'i Atıf Yapma

GitHub'un "Cite this repository" düğmesini kullanın, bu [CITATION.cff](../../CITATION.cff) okur. pacwiz için atıfı verir ve sonuçlarını kullanırsanız referansları altında benchmarkları listeler.

## Lisans

- **Yazılım** (c) 2026 Vansh Singh Ruhela (rootcoder007) tarafından telif hakkına sahiptir ve [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), seçiminize göre (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`) lisanslanmıştır. Katkılar üç lisansın tümü altında kabul edilir.
- **Kıyaslama sonuçları ve verileri** (`BENCH.md` ve `bench/accuracy/` ile `bench/redteam/` içindeki sorular, veri ve sonuçlar) [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) lisansı altındadır. "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" ifadesiyle atıfta bulunursanız ve benzer şekilde yaptıklarınızı paylaşırsanız yeniden kullanabilirsiniz. [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` dosyaları tam olarak listeler.
