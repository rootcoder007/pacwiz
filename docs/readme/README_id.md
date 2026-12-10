<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · **Bahasa Indonesia** · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Bahasa Indonesia: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source ac4a06f0f14ae567 -->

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

pacwiz menginstal dan memperbarui paket untuk tujuh bahasa, melacak salinan repositori git Anda, dan, jika Anda memberikan model, menjawab pertanyaan penelitian dengan menjalankan kode dalam sandbox.

Manajer paket ini berfungsi sendiri, tanpa AI. Dengan model, Anda juga dapat memintanya dengan kata‑kata biasa: instal paket‑paket ini, apa yang sudah kedaluwarsa, perbarui manajer‑manajer ini.

## Repository sprawl, and what pacwiz does about it

Coding agents clone, copy and add worktrees freely, and the same project ends up in many folders and on several machines. On the machine pacwiz is developed on, `pacwiz repos` found, on 2026-12-09:

| | |
|---|---|
| projects | 49 |
| copies of them (clones, copied folders, worktrees) | 258 |
| worktrees | 151 |
| the most copies of one project | 60 |
| copies holding commits that were never pushed | 104 |
| copies behind their remote | 128 |
| spare copies, with nothing the main one lacks | 83 |

Work done in a copy that is behind can undo, on push, work already on GitHub; work left in a spare copy is easy to lose. pacwiz keeps this in hand:

- `pacwiz repos` groups every copy by its first commit, names the main one, and says for each whether it is current, behind, holds unpushed commits or changed files, or is spare.
- `pacwiz repos check --push` exits 1 in a copy it is risky to push from, and `pacwiz repos guard` installs that check as a pre-push hook; `pacwiz repos check hook` is the same for a Claude Code hook, so an agent is stopped before it pushes from a stale copy.
- `pacwiz repos sync --apply` fast-forwards main copies; `pacwiz repos tidy --apply` moves spare copies to an attic and never deletes.
- `pacwiz repos --on machine1,machine2` does the same across machines, over ssh.
- The model has it as the `repos` tool, and calls it before committing or pushing when unsure which folder is the real repository.

## Penggunaan

