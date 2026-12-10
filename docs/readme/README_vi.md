<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · **Tiếng Việt** · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Tiếng Việt: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz cài đặt và cập nhật các gói cho bảy ngôn ngữ, theo dõi các bản sao của các kho git của bạn, và nếu bạn cung cấp cho nó một mô hình, nó sẽ trả lời các câu hỏi nghiên cứu bằng cách chạy mã trong một sandbox.

Trình quản lý gói hoạt động độc lập, không cần AI. Khi có mô hình, bạn cũng có thể yêu cầu nó bằng lời nói đơn giản: cài đặt các gói này, những gì đã lỗi thời, cập nhật các trình quản lý này.

## Sự lan rộng của kho lưu trữ, và những gì pacwiz làm để giải quyết

Các tác nhân lập trình tự do sao chép, nhân bản và thêm worktree, và cùng một dự án cuối cùng xuất hiện trong nhiều thư mục và trên nhiều máy. Trên máy mà pacwiz được phát triển, `pacwiz repos` được tìm thấy, vào ngày 2026-12-09:

| | |
|---|---|
| dự án | 49 |
| bản sao của chúng (clone, thư mục sao chép, worktree) | 258 |
| worktree | 151 |
| số bản sao nhiều nhất của một dự án | 60 |
| bản sao chứa các commit chưa bao giờ được đẩy | 104 |
| bản sao lạc hậu so với remote | 128 |
| bản sao dự phòng, không có gì thiếu so với bản chính | 83 |

- `pacwiz repos` nhóm mỗi bản sao theo commit đầu tiên, đặt tên cho bản chính, và cho biết với mỗi bản sao liệu nó đang hiện tại, lạc hậu, chứa các commit chưa đẩy hoặc tệp đã thay đổi, hay là bản dự phòng.  
- `pacwiz repos check --push` trả về mã 1 trong một bản sao mà việc đẩy lên có rủi ro, và `pacwiz repos guard` cài đặt kiểm tra này như một pre‑push hook; `pacwiz repos check hook` tương tự cho một hook Claude Code, vì vậy một tác nhân sẽ bị dừng lại trước khi đẩy từ bản sao lỗi thời.  
- `pacwiz repos sync --apply` tiến hành fast‑forward cho các bản sao chính; `pacwiz repos tidy --apply` chuyển các bản sao dự phòng vào kho lưu trữ phụ và không bao giờ xóa chúng.  
- `pacwiz repos --on machine1,machine2` thực hiện cùng việc này trên các máy khác nhau, qua ssh.  
- Mô hình có nó như công cụ `repos`, và gọi nó trước khi commit hoặc push khi không chắc thư mục nào là kho lưu trữ thực.

## Cách sử dụng

- **Thiết lập một dự án bằng nhiều ngôn ngữ cùng lúc.** `pacwiz add fixest pypi:polars npm:typescript` cài đặt mỗi gói ở nơi ngôn ngữ của nó yêu cầu, kèm theo các phụ thuộc. Một gói đã có nhưng phiên bản cũ hơn bản phát hành mới nhất (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) sẽ được nâng cấp, và pacwiz thông báo, thay vì giữ bản cũ vì có thứ gì đó đã được cài đặt. Các phụ thuộc của chúng có bản phát hành mới hơn (R và Python) được liệt kê và đề xuất; `pacwiz add --deps` cập nhật chúng mà không hỏi.

- **Giữ toàn bộ máy luôn cập nhật.** `pacwiz up` hỏi 24 trình quản lý gói mà nó biết những gì đã lỗi thời (Homebrew, apt, apk, npm, uv, cargo, R, winget và Scoop trong số chúng), và kiểm tra các bản sao git và cài đặt GitHub mà không trình quản lý nào theo dõi. `pacwiz up --apply` cập nhật chúng.

- **Ngừng làm việc trong bản sao sai của một kho lưu trữ.** Khi cùng một dự án được sao chép ở nhiều nơi, `pacwiz repos` cho biết bản sao nào là hiện tại và bản nào lùi lại hoặc có công việc chưa đẩy. `pacwiz repos guard` thêm một kiểm tra ngăn việc đẩy từ bản sao lỗi thời. `pacwiz repos --on machine1,machine2` so sánh các bản sao trên nhiều máy qua ssh và cho biết máy nào có phiên bản mới nhất.

