<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · **Bahasa Indonesia** · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Bahasa Indonesia: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 386b294d374bebe5 -->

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

pacwiz menginstal dan memperbarui paket untuk tujuh bahasa, melacak salinan repositori git Anda, dan, jika Anda memberikan model, menjawab pertanyaan riset dengan menjalankan kode dalam sandbox.

Manajer paket ini berfungsi secara mandiri, tanpa AI. Dengan model, Anda juga dapat memintanya dalam kata‑kata biasa: instal paket‑paket ini, apa yang sudah usang, perbarui manajer‑manajer ini.

## Penyebaran repositori, dan apa yang pacwiz lakukan

Agen pengkode menyalin, menggandakan, dan menambahkan worktree secara bebas, sehingga proyek yang sama berakhir di banyak folder dan pada beberapa mesin. Pada mesin tempat pacwiz dikembangkan, `pacwiz repos` ditemukan, pada 2026-12-09:

| | |
|---|---|
| proyek | 49 |
| salinan mereka (klon, folder yang disalin, worktree) | 258 |
| worktree | 151 |
| jumlah salinan terbanyak untuk satu proyek | 60 |
| salinan yang menyimpan commit yang tidak pernah dipush | 104 |
| salinan yang tertinggal dari remote mereka | 128 |
| salinan cadangan, yang tidak memiliki apa pun yang tidak dimiliki salinan utama | 83 |

Pekerjaan yang dilakukan pada salinan yang tertinggal dapat membatalkan, pada saat push, pekerjaan yang sudah ada di GitHub; pekerjaan yang tertinggal di salinan cadangan mudah hilang. pacwiz menjaga hal ini:

- `pacwiz repos` mengelompokkan setiap salinan berdasarkan commit pertamanya, menamai yang utama, dan menyatakan untuk masing‑masing apakah itu terkini, tertinggal, menyimpan commit yang belum dipush atau file yang berubah, atau merupakan cadangan.
- `pacwiz repos check --push` keluar dengan kode 1 pada salinan yang berisiko untuk dipush, dan `pacwiz repos guard` memasang pemeriksaan itu sebagai hook pre‑push; `pacwiz repos check hook` melakukan hal yang sama untuk hook Claude Code, sehingga agen dihentikan sebelum mempush dari salinan yang usang.
- `pacwiz repos sync --apply` memajukan cepat (fast‑forward) salinan utama; `pacwiz repos tidy --apply` memindahkan salinan cadangan ke loteng dan tidak pernah menghapusnya.
- `pacwiz repos --on machine1,machine2` melakukan hal yang sama lintas mesin, melalui ssh.
- Model memiliki ini sebagai alat `repos`, dan memanggilnya sebelum melakukan commit atau push ketika tidak yakin folder mana yang merupakan repositori yang sebenarnya.

## Penggunaan