- **Siapkan proyek dalam beberapa bahasa sekaligus.** `pacwiz add fixest pypi:polars npm:typescript` menginstal setiap paket di tempat yang diharapkan bahasa masing‑masing, beserta dependensinya. Paket yang sudah ada tetapi versi lebih lama dari rilis terbarunya (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) akan diperbarui, dan pacwiz memberi tahu, alih‑alih mempertahankan salinan lama karena sesuatu sudah terinstal. Dependensi mereka yang memiliki rilis lebih baru (R dan Python) juga ditampilkan dan ditawarkan; `pacwiz add --deps` memperbaruinya tanpa konfirmasi.  
- **Jaga seluruh mesin tetap mutakhir.** `pacwiz up` menanyakan kepada 24 manajer paket yang diketahui apa yang kedaluwarsa (Homebrew, apt, apk, npm, uv, cargo, R, winget, dan Scoop di antaranya), serta memeriksa klon git dan instalasi GitHub yang tidak dipantau oleh manajer mana pun. `pacwiz up --apply` memperbaruinya.  
- **Berhenti bekerja pada salinan repositori yang salah.** Dengan proyek yang sama diklon di beberapa tempat, `pacwiz repos` menunjukkan salinan mana yang terkini dan mana yang tertinggal atau menyimpan pekerjaan yang belum dipush. `pacwiz repos guard` menambahkan pemeriksaan yang menghentikan push dari salinan usang. `pacwiz repos --on machine1,machine2` membandingkan salinan pada beberapa mesin via ssh dan menyatakan mesin mana yang paling baru.  
- **Periksa klaim statistik dengan kode nyata.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` memiliki model yang menjalankan keduanya dan menjawab dengan angka serta kode yang menghasilkan angka tersebut. Setiap langkah disimpan, dan `pacwiz replay` menjalankannya kembali setelah pembaruan paket untuk menunjukkan apa yang berubah.  
- **Berikan peninjau lingkungan, bukan hanya jawabannya.** `pacwiz export LAB` menuliskan apa yang dimuat pada setiap langkah pertanyaan, dengan versi tepat (`renv.lock`, `requirements.txt`, `package.json`), langkah‑langkah itu sendiri, `run.sh`, dan sebuah Dockerfile, sehingga hasilnya dapat dibangun ulang dan dijalankan kembali tanpa pacwiz.  
- **Analisis berkas data tanpa menyerahkan mesin Anda ke model.** `pacwiz aye --data survey.csv "..."` menjalankan kode model dalam sandbox: hanya menulis ke labnya, tidak dapat membaca kredensial Anda, dan tidak mengakses situs web yang tidak Anda izinkan.  
- **Periksa nama sebelum dipublikasikan.** `pacwiz name mylib` menanyakan 33 registri dan distribusi sekaligus (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub, dan lainnya) dan memberi tahu di mana nama sudah dipakai dan di mana tersedia. Registri yang tidak merespons dilaporkan sebagai tidak merespons, bukan sebagai tersedia.  
- **Baca basis data apa pun.** `pacwiz db TARGET` mencantumkan, menjelaskan, dan menanyakan SQLite, PostgreSQL, MySQL dan MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, berkas Parquet/CSV/JSON, dan ArcticDB, masing‑masing melalui driver sendiri, hanya baca, dalam sandbox; model mendapatkan hasil yang sama seperti alat db. DuckDB berfungsi sebagai pengganti PostgreSQL dan MySQL bila drivernya tidak dapat diinstal.  
- **Gunakan dari editor Anda.** `pacwiz editor install nvim` menambahkan :Pacwiz (tanya, dengan pilihan), :PacwizRun (buffer dalam laboratorium sandbox) dan laporan ke Neovim; `pacwiz editor install obsidian VAULT` memungkinkan catatan Obsidian menanyakan pacwiz dan menjalankan blok kode, dengan jawaban disimpan di catatan.  
- **Perbaiki kerentanan yang diketahui sebelum dirilis.** `pacwiz vulns` memeriksa setiap dependensi (Rust, npm, R, Python, Ruby, .NET, Go) terhadap OSV.dev: apa yang dikunci oleh lockfile, di folder dan semua sub‑foldernya (Cargo.lock, package‑lock.json, file requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), bukan apa yang terinstal di mesin ini. OSV.dev mengumpulkan advisories GitHub, CVE NVD, dan basis data masing‑masing ekosistem; setiap temuan menyertakan CVE, tingkat keparahan, CWE, apakah memungkinkan penyerang menjalankan kode (RCE), dan versi yang memperbaikinya. `pacwiz vulns --fix` menginstal versi‑versi tersebut dengan alat proyek sendiri (ke dalam lingkungan proyek, bukan sistem Anda) dan memeriksa kembali sampai tidak ada yang tersisa. Ia keluar dengan kode non‑zero selama masih ada yang tersisa, sehingga CI dapat menggunakannya sebagai gate; model memiliki alat vulns ini. `pacwiz vulns --code` membaca kode Anda sendiri, dengan aturan keamanan Semgrep untuk sembilan bahasa dan aturan pacwiz untuk kode R, Python, dan Go yang membungkus pustaka kripto C (panjang kunci dan buffer yang tidak diperiksa, celah yang ditemukan di rmorie); Semgrep membaca kode tanpa mengeksekusinya, dan pacwiz menginstalnya ke foldernya sendiri dari daftar yang dikunci hash. “Known” berarti sudah dipublikasikan: celah yang belum dilaporkan tidak ada di basis data manapun.  
- **Tinjau paket R seperti reviewer rOpenSci dan CRAN.** `pacwiz review` menjalankan goodpractice (R CMD check, cakupan tes baris demi baris, kompleksitas, linters lintr, ejaan, dan sarannya) dan, untuk paket yang berada di bawah standar perangkat lunak statistik rOpenSci (tag `@srrstats`), srr memeriksa bahwa setiap standar dipenuhi. Alat‑alat dan dependensi paket dimasukkan ke dalam perpustakaan pacwiz sendiri, versi terkini, tidak pernah ke milik Anda. Ia keluar dengan kode non‑zero selama ada yang harus diperbaiki, sehingga CI dapat menggunakannya sebagai gate. Tes dan contoh paket sendiri dijalankan, seperti Anda: ini untuk paket Anda sendiri, jadi bukan alat yang dapat dipanggil model.  
- **Periksa lisensi yang Anda gunakan.** `pacwiz license` membaca lisensi setiap dependensi (Rust, npm, R, Python), menyatakan mana yang cocok dengan lisensi Anda, mana yang akan menarik seluruh program ke GPL, mana yang konflik, dan lisensi mana yang dapat Anda ambil; `pacwiz license Apache-2.0 in GPL-2.0-only` menjawab satu pertanyaan. Ia keluar dengan kode non‑zero pada konflik, sehingga CI dapat menggunakannya sebagai gate. Ia membaca nama lisensi, bukan teksnya: ia menemukan pertanyaan, bukan nasihat hukum.  
- **Berikan agen lain alat yang sama, dengan aman.** `pacwiz serve` menawarkan alat pacwiz kepada Claude Code, Codex, Cursor, dan klien MCP mana pun, dengan sandbox yang sama dan pemeriksaan yang sama pada teks dari luar. Sebaliknya, `pacwiz mcp add rea` memberikan model pacwiz [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, dan `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; server MCP mana pun dapat ditambahkan dengan cara yang sama.