- **Kiểm tra một tuyên bố thống kê bằng mã thực tế.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` có một mô hình chạy cả hai và trả lời với các số và mã đã tạo ra chúng. Mọi bước đều được giữ lại, và `pacwiz replay` chạy lại sau khi cập nhật gói để hiển thị những gì đã thay đổi.

- **Cung cấp cho người đánh giá môi trường, không chỉ câu trả lời.** `pacwiz export LAB` ghi lại mọi bước của một câu hỏi đã tải, ở các phiên bản chính xác (`renv.lock`, `requirements.txt`, `package.json`), các bước tự chúng, `run.sh` và một Dockerfile, để kết quả có thể được xây dựng lại và chạy lại mà không cần pacwiz.

- **Phân tích một tệp dữ liệu mà không giao máy của bạn cho mô hình.** `pacwiz aye --data survey.csv "..."` chạy mã của mô hình trong sandbox: nó chỉ ghi vào phòng thí nghiệm của mình, không thể đọc thông tin đăng nhập của bạn, và không truy cập bất kỳ trang web nào bạn không cho phép.

- **Kiểm tra tên trước khi công bố.** `pacwiz name mylib` hỏi 33 registry và phân phối cùng lúc (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub và hơn nữa) và cho biết tên đã được sử dụng ở đâu và ở đâu còn trống. Một registry không trả lời sẽ được báo là không trả lời, không bao giờ là trống.

- **Đọc bất kỳ cơ sở dữ liệu nào.** `pacwiz db TARGET` liệt kê, mô tả và truy vấn SQLite, PostgreSQL, MySQL và MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, các tệp Parquet/CSV/JSON và ArcticDB, mỗi cái qua driver riêng, chỉ đọc, trong sandbox; mô hình nhận được cùng dữ liệu như công cụ db. DuckDB thay thế PostgreSQL và MySQL khi driver của chúng không thể cài đặt.

- **Sử dụng nó từ trình soạn thảo của bạn.** `pacwiz editor install nvim` thêm :Pacwiz (hỏi, với lựa chọn), :PacwizRun (bộ đệm trong phòng thí nghiệm sandbox) và các báo cáo vào Neovim; `pacwiz editor install obsidian VAULT` cho phép một ghi chú Obsidian hỏi pacwiz và chạy các khối mã của nó, câu trả lời được giữ trong ghi chú.

- **Sửa các lỗ hổng đã biết trước khi phát hành.** `pacwiz vulns` kiểm tra mọi phụ thuộc (Rust, npm, R, Python, Ruby, .NET, Go) so với OSV.dev: những gì các file lock chỉ định, trong thư mục và mọi thư mục con (Cargo.lock, package-lock.json, các file requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), không phải những gì máy này đã cài đặt. OSV.dev thu thập các khuyến cáo của GitHub, các CVE của NVD và cơ sở dữ liệu riêng của mỗi hệ sinh thái; mỗi phát hiện đi kèm CVE, mức độ nghiêm trọng, CWE, liệu nó cho phép kẻ tấn công chạy mã (RCE), và phiên bản sửa lỗi. `pacwiz vulns --fix` cài đặt các phiên bản đó bằng công cụ của dự án (vào môi trường dự án, không phải hệ thống của bạn) và kiểm tra lại cho đến khi không còn gì. Nó trả về mã không‑zero khi còn tồn tại, để CI có thể chặn; mô hình có nó như công cụ vulns. `pacwiz vulns --code` đọc mã của bạn thay vì, với các quy tắc bảo mật của Semgrep cho chín ngôn ngữ và các quy tắc của pacwiz cho mã R, Python và Go bao bọc thư viện crypto C (độ dài khóa và bộ đệm chưa kiểm tra, lỗi được tìm thấy trong rmorie); Semgrep chỉ đọc mã và không chạy, và pacwiz cài đặt nó vào thư mục riêng từ danh sách khóa băm. “Known” có nghĩa là đã công bố: một lỗi mà không ai báo cáo sẽ không có trong bất kỳ cơ sở dữ liệu nào.

- **Đánh giá một gói R như các reviewer rOpenSci và CRAN làm.** `pacwiz review` chạy goodpractice (R CMD check, kiểm tra độ phủ test dòng từng dòng, độ phức tạp, các linters của lintr, chính tả và lời khuyên của nó) và, đối với một gói tuân theo tiêu chuẩn phần mềm thống kê của rOpenSci (thẻ `@srrstats`), srr kiểm tra rằng mọi tiêu chuẩn đều được đáp ứng. Các công cụ và phụ thuộc của gói được đưa vào thư viện riêng của pacwiz, phiên bản hiện tại, không vào thư viện của bạn. Nó trả về mã không‑zero khi còn việc cần sửa, để CI có thể chặn. Các bài kiểm tra và ví dụ của gói được chạy, như bạn: nó dành cho các gói của bạn, vì vậy không phải là công cụ mà mô hình có thể gọi.

- **Kiểm tra các giấy phép bạn phụ thuộc vào.** `pacwiz license` đọc giấy phép của mỗi phụ thuộc (Rust, npm, R, Python), cho biết cái nào phù hợp với giấy phép của bạn, cái nào sẽ kéo toàn bộ chương trình vào GPL, cái nào xung đột, và những giấy phép nào bạn có thể chọn; `pacwiz license Apache-2.0 in GPL-2.0-only` trả lời một câu hỏi. Nó trả về mã không‑zero khi có xung đột, để CI có thể chặn. Nó đọc tên giấy phép, không phải nội dung: nó tìm ra các câu hỏi, không phải tư vấn pháp lý.

- **Cung cấp cho các tác nhân khác cùng công cụ, một cách an toàn.** `pacwiz serve` cung cấp các công cụ của pacwiz cho Claude Code, Codex, Cursor và bất kỳ khách hàng MCP nào, với cùng sandbox và cùng các kiểm tra trên văn bản từ bên ngoài. Ngược lại, `pacwiz mcp add rea` cung cấp mô hình pacwiz [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, và `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; bất kỳ máy chủ MCP nào cũng có thể được thêm theo cách tương tự.