- **Siapkan proyek dalam beberapa bahasa sekaligus.** `pacwiz add fixest pypi:polars npm:typescript` menginstal setiap paket di tempat yang diharapkan oleh bahasa masing‑masing, beserta dependensinya. Paket yang sudah ada tetapi lebih lama daripada rilis terbarunya (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) akan diperbarui, dan pacwiz memberi tahu, alih‑alih mempertahankan salinan lama karena sesuatu sudah terinstal. Dependensi mereka yang memiliki rilis lebih baru (R dan Python) juga dicantumkan dan ditawarkan; `pacwiz add --deps` memperbaruinya tanpa konfirmasi.
- **Jaga seluruh mesin tetap mutakhir.** `pacwiz up` menanyakan kepada 24 pengelola paket yang diketahui apa yang kedaluwarsa (Homebrew, apt, apk, npm, uv, cargo, R, winget, dan Scoop di antaranya), serta memeriksa klon git dan instalasi GitHub yang tidak dilacak oleh pengelola mana pun. `pacwiz up --apply` memperbaruinya.
- **Hentikan kerja pada salinan repositori yang salah.** Dengan proyek yang sama diklon di beberapa tempat, `pacwiz repos` menunjukkan salinan mana yang terbaru dan mana yang tertinggal atau menyimpan pekerjaan yang belum dipush. `pacwiz repos guard` menambahkan pemeriksaan yang menghentikan push dari salinan usang. `pacwiz repos --on machine1,machine2` membandingkan salinan pada beberapa mesin melalui ssh dan menyatakan mesin mana yang memiliki yang terbaru.
- **Periksa klaim statistik dengan kode nyata.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` memiliki model yang menjalankan keduanya dan menjawab dengan angka serta kode yang menghasilkan mereka. Setiap langkah dipertahankan, dan `pacwiz replay` menjalankannya lagi setelah pembaruan paket untuk menunjukkan apa yang berubah.
- **Berikan peninjau lingkungan, bukan hanya jawabannya.** `pacwiz export LAB` menuliskan apa yang dimuat pada setiap langkah pertanyaan, pada versi yang tepat (`renv.lock`, `requirements.txt`, `package.json`), langkah‑langkah itu sendiri, `run.sh`, dan sebuah Dockerfile, sehingga hasilnya dapat dibangun kembali dan dijalankan ulang tanpa pacwiz.
- **Analisis berkas data tanpa menyerahkan mesin Anda ke model.** `pacwiz aye --data survey.csv "..."` menjalankan kode model dalam sandbox: hanya menulis ke labnya, tidak dapat membaca kredensial Anda, dan tidak mengakses situs web yang tidak Anda izinkan.
- **Periksa nama sebelum dipublikasikan.** `pacwiz name mylib` menanyakan 33 registri dan distribusi sekaligus (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub, dan lainnya) dan memberi tahu di mana nama sudah dipakai dan di mana tersedia. Registri yang tidak merespons dilaporkan demikian, tidak pernah sebagai tersedia.
- **Baca basis data apa pun.** `pacwiz db TARGET` mencantumkan, menjelaskan, dan mengkueri SQLite, PostgreSQL, MySQL dan MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, berkas Parquet/CSV/JSON, dan ArcticDB, masing‑masing melalui driver sendiri, hanya baca, dalam sandbox; model mendapatkan hal yang sama seperti alat db. DuckDB berfungsi sebagai pengganti PostgreSQL dan MySQL bila driver mereka tidak dapat diinstal.
- **Gunakan dari editor Anda.** `pacwiz editor install nvim` menambahkan :Pacwiz (tanya, dengan pilihan), :PacwizRun (buffer dalam laboratorium sandbox) dan laporan ke Neovim; `pacwiz editor install obsidian VAULT` memungkinkan catatan Obsidian menanyakan pacwiz dan menjalankan blok kode, dengan jawaban disimpan di catatan.
- **Perbaiki kerentanan yang diketahui sebelum Anda merilis.** `pacwiz vulns` memeriksa setiap dependensi (Rust, npm, R, Python, Ruby, .NET, Go) terhadap OSV.dev: apa yang dikunci oleh lockfile, di folder dan semua subfolder (Cargo.lock, package‑lock.json, file requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), bukan apa yang kebetulan terinstal di mesin ini. OSV.dev mengumpulkan advisori GitHub, CVE dari NVD, dan basis data masing‑masing ekosistem; setiap temuan disertai CVE, tingkat keparahan, CWE, apakah memungkinkan penyerang menjalankan kode (RCE), dan versi yang memperbaikinya. `pacwiz vulns --fix` menginstal versi‑versi tersebut dengan alat proyek sendiri (ke lingkungan proyek, bukan sistem Anda) dan memeriksa lagi sampai tidak ada yang tersisa. Ia keluar dengan kode non‑zero selama masih ada yang tersisa, sehingga CI dapat menggunakannya sebagai gate; model memiliki alat vulns ini. `pacwiz vulns --code` membaca kode Anda sendiri, dengan aturan keamanan Semgrep untuk sembilan bahasa dan aturan pacwiz untuk kode R, Python, dan Go yang membungkus pustaka kripto C (panjang kunci dan buffer yang tidak diperiksa, cacat yang ditemukan di rmorie); Semgrep membaca kode tanpa mengeksekusinya, dan pacwiz menginstalnya ke foldernya sendiri dari daftar yang terkunci hash. “Known” berarti dipublikasikan: cacat yang belum dilaporkan tidak ada di basis data mana pun.
- **Tinjau paket R seperti reviewer rOpenSci dan CRAN.** `pacwiz review` menjalankan goodpractice (R CMD check, cakupan tes baris demi baris, kompleksitas, linters lintr, ejaan, dan sarannya) dan, untuk paket yang berada di bawah standar perangkat lunak statistik rOpenSci (tag `@srrstats`), memeriksa srr bahwa setiap standar dipenuhi. Alat‑alat dan dependensi paket dimasukkan ke dalam perpustakaan pacwiz sendiri, versi terkini, tidak pernah ke milik Anda. Ia keluar dengan kode non‑zero selama ada yang harus diperbaiki, sehingga CI dapat menggunakannya sebagai gate. Tes dan contoh paket itu sendiri dijalankan, seperti Anda: ini untuk paket Anda sendiri, jadi bukan alat yang dapat dipanggil model.
- **Periksa lisensi yang Anda gunakan.** `pacwiz license` membaca lisensi setiap dependensi (Rust, npm, R, Python), menyatakan mana yang cocok dengan lisensi Anda, mana yang akan menarik seluruh program ke bawah GPL, mana yang konflik, dan lisensi mana yang dapat Anda gunakan; `pacwiz license Apache-2.0 in GPL-2.0-only` menjawab satu pertanyaan. Ia keluar dengan kode non‑zero pada konflik, sehingga CI dapat menggunakannya sebagai gate. Ia membaca nama lisensi, bukan teksnya: ia menemukan pertanyaan, bukan nasihat hukum.
- **Berikan agen lain alat yang sama, dengan aman.** `pacwiz serve` menawarkan alat pacwiz kepada Claude Code, Codex, Cursor, dan klien MCP mana pun, dengan sandbox yang sama dan pemeriksaan yang sama pada teks dari luar. Sebaliknya, `pacwiz mcp add rea` memberikan model pacwiz [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, dan `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; server MCP mana pun dapat ditambahkan dengan cara yang sama.