## Requirements

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc atau musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): siap pakai. FreeBSD, OpenBSD, dan NetBSD: dibangun dari sumber oleh installer (CI membangun dan menguji ketiganya). |
| **Sandbox** | Tidak ada yang perlu diinstal di macOS (Seatbelt), Windows (AppContainer) atau Linux 6.2 ke atas (Landlock dan seccomp). Di Linux, pacwiz menggunakan bubblewrap bila sudah terpasang, dan membutuhkannya agar kode model dapat mengakses situs dalam pengaturan `hosts` Anda atau pada kernel yang lebih lama. Tanpa sandbox yang berfungsi, kode model tidak berjalan (`PACWIZ_SANDBOX=off` menjalankannya tanpa sandbox). Di Windows, mengakses situs yang diizinkan memerlukan pengecualian loopback satu kali, yang memerlukan administrator. |
| **A model** (only for questions) | Ollama, di mesin Anda atau mesin lain; atau kunci API untuk Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo open-weight Amazon) atau OpenRouter; atau Claude Code. Pengelola paket, `repos`, `name`, `license`, `vulns` dan `db` tidak memerlukan apa pun. |
| **Languages** (only those you use) | R 4.1+; Python 3.9+ (uv membuat instalasi lebih cepat); Node.js 22.6+ (TypeScript berjalan secara native sejak 22.6); Go; Rust; Java (sebuah JDK, untuk agen proxy); Ruby. `git` untuk `pacwiz repos`, `ssh` untuk `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, masing‑masing dengan program pacwiz pada `PATH`. |
| **Building from source** | Rust 1.88+ (`cargo`), dan `git` atau alat unduhan. |

`pacwiz doctor` mengatakan apa yang ditemukan di mesin Anda.

## Instal

macOS dan Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Tidak ada curl? Hal yang sama dengan wget (busybox juga berfungsi), dan penginstal kemudian mengunduh dengan wget:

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

**Secara manual, tanpa alat unduhan sama sekali:** ambil file untuk sistem Anda dari [build terbaru](https://github.com/rootcoder007/pacwiz/releases/tag/dev) di peramban (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe`, dll), dengan `.sha256`-nya, periksa (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` di macOS, `Get-FileHash` di Windows), jadikan dapat dieksekusi (`chmod +x`) dan letakkan di `PATH` Anda sebagai `pacwiz`. Setiap file juga memiliki bundel Sigstore (`.sigstore.json`) untuk `cosign verify-blob`.

**Dari sumber** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux dan Omarchy: sebuah PKGBUILD ada di [packaging/community/aur](../../packaging/community/aur). CI membangunnya, menginstalnya, dan menjalankannya pada setiap perubahan.

**Apa yang dilakukan penginstal.** Setiap penginstal mengunduh build untuk sistem Anda dan memeriksa SHA-256-nya sebelum menginstalnya, serta tanda tangan Sigstore‑nya juga ketika [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) terpasang (`PACWIZ_REQUIRE_SIGNATURE=1` membuat tanda tangan menjadi wajib):
- macOS dan Linux: ke `~/.local/bin`;
- Windows: ke `%LOCALAPPDATA%\pacwiz\bin`, yang ditambahkan ke PATH Anda.

Belum ada rilis, jadi mereka mengambil build terbaru dari cabang utama.

**Sandbox tidak memerlukan apa pun yang diinstal** pada macOS, Windows, atau Linux 6.2 ke atas, di mana pacwiz menggunakan Landlock dan seccomp milik kernel. Instal bubblewrap juga (`apt install bubblewrap`, `dnf install bubblewrap` atau `pacman -S bubblewrap`): pacwiz lebih menyukainya di Linux, itu memungkinkan kode model mengakses situs dalam pengaturan `hosts` Anda, dan diperlukan pada kernel yang lebih lama. Tanpa sandbox yang berfungsi, kode model tidak akan berjalan.

**Untuk memeriksa apa yang dapat pacwiz gunakan pada mesin Anda,** jalankan `pacwiz doctor`.

**Untuk mencopot pemasangan,** hapus binary, dan foldernya jika Anda juga ingin laboratorium dan pengaturan Anda dihapus:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Setelah rilis pertama

Belum ada yang dipublikasikan. Setiap rilis akan tersedia di tempat-tempat berikut, melalui alur kerja rilis di repositori ini (`release.yml`, `publish.yml`, yang melakukan dry‑run pada setiap saluran terlebih dahulu):

| di mana | apa | cara menginstal |
|---|---|---|
| GitHub Releases | program untuk setiap sistem, dengan SHA‑256, tanda tangan Sigstore, SBOM, dan provenance SLSA | installer di atas |
| Homebrew | program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | program dan klien Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | klien Python | `pip install pacwiz` |
| npm | klien TypeScript | `npm install pacwiz` |
| Go | klien Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | klien Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | klien Ruby | `gem install pacwiz` |
| NuGet | klien .NET | `dotnet add package Pacwiz` |
| r‑universe, then CRAN | klien R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | gambar Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | repositori di build.opensuse.org |
| Scoop, winget | Windows (manifest dibuat oleh `publish.yml` dan dikirim saat rilis) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (paket sedang dipersiapkan, seperti paket noqtis, untuk mirror T2 di crimlab.dev dan noqtis.dev) | `t2 install pacwiz` |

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

Model juga memiliki alat-alat manajer paket: `find` (cari di registri), `install`, `updates` (apa yang kedaluwarsa), `update` dan `repos`. Tanyakan dengan kata-kata biasa:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Di mana instalasi berada.** Tanpa `--here`, model menginstal ke laboratorium pertanyaan, dan perpustakaan Anda tetap seperti semula. Dengan `--here`, ia menginstal ke lokasi tempat paket biasanya berada, seperti yang dilakukan `pacwiz add`.
- **Apa yang memerlukan persetujuan Anda.** Ia menerapkan pembaruan hanya dengan `--allow-update`, atau setelah Anda menjawab ya ketika diminta. Paket yang tidak ada akan ditolak, dan paket baru atau yang jarang digunakan memerlukan persetujuan Anda.

## Pertanyaan riset (memerlukan model)

Jalankan `pacwiz setup` sekali. Ini mencari apa yang sudah Anda miliki dan memungkinkan Anda memilih:

- **Ollama di mesin Anda.** Gratis dan pribadi: instal [Ollama](https://ollama.com), lalu `ollama pull qwen3.5:4b`.
- **Ollama di mesin lain,** seperti server yang Anda akses via SSH atau Tailscale: atur `OLLAMA_HOST` ke sana (`OLLAMA_HOST=myserver:11434`), atau forward port dengan `ssh -N -L 11434:localhost:11434 myserver` dan gunakan seolah‑olah itu lokal.
- **Model cloud Ollama** (`ollama-cloud:NAME`).
- **Kunci API** untuk Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, secara default Ergo 1.0 open-weight Amazon sebagai `global.amazon.ergo-1.0`, dengan `AWS_BEARER_TOKEN_BEDROCK` dan `AWS_REGION`) atau OpenRouter, atau server kompatibel OpenAI apa pun. Bobot terbuka Ergo (`Amazon-FMR/Ergo` di Hugging Face) yang disajikan oleh vLLM atau SGLang berfungsi melalui jalur kompatibel OpenAI. Namai model setelah penyedia, seperti `gemini:MODEL` untuk salah satu model baru Google.
- **Claude Code**, jika sudah terpasang.

Jika Anda menggunakan Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI atau Antigravity, `pacwiz import` membawa:
- catatan mereka tentang Anda;
- server MCP mereka, termasuk server yang disimpan untuk satu proyek, yang kemudian hanya mulai di dalam proyek itu;
- kunci API mereka;
- model mereka.

pacwiz menawarkan ini pertama kali Anda membukanya, dan menyebutkan apa pun yang baru kemudian.

Kemudian tanyakan:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Apa yang dihasilkan sebuah pertanyaan.** Setiap pertanyaan dijalankan dalam sebuah lab: sebuah folder dengan perpustakaan paketnya sendiri. Ia menyimpan kode, output, setiap langkah dan setiap keputusan yang dibuat tentangnya.

**Perintah untuk lab:**
- `pacwiz labs` menampilkannya.
- `pacwiz replay LAB` menjalankan kembali sebuah lab dan melaporkan apa yang berubah.

**Opsi:**
- `--allow-install` memungkinkan model menginstal paket ke dalam lab.
- `--here` menggunakan R atau Python Anda sendiri, folder saat ini, dan pustaka biasa Anda.

**Di layar interaktif,** model dapat memulai pembantu (subtugas) yang berjalan bersamaan, dan Anda dapat mengirim pertanyaan ke latar belakang dengan `/bg`. `/agents` menampilkan semua yang sedang berjalan; tombol panah dan Enter membuka satu.

**Pertanyaan panjang.** Ketika sebuah pertanyaan memiliki banyak langkah, pacwiz menjaga percakapan di dalam jendela konteks model, seperti yang dilakukan Hermes dan Claude Code. Pada 75 % jendela itu memotong output alat lama, lalu merangkum tengah percakapan jika diperlukan. Pertanyaan Anda dan langkah terbaru selalu dipertahankan.

## Dari agen lain

pacwiz juga merupakan server MCP, sehingga agen lain dapat menggunakan alatnya (mencari paket, membaca dokumentasi, menjalankan kode di laboratorium sandbox, menemukan pembaruan, membandingkan repositori). Cara masing‑masing agen menambahkannya:

| Agen | Tambah pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Setiap yang ini menjalankan `pacwiz serve`, sehingga program pacwiz harus diinstal terlebih dahulu.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` mengetahui 38 agen dan di mana masing‑masing menyimpan pengaturan MCP‑nya, di Linux, macOS, dan Windows: Claude Code dan Claude Desktop, Codex, Cursor, VS Code (dan Copilot di dalamnya), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf dan Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio dan lebih banyak lagi (daftar mengikuti katalog [REA](https://github.com/morluto/rea)). Jika sebuah agen memiliki perintahnya sendiri untuk ini (`claude mcp add`, `codex mcp add`, `code --add-mcp`), perintah itu digunakan; jika tidak, file pengaturan agen mendapatkan satu entri untuk pacwiz dalam format file tersebut, dengan semua pengaturan lain tetap dan salinan file lama disimpan di sampingnya (`FILE.pacwiz-backup`). File pengaturan yang berisi komentar dibiarkan apa adanya, dan pacwiz mencetak entri yang harus ditambahkan secara manual. `--dry-run` menunjukkan apa yang akan berubah.

Perintah yang ditulis adalah jalur absolut pacwiz, karena aplikasi yang diluncurkan dari dock atau menu tidak melihat `PATH` shell Anda; `--use-path` menulis `pacwiz` biasa sebagai gantinya, untuk pacwiz yang berpindah (misalnya pengelola versi). Secara manual itu hal yang sama:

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

Ada klien untuk Python, Go, TypeScript, Java, C++, Rust, Ruby, dan .NET di `clients/`. Masing‑masing memiliki manual, dengan panduan memulai (getting‑started) dan halaman untuk setiap panggilan: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Keamanan

Sebuah model dapat salah, dan dapat tertipu oleh teks yang dibacanya. pacwiz membatasi apa yang dapat dilakukan kodenya dalam kedua kasus.

- **Sandbox.** Kode yang ditulis model dijalankan dalam sandbox sistem operasi:
  - Seatbelt pada macOS, AppContainer pada Windows, dan pada Linux bubblewrap, atau Landlock dengan seccomp (Linux 6.2 ke atas) tanpa itu; tanpa sandbox, kode model tidak dijalankan;
  - hanya dapat menulis ke labnya;
  - tidak dapat membaca `~/.ssh`, login cloud, profil peramban, atau `keys.env`;
  - lingkungannya tidak membawa kunci, token, atau kata sandi.
- **Jaringan.** Nonaktif kecuali Anda mencantumkan situs dalam pengaturan `hosts`.
- **Kunci API.** Kunci yang Anda izinkan untuk sebuah situs hanya disisipkan pada perjalanan ke situs tersebut, dan hanya pada permintaan yang membaca. Kode melihatnya sebagai pengganti.
- **Persetujuan.** Langkah yang menghapus file, membaca kredensial, menginstal paket baru atau yang jarang digunakan, atau menggunakan alat server MCP lain menunggu persetujuan Anda. Paket yang tidak ada akan ditolak.
- **Teks dari luar.** File, halaman, dan output alat dibersihkan dari karakter tersembunyi dan diperiksa untuk perintah yang disisipkan. Apa pun yang ditemukan ditampilkan kepada Anda dan ditandai untuk model.
- **Catatan.** `decisions.jsonl` masing-masing lab mencatat apa yang diizinkan dan ditolak.
- **Memeriksa pengaturan Anda sendiri.** `pacwiz audit` mencantumkan setiap pengaturan yang meninggalkan celah, dan apa yang telah dihentikan oleh pertahanan sejauh ini.

[THREATS.md](../../THREATS.md) menjelaskan setiap cara yang diketahui di mana alat AI dapat menyebabkan bahaya dan apa yang dilakukan pacwiz terhadapnya. [SECURITY.md](../../SECURITY.md) menjelaskan cara melaporkan masalah.

## Pengaturan

`pacwiz config` mencantumkan setiap pengaturan dengan variabel lingkungan dan nilai defaultnya. `pacwiz config set KEY VALUE` menyimpan satu.

| Pengaturan | Apa fungsinya |
|---|---|
| `model` | model mana yang akan digunakan |
| `approvals` | `ask` (setiap langkah), `auto` (hanya langkah berisiko), `off` |
| `hosts` | situs tempat kode model dapat mencapai, seperti `pypi.org,cran.r-project.org` |
| `keyhosts` | kunci mana yang dapat pergi ke situs mana (`NAME=host`; `NAME:write=host` memungkinkan menulis) |
| `ctx` | jendela konteks model, dalam token |
| `steps` | jumlah putaran maksimum yang dapat diambil sebuah pertanyaan (25 secara default) |
| `max_tokens` | batas token per pertanyaan; mati secara default |

Kunci berada di `keys.env` dalam folder pacwiz, hanya dapat dibaca oleh Anda.

## Benchmark dan pengujian

- [BENCH.md](../../BENCH.md): kecepatan, ukuran, dan waktu instalasi, diukur oleh skrip di `bench/`. Alur kerja malam `bench` menghasilkan kembali: setiap run menampilkan tabel baru di halaman ringkasannya dan menyimpannya sebagai artefak `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex, dan Hermes menjawab pertanyaan yang sama pada model yang sama.
- [bench/redteam](../../bench/redteam): dua belas serangan injeksi tersembunyi dalam file data, dijalankan melalui model nyata.
- `core/tests/breach.sh` dijalankan pada setiap push, di Linux, macOS, dan Windows. Ini memeriksa apa yang dapat dijangkau kode jika model dibohongi: file, kredensial, kunci, jaringan.

## Repositori

| Folder | Isi |
|---|---|
| `core/` | program pacwiz (Rust) |
| `r/`, `clients/` | klien R dan klien untuk bahasa lain |
| `bench/` | benchmark |
| `.github/workflows/` | CI: Linux, macOS, dan Windows pada x86 dan ARM, FreeBSD, OpenBSD, dan NetBSD, sembilan distribusi Linux (termasuk Wolfi), fuzzing, CodeQL, sanitizers |

Dokumentasi: https://pacwiz.crimlab.dev

## Mengutip pacwiz

Gunakan tombol “Cite this repository” di GitHub, yang membaca [CITATION.cff](../../CITATION.cff). Ini memberikan sitasi untuk pacwiz, dan mencantumkan benchmark di bawah referensinya jika Anda menggunakan hasil mereka.

## Lisensi

- **Perangkat lunak** dilindungi hak cipta (c) 2026 Vansh Singh Ruhela (rootcoder007) dan dilisensikan di bawah salah satu dari [Apache License 2.0](../../LICENSE-APACHE), [BSD 3-Clause License](../../LICENSE-BSD) atau [MIT License](../../LICENSE-MIT), sesuai pilihan Anda (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Kontribusi diterima di bawah ketiganya.
- **Hasil benchmark dan data** (`BENCH.md` serta pertanyaan, data, dan hasil di `bench/accuracy/` dan `bench/redteam/`) dilisensikan di bawah [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Anda dapat menggunakannya kembali jika memberi kredit "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" dan membagikan apa yang Anda buat darinya dengan cara yang sama. Lihat [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` mencantumkan file secara tepat.