## Yêu cầu

| | |
|---|---|
| **Hệ thống** | Linux (x86_64, aarch64; glibc hoặc musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): đã được biên dịch sẵn. FreeBSD, OpenBSD và NetBSD: được biên dịch từ nguồn bởi trình cài đặt (CI xây dựng và kiểm thử cả ba). |
| **Môi trường cách ly** | Không cần cài đặt gì trên macOS (Seatbelt), Windows (AppContainer) hoặc Linux 6.2 trở lên (Landlock và seccomp). Trên Linux, pacwiz sử dụng bubblewrap khi nó đã được cài đặt, và cần nó để mã mô hình có thể truy cập các trang trong cài đặt `hosts` của bạn hoặc trên kernel cũ hơn. Nếu không có sandbox hoạt động, mã mô hình sẽ không chạy (`PACWIZ_SANDBOX=off` chạy nó mà không có sandbox). Trên Windows, việc truy cập các trang được phép cần một ngoại lệ loopback một lần, yêu cầu quyền quản trị. `pacwiz sandbox install` chọn một sandbox Windows mạnh hơn, của Claude Code: nó yêu cầu quyền quản trị một lần, xem [sandbox](../../README.md#the-sandbox-on-windows). |
| **Mô hình** (chỉ cho câu hỏi) | Ollama, trên máy của bạn hoặc máy khác; hoặc một khóa API cho Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo mở của Amazon) hoặc OpenRouter; hoặc Claude Code. Trình quản lý gói, `repos`, `name`, `license`, `vulns` và `db` không cần gì. |
| **Ngôn ngữ** (chỉ những ngôn ngữ bạn dùng) | R 4.1+; Python 3.9+ (uv làm cho việc cài đặt nhanh hơn); Node.js 22.6+ (TypeScript chạy nguyên bản từ 22.6); Go; Rust; Java (một JDK, cho proxy agent); Ruby. `git` cho `pacwiz repos`, `ssh` cho `--on`. |
| **Client** (các client) | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, mỗi cái đều có chương trình pacwiz trên `PATH`. |
| **Xây dựng từ nguồn** | Rust 1.89+ (`cargo`), và `git` hoặc một công cụ tải xuống. |

`pacwiz doctor` cho biết những gì nó tìm thấy trên máy của bạn.

## Cài đặt