## Persyaratan

| | |
|---|---|
| **Sistem** | Linux (x86_64, aarch64; glibc atau musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): siap pakai. FreeBSD, OpenBSD, dan NetBSD: dibangun dari sumber oleh installer (CI membangun dan menguji ketiganya). |
| **Sandbox** | Tidak ada yang perlu diinstal di macOS (Seatbelt), Windows (AppContainer) atau Linux 5.13 ke atas (Landlock dan seccomp). Di Linux, bubblewrap juga diperlukan jika kode model harus mencapai situs dalam pengaturan `hosts` Anda, atau jika kernel Anda lebih lama. Di Windows, mengakses situs yang diizinkan memerlukan pengecualian loopback satu kali, yang memerlukan administrator. |
| **Model** (hanya untuk pertanyaan) | Ollama, di mesin Anda atau mesin lain; atau kunci API untuk Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo open-weight Amazon) atau OpenRouter; atau Claude Code. Pengelola paket, `repos`, `name`, `license`, `vulns` dan `db` tidak memerlukan apa pun. |
| **Bahasa** (hanya yang Anda gunakan) | R 4.1+; Python 3.9+ (uv membuat instalasi lebih cepat); Node.js 22.6+ (TypeScript berjalan secara native sejak 22.6); Go; Rust; Java (sebuah JDK, untuk agen proxy); Ruby. `git` untuk `pacwiz repos`, `ssh` untuk `--on`. |
| **Klien** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, masing‑masing dengan program pacwiz pada `PATH`. |
| **Membangun dari sumber** | Rust 1.88+ (`cargo`), dan `git` atau alat unduhan. |