macOS và Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Không có curl? Cũng tương tự với wget (busybox cũng hoạt động), và trình cài đặt sau đó sẽ tải xuống bằng wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Từ `cmd`, hoặc khi các script có thể không chạy từ một pipe (`curl.exe` đi kèm với Windows 10 và các phiên bản sau):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Bằng tay, không có công cụ tải xuống nào:** lấy tệp cho hệ thống của bạn từ [bản dựng mới nhất](https://github.com/rootcoder007/pacwiz/releases/tag/dev) trong trình duyệt (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` và các phiên bản khác), kèm theo `.sha256` của nó, kiểm tra nó (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` trên macOS, `Get-FileHash` trên Windows), làm cho nó có thể thực thi (`chmod +x`) và đặt nó vào `PATH` của bạn dưới dạng `pacwiz`. Mỗi tệp cũng có một gói Sigstore (`.sigstore.json`) cho `cosign verify-blob`.

**Từ mã nguồn** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux và Omarchy: một PKGBUILD nằm trong [packaging/community/aur](../../packaging/community/aur). CI biên dịch nó, cài đặt và chạy nó mỗi khi có thay đổi.

**Những gì các trình cài đặt thực hiện.** Mỗi trình cài đặt tải bản dựng cho hệ thống của bạn và kiểm tra SHA-256 trước khi cài đặt, và cả chữ ký Sigstore khi [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) được cài đặt (`PACWIZ_REQUIRE_SIGNATURE=1` làm cho chữ ký trở nên bắt buộc):
- macOS và Linux: vào `~/.local/bin`;
- Windows: vào `%LOCALAPPDATA%\pacwiz\bin`, mà nó sẽ thêm vào PATH của bạn.

Hiện chưa có bản phát hành, vì vậy chúng lấy bản dựng mới nhất của nhánh chính.

**Sandbox không cần cài đặt gì** trên macOS, Windows hoặc Linux 6.2 trở lên, nơi pacwiz sử dụng Landlock và seccomp của kernel. Cũng cài đặt bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` hoặc `pacman -S bubblewrap`): pacwiz ưu tiên nó trên Linux, nó cho phép mã mô hình tiếp cận các trang trong cài đặt `hosts` của bạn, và nó cần thiết trên kernel cũ hơn. Nếu không có sandbox hoạt động, mã mô hình sẽ không chạy.

**Để kiểm tra pacwiz có thể sử dụng gì trên máy của bạn,** chạy `pacwiz doctor`.

**Để gỡ cài đặt,** xóa binary, và thư mục của nó nếu bạn cũng muốn xóa các phòng thí nghiệm và cài đặt của mình:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Sau bản phát hành đầu tiên

Nothing is published yet. Each release will go to these, from the release workflows in this repository (`release.yml`, `publish.yml`, which dry-run every channel before then):

| nơi | gì | cách bạn sẽ cài đặt |
|---|---|---|
| GitHub Releases | chương trình cho mọi hệ thống, kèm SHA-256, chữ ký Sigstore, SBOM và nguồn gốc SLSA | các trình cài đặt ở trên |
| Homebrew | chương trình (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | chương trình và client Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | client Python | `pip install pacwiz` |
| npm | client TypeScript | `npm install pacwiz` |
| Go | client Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | client Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | client Ruby | `gem install pacwiz` |
| NuGet | client .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | client R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | một ảnh Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | kho lưu trữ trên build.opensuse.org |
| Scoop, winget | Windows (các manifest được tạo bởi `publish.yml` và gửi khi phát hành) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (gói đang được chuẩn bị, giống như của noqtis, cho các mirror T2 trên crimlab.dev và noqtis.dev) | `t2 install pacwiz` |

## Trình quản lý gói (không cần mô hình)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** chạy các lệnh cập nhật riêng của trình quản lý gói, từng cái một. Các trình quản lý cần quyền root sẽ được in ra để bạn chạy, không bao giờ do pacwiz chạy.

**`pacwiz repos`** đọc các nhánh, worktree, stash và các tệp đã staged, đã thay đổi và chưa được theo dõi của mỗi bản sao. Nó sẽ không fetch trừ khi bạn yêu cầu (`pacwiz repos sync --apply`).

### Cũng như vậy, có mô hình

Mô hình cũng có các công cụ của trình quản lý gói: `find` (tìm kiếm trong các registry), `install`, `updates` (cái nào đã lỗi thời), `update` và `repos`. Hỏi bằng lời đơn giản:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Nơi cài đặt sẽ vào đâu.** Không có `--here`, mô hình sẽ cài đặt vào phòng thí nghiệm của câu hỏi, và các thư viện của bạn sẽ giữ nguyên. Có `--here`, nó sẽ cài đặt vào vị trí mà các gói thường nằm, như `pacwiz add` làm.
- **Điều gì cần sự đồng ý của bạn.** Nó chỉ áp dụng cập nhật khi có `--allow-update`, hoặc sau khi bạn nói đồng ý khi nó hỏi. Một gói không tồn tại sẽ bị từ chối, và một gói mới hoặc ít dùng sẽ cần sự đồng ý của bạn.

## Câu hỏi nghiên cứu (cần một mô hình)

Chạy `pacwiz setup` một lần. Nó sẽ tìm những gì bạn đã có và cho phép bạn chọn:

- **Ollama trên máy của bạn.** Miễn phí và riêng tư: cài đặt [Ollama](https://ollama.com), sau đó `ollama pull qwen3.5:4b`.
- **Ollama trên máy khác,** chẳng hạn như một máy chủ bạn truy cập qua SSH hoặc Tailscale: đặt `OLLAMA_HOST` tới nó (`OLLAMA_HOST=myserver:11434`), hoặc chuyển tiếp cổng bằng `ssh -N -L 11434:localhost:11434 myserver` và sử dụng nó như thể nó là cục bộ.
- **Mô hình đám mây Ollama** (`ollama-cloud:NAME`).
- **Một khóa API** cho Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, mặc định là Ergo 1.0 mở của Amazon dưới dạng `global.amazon.ergo-1.0`, với `AWS_BEARER_TOKEN_BEDROCK` và `AWS_REGION`) hoặc OpenRouter, hoặc bất kỳ máy chủ tương thích OpenAI nào. Các trọng số mở của Ergo (`Amazon-FMR/Ergo` trên Hugging Face) được phục vụ bởi vLLM hoặc SGLang hoạt động qua đường dẫn tương thích OpenAI. Đặt tên mô hình theo nhà cung cấp, chẳng hạn `gemini:MODEL` cho một trong các mô hình mới hơn của Google.
- **Claude Code**, nếu nó đã được cài đặt.

Nếu bạn sử dụng Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI hoặc Antigravity, `pacwiz import` sẽ mang theo:
- ghi chú của chúng về bạn;
- các máy chủ MCP của chúng, bao gồm các máy chủ được giữ cho một dự án, sau đó chỉ khởi động trong dự án đó;
- các khóa API của chúng;
- mô hình của chúng.

pacwiz cung cấp điều này lần đầu tiên bạn mở nó, và sẽ đề cập đến bất kỳ thứ gì mới sau này.

Sau đó hỏi:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Kết quả của một câu hỏi.** Mỗi câu hỏi chạy trong một phòng thí nghiệm: một thư mục có thư viện gói riêng. Nó lưu trữ mã, đầu ra, mọi bước và mọi quyết định được đưa ra về nó.

**Lệnh cho phòng thí nghiệm:**
- `pacwiz labs` liệt kê chúng.
- `pacwiz replay LAB` chạy lại một phòng thí nghiệm và báo cáo những gì đã thay đổi.

**Tùy chọn:**
- `--allow-install` cho phép mô hình cài đặt các gói vào phòng thí nghiệm.
- `--here` sử dụng R hoặc Python của bạn, thư mục hiện tại và các thư viện thường dùng.

**Trong màn hình tương tác,** mô hình có thể khởi động các trợ giúp (công việc phụ) chạy đồng thời, và bạn có thể gửi một câu hỏi tới nền với `/bg`. `/agents` liệt kê mọi thứ đang chạy; phím mũi tên và Enter mở một mục.

**Câu hỏi dài.** Khi một câu hỏi có nhiều bước, pacwiz giữ cuộc trò chuyện trong cửa sổ ngữ cảnh của mô hình, như Hermes và Claude Code làm. Khi đạt 75% cửa sổ, nó sẽ cắt bớt đầu ra công cụ cũ, sau đó cô đọng phần giữa của cuộc trò chuyện nếu cần. Câu hỏi của bạn và các bước mới nhất luôn được giữ lại.

## Từ các tác nhân khác

pacwiz cũng là một máy chủ MCP, vì vậy các tác nhân khác có thể sử dụng các công cụ của nó (tìm kiếm gói, đọc tài liệu, chạy mã trong phòng thí nghiệm được cô lập, tìm cập nhật, so sánh kho). Cách mỗi tác nhân thêm nó:

| Tác nhân | Thêm pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Mỗi cái trong số này chạy `pacwiz serve`, vì vậy chương trình pacwiz phải được cài đặt trước.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` biết 38 tác nhân và nơi mỗi tác nhân lưu cài đặt MCP của mình, trên Linux, macOS và Windows: Claude Code và Claude Desktop, Codex, Cursor, VS Code (và Copilot trong đó), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf và Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio và hơn nữa (danh sách theo [REA](https://github.com/morluto/rea)'s catalogue). Khi một tác nhân có lệnh riêng cho việc này (`claude mcp add`, `codex mcp add`, `code --add-mcp`), nó sẽ được sử dụng; nếu không, tệp cài đặt của tác nhân sẽ nhận một mục cho pacwiz theo dạng riêng của tệp đó, với mọi cài đặt khác được giữ nguyên và một bản sao của tệp cũ được lưu bên cạnh (`FILE.pacwiz-backup`). Tệp cài đặt có chú thích sẽ được để nguyên, và pacwiz in ra mục cần thêm bằng tay. `--dry-run` cho thấy những gì sẽ thay đổi.

Lệnh được viết là đường dẫn tuyệt đối của pacwiz, vì một ứng dụng khởi chạy từ dock hoặc menu không thấy `PATH` của shell bạn; `--use-path` ghi plain `pacwiz` thay thế, cho một pacwiz di chuyển (ví dụ một trình quản lý phiên bản). Khi làm thủ công, nó cũng như vậy:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Thêm kết nối:**
- `pacwiz call TOOL JSON` chạy một công cụ và in kết quả.
- `pacwiz bridge` chạy các công cụ của một phiên Claude Managed Agents trên máy của bạn.

## From R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Không cần remotes hay pak, base R có thể thực hiện điều này:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Có các client cho Python, Go, TypeScript, Java, C++, Rust, Ruby và .NET trong `clients/`. Mỗi client đều có một tài liệu hướng dẫn, bao gồm hướng dẫn bắt đầu và một trang cho mỗi lệnh: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## An toàn

Một mô hình có thể sai, và nó có thể bị lừa bởi văn bản nó đọc. pacwiz giới hạn những gì mã của nó có thể làm dù sao.

- **Hộp cát.** Code mà mô hình viết chạy trong hộp cát của hệ điều hành:
  - Seatbelt trên macOS, một AppContainer trên Windows (hoặc, tùy chọn, hộp cát bên dưới), và trên Linux bubblewrap, hoặc Landlock với seccomp (Linux 6.2 trở lên) nếu không có; nếu không có, mã mô hình sẽ không chạy;
  - nó chỉ có thể ghi vào phòng thí nghiệm của mình;
  - nó không thể đọc `~/.ssh`, đăng nhập đám mây, hồ sơ trình duyệt hoặc `keys.env`;
  - môi trường của nó không chứa khóa, token hay mật khẩu nào.

<a id="the-sandbox-on-windows"></a>Trên Windows, `pacwiz sandbox install` chọn hộp cát của [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), cái mà Claude Code sử dụng, được tích hợp vào pacwiz. Mã mô hình sau đó chạy như một tài khoản cục bộ riêng, dưới một token bị hạn chế ghi, và Windows Filtering Platform cho phép tài khoản đó chỉ tiếp cận proxy của pacwiz, vì vậy mạng chỉ là các trang trong `hosts` và không có gì khác. Hồ sơ của bạn vẫn được đóng lại với nó. Cài đặt là trên toàn máy, yêu cầu quyền quản trị một lần, và được chia sẻ với sandbox-runtime khi nó cũng được cài đặt; sandbox-runtime gọi hỗ trợ Windows của nó là alpha. `pacwiz sandbox off` quay lại AppContainer, `pacwiz sandbox uninstall` loại bỏ cài đặt, `pacwiz sandbox status` hiển thị nó.
- **Mạng.** Tắt trừ khi bạn liệt kê các trang trong cài đặt `hosts`.
- **Khóa API.** Một khóa bạn cho phép cho một trang sẽ được thay thế chỉ trên đường tới trang đó, và chỉ vào các yêu cầu đọc. Mã sẽ thấy một bản thay thế.
- **Phê duyệt.** Các bước xóa tệp, đọc thông tin xác thực, cài đặt gói mới hoặc ít dùng, hoặc sử dụng công cụ của máy chủ MCP khác sẽ chờ sự đồng ý của bạn. Một gói không tồn tại sẽ bị từ chối.
- **Văn bản từ bên ngoài.** Các tệp, trang và đầu ra công cụ được làm sạch các ký tự ẩn và kiểm tra các lệnh tiêm. Bất kỳ thứ gì được tìm thấy sẽ được hiển thị cho bạn và đánh dấu cho mô hình.
- **Bản ghi.** `decisions.jsonl` của mỗi phòng thí nghiệm ghi lại những gì đã được cho phép và từ chối.
- **Kiểm tra cấu hình của bạn.** `pacwiz audit` liệt kê bất kỳ cài đặt nào để lại lỗ hổng, và những gì các biện pháp phòng thủ đã chặn cho đến nay.

[THREATS.md](../../THREATS.md) đi qua từng cách đã biết mà công cụ AI có thể gây hại và pacwiz làm gì để đối phó. [SECURITY.md](../../SECURITY.md) nói cách báo cáo một vấn đề.]

## Cài đặt

`pacwiz config` liệt kê mọi cài đặt cùng biến môi trường và giá trị mặc định. `pacwiz config set KEY VALUE` lưu một.

| Cài đặt | Chức năng |
|---|---|
| `model` | mô hình nào để sử dụng |
| `approvals` | `ask` (mỗi bước), `auto` (chỉ các bước rủi ro), `off` |
| `hosts` | các trang mà mã mô hình có thể tiếp cận, chẳng hạn như `pypi.org,cran.r-project.org` |
| `keyhosts` | khóa nào có thể tới trang nào (`NAME=host`; `NAME:write=host` cho phép nó ghi) |
| `ctx` | cửa sổ ngữ cảnh của mô hình, tính bằng token |
| `steps` | số vòng tối đa một câu hỏi có thể có (mặc định là 25) |
| `max_tokens` | giới hạn token cho mỗi câu hỏi; mặc định là tắt |

Các khóa nằm trong `keys.env` trong thư mục của pacwiz, chỉ bạn có thể đọc được.

## Tiêu chuẩn và kiểm thử

- [BENCH.md](../../BENCH.md): tốc độ, kích thước và thời gian cài đặt, được đo bằng các script trong `bench/`. Quy trình làm việc hàng đêm `bench` tái tạo nó: mỗi lần chạy hiển thị các bảng mới trên trang tóm tắt và giữ chúng như artifact `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex và Hermes trả lời cùng các câu hỏi trên cùng mô hình.
- [bench/redteam](../../bench/redteam): mười hai cuộc tấn công tiêm chèn ẩn trong một tệp dữ liệu, chạy qua một mô hình thực.
- `core/tests/breach.sh` chạy trên mỗi lần push, trên Linux, macOS và Windows. Nó kiểm tra những gì mã có thể tiếp cận nếu mô hình bị lừa: tệp, thông tin xác thực, khóa, mạng.

## Kho lưu trữ

| Thư mục | Nội dung |
|---|---|
| `core/` | chương trình pacwiz (Rust) |
| `r/`, `clients/` | client R và các client cho các ngôn ngữ khác |
| `bench/` | đánh giá hiệu năng |
| `.github/workflows/` | CI: Linux, macOS và Windows trên x86 và ARM, FreeBSD, OpenBSD và NetBSD, chín bản phân phối Linux (Wolfi trong số chúng), fuzzing, CodeQL, sanitizers |

Tài liệu: https://pacwiz.crimlab.dev

## Citing pacwiz

Sử dụng nút “Cite this repository” của GitHub, nút này đọc [CITATION.cff](../../CITATION.cff). Nó cung cấp trích dẫn cho pacwiz, và liệt kê các benchmark trong phần tham khảo nếu bạn sử dụng kết quả của chúng.

## Giấy phép

- **Phần mềm** được bản quyền (c) 2026 Vansh Singh Ruhela (rootcoder007) và được cấp phép theo bất kỳ một trong các [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), tuỳ chọn của bạn (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Các đóng góp được chấp nhận theo cả ba.  
- **Kết quả và dữ liệu benchmark** (`BENCH.md` và các câu hỏi, dữ liệu và kết quả trong `bench/accuracy/` và `bench/redteam/`) được cấp phép theo [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Bạn có thể tái sử dụng chúng nếu bạn ghi công “pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)” và chia sẻ những gì bạn tạo ra từ chúng tương tự. Xem [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` liệt kê chính xác các tệp.