`pacwiz doctor` mengatakan apa yang ditemukan pada mesin Anda.

## Instal

macOS dan Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Tidak ada curl? Sama dengan wget (busybox juga berfungsi), dan penginstal kemudian mengunduh dengan wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Dari `cmd`, atau di mana skrip mungkin tidak dapat dijalankan dari pipe (`curl.exe` hadir dengan Windows 10 dan yang lebih baru):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Secara manual, tanpa alat unduhan sama sekali:** ambil file untuk sistem Anda dari [build terbaru](https://github.com/rootcoder007/pacwiz/releases/tag/dev) di peramban (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe`, dan seterusnya), dengan `.sha256`‑nya, periksa (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` di macOS, `Get-FileHash` di Windows), jadikan dapat dieksekusi (`chmod +x`) dan letakkan di `PATH` Anda sebagai `pacwiz`. Setiap file juga memiliki bundel Sigstore (`.sigstore.json`) untuk `cosign verify-blob`.

**Dari sumber** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux dan Omarchy: sebuah PKGBUILD ada di [packaging/community/aur](../../packaging/community/aur). CI membangunnya, menginstalnya, dan menjalankannya pada setiap perubahan.

**Apa yang dilakukan penginstal.** Setiap penginstal mengunduh build untuk sistem Anda dan memeriksa SHA‑256‑nya sebelum menginstalnya:
- macOS dan Linux: ke `~/.local/bin`;
- Windows: ke `%LOCALAPPDATA%\pacwiz\bin`, yang kemudian ditambahkan ke PATH Anda.

Belum ada rilis, jadi mereka mengambil build terbaru dari cabang utama.

**Sandbox tidak memerlukan apa pun yang diinstal** pada macOS, Windows, atau Linux 5.13 ke atas. Di Linux, pacwiz menggunakan Landlock dan seccomp bawaan kernel. Instal bubblewrap juga (`apt install bubblewrap`, `dnf install bubblewrap` atau `pacman -S bubblewrap`) jika kode model harus menjangkau situs dalam pengaturan `hosts` Anda, atau jika kernel Anda lebih lama.

**Untuk memeriksa apa yang dapat pacwiz gunakan pada mesin Anda,** jalankan `pacwiz doctor`.

**Untuk meng‑uninstall,** hapus binary, dan foldernya jika Anda juga ingin laboratorium dan pengaturan Anda dihapus:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## After the first release

Nothing is published yet. Each release will go to these, from the release workflows in this repository (`release.yml`, `publish.yml`, which dry-run every channel before then):

| where | what | how you will install |
|---|---|---|
| GitHub Releases | the program for every system, with SHA-256, Sigstore signatures, SBOM and SLSA provenance | the installers above |
| Homebrew | the program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | the program and the Rust client | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | the Python client | `pip install pacwiz` |
| npm | the TypeScript client | `npm install pacwiz` |
| Go | the Go client (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | the Java client | `io.github.rootcoder007:pacwiz` |
| RubyGems | the Ruby client | `gem install pacwiz` |
| NuGet | the .NET client | `dotnet add package Pacwiz` |
| r-universe, then CRAN | the R client | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | a Wolfi image | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | the repository on build.opensuse.org |
| Scoop, winget | Windows (the manifests are made by `publish.yml` and sent at release) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (the package is being prepared, as noqtis's is, for the T2 mirrors on crimlab.dev and noqtis.dev) | `t2 install pacwiz` |

## Manajer paket (tanpa model diperlukan)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** menjalankan perintah pembaruan milik manajer paket, satu per satu. Manajer yang memerlukan root dicetak untuk Anda jalankan, tidak pernah dijalankan oleh pacwiz.

**`pacwiz repos`** membaca cabang, worktree, stash, serta file yang staged, berubah, dan tidak terlacak pada setiap salinan. Ia tidak pernah melakukan fetch kecuali Anda memintanya (`pacwiz repos sync --apply`).

### Sama, dengan model

Model juga memiliki alat manajer paket: `find` (mencari di registri), `install`, `updates` (apa yang kedaluwarsa), `update` dan `repos`. Tanyakan dengan kata‑kata biasa:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Ke mana instalasi ditempatkan.** Tanpa `--here`, model menginstal ke laboratorium pertanyaan, dan perpustakaan Anda tetap seperti semula. Dengan `--here`, ia menginstal ke lokasi paket biasanya berada, seperti yang dilakukan `pacwiz add`.
- **Apa yang memerlukan persetujuan Anda.** Ia menerapkan pembaruan hanya dengan `--allow-update`, atau setelah Anda menjawab ya ketika diminta. Paket yang tidak ada akan ditolak, dan paket baru atau yang jarang digunakan memerlukan persetujuan Anda.

## Research questions (needs a model)

Jalankan `pacwiz setup` sekali. Ia mencari apa yang sudah Anda miliki dan memungkinkan Anda memilih:

- **Ollama di mesin Anda.** Gratis dan pribadi: instal [Ollama](https://ollama.com), lalu `ollama pull qwen3.5:4b`.
- **Ollama di mesin lain,** seperti server yang Anda capai lewat SSH atau Tailscale: atur `OLLAMA_HOST` ke sana (`OLLAMA_HOST=myserver:11434`), atau alihkan port dengan `ssh -N -L 11434:localhost:11434 myserver` dan gunakan seolah‑olah itu lokal.
- **Model cloud Ollama** (`ollama-cloud:NAME`).
- **Kunci API** untuk Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, secara default Ergo 1.0 dengan bobot terbuka Amazon sebagai `global.amazon.ergo-1.0`, dengan `AWS_BEARER_TOKEN_BEDROCK` dan `AWS_REGION`) atau OpenRouter, atau server apa pun yang kompatibel dengan OpenAI. Bobot terbuka Ergo (`Amazon-FMR/Ergo` di Hugging Face) yang disajikan oleh vLLM atau SGLang berfungsi melalui jalur yang kompatibel dengan OpenAI. Beri nama model sesuai penyedia, seperti `gemini:MODEL` untuk salah satu model terbaru Google.
- **Claude Code**, jika sudah terpasang.

Jika Anda menggunakan Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI, atau Antigravity, `pacwiz import` akan membawa:

- catatan mereka tentang Anda;
- server MCP mereka, termasuk server yang disimpan untuk satu proyek, yang kemudian hanya berjalan di dalam proyek tersebut;
- kunci API mereka;
- model mereka.

pacwiz menawarkan ini pada kali pertama Anda membukanya, dan menyebutkan apa pun yang baru kemudian.

Kemudian tanyakan:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Apa yang dihasilkan oleh sebuah pertanyaan.** Setiap pertanyaan dijalankan dalam sebuah lab: sebuah folder dengan perpustakaan paketnya sendiri. Ia menyimpan kode, output, setiap langkah, dan setiap keputusan yang dibuat tentangnya.

**Perintah untuk lab:**
- `pacwiz labs` menampilkannya.
- `pacwiz replay LAB` menjalankan kembali sebuah lab dan melaporkan apa yang berubah.

**Opsi:**
- `--allow-install` memungkinkan model menginstal paket ke dalam lab.
- `--here` menggunakan R atau Python Anda sendiri, folder saat ini, dan perpustakaan biasa Anda.

**Di layar interaktif,** model dapat memulai pembantu (subtugas) yang berjalan bersamaan, dan Anda dapat mengirim pertanyaan ke latar belakang dengan `/bg`. `/agents` menampilkan semua yang sedang berjalan; tombol panah dan Enter membuka satu.

**Pertanyaan panjang.** Ketika sebuah pertanyaan memiliki banyak langkah, pacwiz menjaga percakapan di dalam jendela konteks model, seperti yang dilakukan Hermes dan Claude Code. Pada 75 % jendela, ia memotong output alat lama, lalu merangkum bagian tengah percakapan jika diperlukan. Pertanyaan Anda dan langkah terbaru selalu dipertahankan.

## Dari agen lain

pacwiz juga merupakan server MCP, sehingga agen lain dapat menggunakan alatnya (mencari paket, membaca dokumentasi, menjalankan kode di laboratorium sandbox, menemukan pembaruan, membandingkan repositori). Cara masing‑masing agen menambahkannya:

| Agen | Tambahkan pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Setiap yang ini menjalankan `pacwiz serve`, sehingga program pacwiz harus dipasang terlebih dahulu.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` mengetahui 38 agen dan di mana masing‑masing menyimpan pengaturan MCP‑nya, pada Linux, macOS, dan Windows: Claude Code dan Claude Desktop, Codex, Cursor, VS Code (dan Copilot di dalamnya), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf dan Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio dan lebih banyak lagi (daftar mengikuti katalog [REA](https://github.com/morluto/rea)). Jika sebuah agen memiliki perintahnya sendiri untuk ini (`claude mcp add`, `codex mcp add`, `code --add-mcp`), perintah itu digunakan; jika tidak, file pengaturan agen mendapatkan satu entri untuk pacwiz dalam format file tersebut, dengan semua pengaturan lain tetap dan salinan file lama disimpan di sampingnya (`FILE.pacwiz-backup`). File pengaturan yang berisi komentar dibiarkan apa adanya, dan pacwiz mencetak entri yang harus ditambahkan secara manual. `--dry-run` menunjukkan apa yang akan berubah.

Perintah yang ditulis adalah jalur absolut pacwiz, karena aplikasi yang diluncurkan dari dock atau menu tidak melihat `PATH` shell Anda; `--use-path` menulis `pacwiz` biasa sebagai gantinya, untuk pacwiz yang berpindah (misalnya manajer versi). Secara manual itu hal yang sama:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Koneksi lainnya:**
- `pacwiz call TOOL JSON` menjalankan satu alat dan mencetak hasilnya.
- `pacwiz bridge` menjalankan alat‑alat dari sesi Claude Managed Agents di mesin Anda.

## Dari R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Tanpa remotes atau pak, base R melakukannya:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Ada klien untuk Python, Go, TypeScript, Java, C++, Rust, Ruby, dan .NET di `clients/`. Masing‑masing memiliki manual, dengan panduan memulai dan halaman untuk setiap panggilan: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Keamanan

Sebuah model dapat salah, dan dapat tertipu oleh teks yang dibacanya. pacwiz membatasi apa yang dapat dilakukan kodenya dalam kedua kasus.

- **The sandbox.** Kode yang ditulis model dijalankan di sandbox sistem operasi:
  - Seatbelt pada macOS, AppContainer pada Windows, dan pada Linux Landlock dengan seccomp (bubblewrap ketika kode dapat mencapai situs yang diizinkan, atau kernel lebih lama dari 5.13);
  - hanya dapat menulis ke labnya;
  - tidak dapat membaca `~/.ssh`, login cloud, profil peramban, atau `keys.env`;
  - lingkungannya tidak membawa kunci, token, atau kata sandi.
- **The network.** Nonaktif kecuali Anda mencantumkan situs dalam pengaturan `hosts`.
- **API keys.** Kunci yang Anda izinkan untuk sebuah situs hanya disisipkan pada perjalanan ke situs tersebut, dan hanya pada permintaan yang membaca. Kode melihat placeholder.
- **Approvals.** Langkah yang menghapus file, membaca kredensial, menginstal paket baru atau jarang digunakan, atau menggunakan alat server MCP lain menunggu persetujuan Anda. Paket yang tidak ada akan ditolak.
- **Text from outside.** File, halaman, dan output alat dibersihkan dari karakter tersembunyi dan diperiksa untuk perintah yang disuntikkan. Apa pun yang ditemukan ditampilkan kepada Anda dan ditandai untuk model.
- **The record.** `decisions.jsonl` masing‑masing lab mencatat apa yang diizinkan dan ditolak.
- **Checking your own setup.** `pacwiz audit` mencantumkan setiap pengaturan yang meninggalkan celah, dan apa yang telah dihentikan oleh pertahanan sejauh ini.

[THREATS.md](../../THREATS.md) menjelaskan setiap cara yang diketahui di mana alat AI dapat menyebabkan bahaya dan apa yang dilakukan pacwiz. [SECURITY.md](../../SECURITY.md) menjelaskan cara melaporkan masalah.

## Pengaturan

`pacwiz config` mencantumkan setiap pengaturan dengan variabel lingkungan dan nilai defaultnya. `pacwiz config set KEY VALUE` menyimpan satu.

| Pengaturan | Apa fungsinya |
|---|---|
| `model` | model mana yang akan digunakan |
| `approvals` | `ask` (setiap langkah), `auto` (hanya langkah berisiko), `off` |
| `hosts` | situs yang dapat dijangkau kode model, seperti `pypi.org,cran.r-project.org` |
| `keyhosts` | kunci mana yang dapat menuju situs mana (`NAME=host`; `NAME:write=host` memungkinkan menulis) |
| `ctx` | jendela konteks model, dalam token |
| `steps` | jumlah giliran maksimum yang dapat diambil sebuah pertanyaan (25 secara default) |
| `max_tokens` | batas token per pertanyaan; nonaktif secara default |

Kunci berada di `keys.env` dalam folder pacwiz, hanya dapat dibaca oleh Anda.

## Tolok Ukur dan Pengujian

- [BENCH.md](../../BENCH.md): kecepatan, ukuran, dan waktu instalasi, diukur oleh skrip di `bench/`. Alur kerja malam `bench` menghasilkan kembali: setiap run menampilkan tabel baru di halaman ringkasannya dan menyimpannya sebagai artefak `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex, dan Hermes menjawab pertanyaan yang sama pada model yang sama.
- [bench/redteam](../../bench/redteam): dua belas serangan injeksi tersembunyi dalam file data, dijalankan melalui model nyata.
- `core/tests/breach.sh` dijalankan pada setiap push, di Linux, macOS, dan Windows. Ini memeriksa apa yang dapat dijangkau kode jika model tertipu: file, kredensial, kunci, jaringan.

## Repositori

| Folder | Isi |
|---|---|
| `core/` | program pacwiz (Rust) |
| `r/`, `clients/` | klien R dan klien untuk bahasa lain |
| `bench/` | benchmark |
| `.github/workflows/` | CI: Linux, macOS, dan Windows pada x86 dan ARM, FreeBSD, OpenBSD, dan NetBSD, sembilan distribusi Linux (termasuk Wolfi), fuzzing, CodeQL, sanitizers |

Dokumentasi: https://pacwiz.crimlab.dev

## Mengutip pacwiz

Gunakan tombol “Cite this repository” di GitHub, yang membaca [CITATION.cff](../../CITATION.cff). Itu memberikan sitasi untuk pacwiz, dan mencantumkan benchmark di bawah referensinya jika Anda menggunakan hasil mereka.

## Lisensi

- **Perangkat lunak** dilindungi hak cipta (c) 2026 Vansh Singh Ruhela (rootcoder007) dan dilisensikan di bawah salah satu dari [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) atau the [MIT License](../../LICENSE-MIT), sesuai pilihan Anda (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Kontribusi diterima di bawah ketiganya.
- **Hasil benchmark dan data** (`BENCH.md` dan pertanyaan, data, serta hasil di `bench/accuracy/` dan `bench/redteam/`) dilisensikan di bawah [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Anda dapat menggunakannya kembali jika memberi kredit "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" dan membagikan apa yang Anda buat darinya dengan cara yang sama. Lihat [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` mencantumkan file secara tepat.
