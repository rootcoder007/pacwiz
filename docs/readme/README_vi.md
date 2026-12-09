<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · **Tiếng Việt** · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Tiếng Việt: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz cài đặt và cập nhật các gói cho bảy ngôn ngữ, theo dõi các bản sao của các kho git của bạn, và, nếu bạn cung cấp cho nó một mô hình, trả lời các câu hỏi nghiên cứu bằng cách chạy mã trong một sandbox.

Trình quản lý gói hoạt động độc lập, không cần AI. Khi có mô hình, bạn cũng có thể yêu cầu bằng lời nói đơn giản: cài đặt các gói này, những gì đã lỗi thời, cập nhật các trình quản lý này.

## Sự lan rộng của kho lưu trữ, và những gì pacwiz làm để giải quyết

Những tác nhân lập trình sao chép, nhân bản và thêm worktree một cách tự do, và cùng một dự án cuối cùng xuất hiện trong nhiều thư mục và trên nhiều máy. Trên chiếc laptop mà pacwiz được phát triển, `pacwiz repos` được tìm thấy, vào ngày 2026-12-09:

| | |
|---|---|
| dự án | 49 |
| bản sao của chúng (clone, thư mục sao chép, worktree) | 258 |
| worktree | 151 |
| số bản sao nhiều nhất của một dự án | 60 |
| bản sao chứa các commit chưa bao giờ được đẩy | 104 |
| bản sao lạc hậu so với remote | 128 |
| bản sao dự phòng, không có gì thiếu so với bản chính | 83 |

Những công việc thực hiện trong một bản sao lạc hậu có thể làm mất, khi đẩy, các công việc đã có trên GitHub; công việc để lại trong một bản sao dự phòng dễ bị mất. pacwiz giữ mọi thứ trong tầm kiểm soát:

- `pacwiz repos` nhóm mỗi bản sao theo commit đầu tiên của nó, đặt tên cho bản chính, và cho biết đối với mỗi bản sao liệu nó có hiện tại, lạc hậu, chứa các commit chưa đẩy hoặc tệp đã thay đổi, hay là bản sao dự phòng.
- `pacwiz repos check --push` trả về mã 1 trong một bản sao mà việc đẩy là rủi ro, và `pacwiz repos guard` cài đặt kiểm tra này như một pre‑push hook; `pacwiz repos check hook` làm tương tự cho một hook Claude Code, vì vậy một tác nhân sẽ bị dừng lại trước khi đẩy từ bản sao lỗi thời.
- `pacwiz repos sync --apply` fast‑forward các bản sao chính; `pacwiz repos tidy --apply` chuyển các bản sao dự phòng vào kho lưu trữ và không bao giờ xóa chúng.
- `pacwiz repos --on laptop,server` thực hiện cùng việc này trên các máy khác nhau, qua ssh.
- Mô hình có nó như công cụ `repos`, và gọi nó trước khi commit hoặc push khi không chắc thư mục nào là kho lưu trữ thực sự.

## Các cách sử dụng

- **Thiết lập một dự án bằng nhiều ngôn ngữ cùng lúc.** `pacwiz add fixest pypi:polars npm:typescript` cài đặt mỗi gói ở nơi ngôn ngữ của nó yêu cầu, kèm theo các phụ thuộc của nó.  
- **Giữ toàn bộ máy tính luôn cập nhật.** `pacwiz up` hỏi 24 trình quản lý gói mà nó biết những gì đã lỗi thời (Homebrew, apt, apk, npm, uv, cargo, R, winget và Scoop trong số chúng), và kiểm tra các bản sao git và cài đặt GitHub mà không trình quản lý nào theo dõi. `pacwiz up --apply` cập nhật chúng.  
- **Ngừng làm việc trên bản sao sai của một kho lưu trữ.** Khi cùng một dự án được sao chép ở nhiều nơi, `pacwiz repos` cho biết bản sao nào là hiện tại và bản sao nào lạc hậu hoặc chứa công việc chưa đẩy. `pacwiz repos guard` thêm một kiểm tra ngăn việc đẩy từ bản sao lỗi thời. `pacwiz repos --on laptop,server` so sánh các bản sao trên nhiều máy qua ssh và cho biết máy nào có phiên bản mới nhất.  
- **Kiểm tra một tuyên bố thống kê bằng mã thực tế.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` có một mô hình chạy cả hai và trả lời bằng các số và mã đã tạo ra chúng. Mọi bước đều được lưu lại, và `pacwiz replay` chạy lại sau khi cập nhật gói để hiển thị những gì đã thay đổi.  
- **Cung cấp cho người đánh giá môi trường, không chỉ câu trả lời.** `pacwiz export LAB` ghi lại mọi bước của một câu hỏi đã tải, ở các phiên bản chính xác (`renv.lock`, `requirements.txt`, `package.json`), các bước tự chúng, `run.sh` và một Dockerfile, để kết quả có thể được xây dựng lại và chạy lại mà không cần pacwiz.  
- **Phân tích một tệp dữ liệu mà không giao máy của bạn cho mô hình.** `pacwiz aye --data survey.csv "..."` chạy mã của mô hình trong một sandbox: nó chỉ ghi vào phòng thí nghiệm của mình, không thể đọc thông tin xác thực của bạn, và không truy cập bất kỳ trang web nào bạn chưa cho phép.  
- **Kiểm tra tên trước khi công bố.** `pacwiz name mylib` hỏi 33 registry và phân phối cùng lúc (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub và hơn nữa) và cho biết tên đã được đăng ký ở đâu và còn tự do ở đâu. Một registry không trả lời sẽ được báo là không trả lời, không bao giờ là tự do.  
- **Đọc bất kỳ cơ sở dữ liệu nào.** `pacwiz db TARGET` liệt kê, mô tả và truy vấn SQLite, PostgreSQL, MySQL và MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, các tệp Parquet/CSV/JSON và ArcticDB, mỗi cái qua driver riêng, chỉ đọc, trong sandbox; mô hình nhận được cùng dữ liệu như công cụ db. DuckDB thay thế PostgreSQL và MySQL khi driver của chúng không thể cài đặt.  
- **Sử dụng nó từ trình soạn thảo của bạn.** `pacwiz editor install nvim` thêm :Pacwiz (hỏi, với lựa chọn), :PacwizRun (bộ đệm trong một phòng thí nghiệm sandbox) và các báo cáo vào Neovim; `pacwiz editor install obsidian VAULT` cho phép một ghi chú Obsidian hỏi pacwiz và chạy các khối mã của nó, các câu trả lời được lưu trong ghi chú.  
- **Sửa các lỗ hổng đã biết trước khi phát hành.** `pacwiz vulns` kiểm tra mọi phụ thuộc (Rust, npm, R, Python, Go) với OSV.dev, nơi thu thập các khuyến cáo của GitHub, CVE của NVD và cơ sở dữ liệu riêng của mỗi hệ sinh thái, và báo cáo mỗi lỗ hổng với CVE, mức độ nghiêm trọng, CWE, liệu nó cho phép kẻ tấn công chạy mã (RCE), và phiên bản sửa chữa. `pacwiz vulns --fix` cài đặt các phiên bản đó bằng công cụ của dự án (vào môi trường dự án, không phải hệ thống của bạn) và kiểm tra lại cho đến khi không còn gì. Nó trả về mã không‑zero khi còn lại, để CI có thể chặn; mô hình có nó như công cụ vulns. “Known” nghĩa là đã được công bố: một lỗi không ai báo cáo sẽ không có trong bất kỳ cơ sở dữ liệu nào.  
- **Kiểm tra các giấy phép bạn phụ thuộc vào.** `pacwiz license` đọc giấy phép của mỗi phụ thuộc (Rust, npm, R, Python), cho biết cái nào phù hợp với giấy phép của bạn, cái nào sẽ kéo toàn bộ chương trình vào GPL, cái nào xung đột, và những giấy phép bạn có thể chọn; `pacwiz license Apache-2.0 in GPL-2.0-only` trả lời một câu hỏi. Nó trả về mã không‑zero khi có xung đột, để CI có thể chặn. Nó đọc tên giấy phép, không phải nội dung: nó tìm ra các câu hỏi, không phải tư vấn pháp lý.  
- **Cung cấp cho các tác nhân khác cùng công cụ, một cách an toàn.** `pacwiz serve` cung cấp các công cụ của pacwiz cho Claude Code, Codex, Cursor và bất kỳ khách hàng MCP nào, với cùng sandbox và cùng các kiểm tra trên văn bản từ bên ngoài.

## Cài đặt

macOS và Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux và Omarchy: một PKGBUILD nằm trong [packaging/community/aur](../../packaging/community/aur). CI xây dựng nó, cài đặt và chạy nó trên mỗi thay đổi, và nó sẽ vào AUR với bản phát hành đầu tiên (`yay -S pacwiz` sau).

**Những gì các trình cài đặt làm.** Mỗi trình tải xuống bản dựng cho hệ thống của bạn và kiểm tra SHA-256 trước khi cài đặt:
- macOS và Linux: vào `~/.local/bin`;
- Windows: vào `%LOCALAPPDATA%\pacwiz\bin`, mà nó sẽ thêm vào PATH của bạn.

Hiện chưa có bản phát hành nào, vì vậy chúng lấy bản dựng mới nhất của nhánh chính.

**Sandbox không cần cài đặt gì** trên macOS, Windows hoặc Linux 5.13 trở lên. Trên Linux, pacwiz sử dụng Landlock và seccomp của kernel. Cài đặt bubblewrap nữa (`apt install bubblewrap`, `dnf install bubblewrap` hoặc `pacman -S bubblewrap`) nếu mã mô hình cần tiếp cận các site trong cài đặt `hosts` của bạn, hoặc nếu kernel của bạn cũ hơn.

**Để kiểm tra pacwiz có thể sử dụng gì trên máy của bạn,** chạy `pacwiz doctor`.

**Để gỡ cài đặt,** xóa binary và thư mục của nó nếu bạn muốn các phòng thí nghiệm và cài đặt của mình cũng bị xóa:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Trình quản lý gói (không cần mô hình)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** chạy các lệnh cập nhật riêng của trình quản lý gói, từng cái một. Các trình quản lý cần quyền root sẽ được in ra để bạn chạy, không bao giờ được pacwiz chạy.

**`pacwiz repos`** đọc các nhánh, worktree, stash và các tệp đã staged, đã thay đổi và chưa được theo dõi của mỗi bản sao. Nó sẽ không fetch trừ khi bạn yêu cầu (`pacwiz repos sync --apply`).

### Cũng như vậy, nhưng có mô hình

Mô hình cũng có các công cụ của trình quản lý gói: `find` (tìm kiếm trong các registry), `install`, `updates` (cái nào đã lỗi thời), `update` và `repos`. Hỏi bằng lời thường:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Nơi cài đặt sẽ vào đâu.** Nếu không có `--here`, mô hình sẽ cài đặt vào lab của câu hỏi, và các thư viện của bạn sẽ giữ nguyên. Nếu có `--here`, nó sẽ cài đặt vào nơi các gói thường nằm, như `pacwiz add` làm.
- **Điều gì cần sự đồng ý của bạn.** Nó chỉ áp dụng cập nhật khi có `--allow-update`, hoặc sau khi bạn nói đồng ý khi nó hỏi. Một gói không tồn tại sẽ bị từ chối, và một gói mới hoặc ít được sử dụng sẽ cần sự đồng ý của bạn.

## Câu hỏi nghiên cứu (cần một mô hình)

Chạy `pacwiz setup` một lần. Nó sẽ tìm những gì bạn đã có và cho phép bạn chọn:

- **Ollama trên máy của bạn.** Miễn phí và riêng tư: cài đặt [Ollama](https://ollama.com), sau đó `ollama pull qwen3.5:4b`.
- **Ollama trên máy khác,** chẳng hạn như một máy chủ bạn truy cập qua SSH hoặc Tailscale: đặt `OLLAMA_HOST` cho nó (`OLLAMA_HOST=myserver:11434`), hoặc chuyển tiếp cổng bằng `ssh -N -L 11434:localhost:11434 myserver` và sử dụng như thể nó là cục bộ.
- **Mô hình đám mây Ollama** (`ollama-cloud:NAME`).
- **Một khóa API** cho Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) hoặc OpenRouter, hoặc bất kỳ máy chủ tương thích OpenAI nào. Đặt tên mô hình theo nhà cung cấp, chẳng hạn `gemini:MODEL` cho một trong các mô hình mới của Google.
- **Claude Code**, nếu đã được cài đặt.

Nếu bạn sử dụng Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI hoặc Antigravity, `pacwiz import` sẽ mang theo:
- các ghi chú của chúng về bạn;
- các máy chủ MCP của chúng, bao gồm các máy chủ được giữ cho một dự án, sau đó chỉ khởi động trong dự án đó;
- các khóa API của chúng;
- mô hình của chúng.

pacwiz cung cấp điều này lần đầu tiên bạn mở nó, và sẽ đề cập đến bất kỳ điều mới nào sau này.

Sau đó hỏi:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Những gì một câu hỏi tạo ra.** Mỗi câu hỏi chạy trong một phòng thí nghiệm: một thư mục có thư viện gói riêng. Nó lưu trữ mã, đầu ra, mọi bước và mọi quyết định được thực hiện về nó.

**Lệnh cho phòng thí nghiệm:**
- `pacwiz labs` liệt kê chúng.
- `pacwiz replay LAB` chạy lại một phòng thí nghiệm và báo cáo những gì đã thay đổi.

**Tùy chọn:**
- `--allow-install` cho phép mô hình cài đặt các gói vào phòng thí nghiệm.
- `--here` sử dụng R hoặc Python của bạn, thư mục hiện tại và các thư viện thường dùng.

**Trong màn hình tương tác,** mô hình có thể khởi động các trợ giúp (công việc phụ) chạy đồng thời, và bạn có thể gửi một câu hỏi vào nền với `/bg`. `/agents` liệt kê mọi thứ đang chạy; phím mũi tên và Enter mở một mục.

**Câu hỏi dài.** Khi một câu hỏi có nhiều bước, pacwiz giữ cuộc trò chuyện bên trong cửa sổ ngữ cảnh của mô hình, giống như Hermes và Claude Code. Khi đạt 75 % cửa sổ, nó sẽ cắt bớt đầu ra công cụ cũ, sau đó cô đọng phần giữa của cuộc trò chuyện nếu cần. Câu hỏi của bạn và các bước mới nhất luôn được giữ lại.

## Từ các tác nhân khác

pacwiz cũng là một máy chủ MCP, vì vậy các tác nhân khác có thể sử dụng các công cụ của nó (tìm kiếm gói, đọc tài liệu, chạy mã trong phòng thí nghiệm được cô lập, tìm cập nhật, so sánh kho lưu trữ):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Thêm kết nối:**
- `pacwiz call TOOL JSON` chạy một công cụ và in kết quả.
- `pacwiz bridge` chạy các công cụ của một phiên Claude Managed Agents trên máy của bạn.

## Từ R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Có các client cho Python, Go, TypeScript, Java, C++ và Rust trong `clients/`. Mỗi client có một tài liệu hướng dẫn, bao gồm hướng dẫn bắt đầu và một trang cho mỗi lời gọi: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## An toàn

Một mô hình có thể sai, và nó có thể bị lừa bởi văn bản mà nó đọc. pacwiz giới hạn những gì mã của nó có thể làm dù sao.

- **Hộp cát.** Mã mà mô hình viết chạy trong môi trường cách ly của hệ điều hành:
  - Seatbelt trên macOS, AppContainer trên Windows, và trên Linux Landlock với seccomp (bubblewrap khi mã có thể tiếp cận các trang được cho phép, hoặc kernel cũ hơn 5.13);
  - nó chỉ có thể ghi vào phòng thí nghiệm của mình;
  - nó không thể đọc `~/.ssh`, đăng nhập đám mây, hồ sơ trình duyệt hoặc `keys.env`;
  - môi trường của nó không chứa bất kỳ khóa, token hay mật khẩu nào.
- **Mạng.** Tắt trừ khi bạn liệt kê các trang trong cài đặt `hosts`.
- **Khóa API.** Một khóa bạn cho phép cho một trang sẽ được thay thế chỉ trên đường tới trang đó, và chỉ trong các yêu cầu đọc. Mã chỉ thấy một bản thay thế.
- **Phê duyệt.** Các bước xóa tệp, đọc thông tin xác thực, cài đặt gói mới hoặc ít được sử dụng, hoặc sử dụng công cụ của máy chủ MCP khác sẽ chờ sự đồng ý của bạn. Một gói không tồn tại sẽ bị từ chối.
- **Văn bản từ bên ngoài.** Các tệp, trang và đầu ra công cụ được làm sạch các ký tự ẩn và kiểm tra các lệnh tiêm vào. Bất kỳ thứ gì được phát hiện sẽ được hiển thị cho bạn và đánh dấu cho mô hình.
- **Bản ghi.** `decisions.jsonl` của mỗi phòng thí nghiệm ghi lại những gì đã được cho phép và từ chối.
- **Kiểm tra cấu hình của bạn.** `pacwiz audit` liệt kê bất kỳ cài đặt nào để lại lỗ hổng, và những gì các biện pháp phòng thủ đã chặn được cho đến nay.

[THREATS.md](../../THREATS.md) trình bày từng cách đã biết mà công cụ AI có thể gây hại và pacwiz làm gì để đối phó. [SECURITY.md](../../SECURITY.md) nói cách báo cáo một vấn đề.

## Cài đặt

`pacwiz config` liệt kê mọi cài đặt cùng với biến môi trường và giá trị mặc định. `pacwiz config set KEY VALUE` lưu một.

| Cài đặt | Chức năng |
|---|---|
| `model` | mô hình nào để sử dụng |
| `approvals` | `ask` (mỗi bước), `auto` (chỉ các bước rủi ro), `off` |
| `hosts` | các trang mà mã mô hình có thể tiếp cận, chẳng hạn như `pypi.org,cran.r-project.org` |
| `keyhosts` | khóa nào có thể truy cập vào trang nào (`NAME=host`; `NAME:write=host` cho phép nó ghi) |
| `ctx` | cửa sổ ngữ cảnh của mô hình, tính bằng token |
| `steps` | số lượt tối đa một câu hỏi có thể có (mặc định 25) |
| `max_tokens` | giới hạn token cho mỗi câu hỏi; mặc định tắt |

Các khóa nằm trong `keys.env` trong thư mục của pacwiz, chỉ có bạn mới có thể đọc.

## Tiêu chuẩn và kiểm thử

- [BENCH.md](../../BENCH.md): tốc độ, kích thước và thời gian cài đặt, được đo bằng các script trong `bench/` và được cập nhật sau mỗi lần đẩy lên main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex và Hermes trả lời cùng các câu hỏi trên cùng một mô hình.
- [bench/redteam](../../bench/redteam): mười hai cuộc tấn công tiêm chèn ẩn trong một tệp dữ liệu, được chạy qua một mô hình thực.
- `core/tests/breach.sh` chạy trên mỗi lần đẩy, trên Linux, macOS và Windows. Nó kiểm tra những gì mã có thể tiếp cận nếu mô hình bị lừa: tệp, thông tin xác thực, khóa, mạng.

## Kho lưu trữ

| Thư mục | Nội dung |
|---|---|
| `core/` | chương trình pacwiz (Rust) |
| `r/`, `clients/` | client R và các client cho các ngôn ngữ khác |
| `bench/` | đánh giá hiệu năng |
| `.github/workflows/` | CI: Linux, macOS và Windows trên x86 và ARM, FreeBSD, OpenBSD và NetBSD, chín bản phân phối Linux (Wolfi trong số chúng), fuzzing, CodeQL, sanitizers |

Tài liệu: https://pacwiz.crimlab.dev

## Trích dẫn pacwiz

Sử dụng nút “Cite this repository” của GitHub, nút này đọc [CITATION.cff](../../CITATION.cff). Nó cung cấp trích dẫn cho pacwiz, và liệt kê các benchmark trong phần tham khảo nếu bạn sử dụng kết quả của chúng.

## Giấy phép

- **Phần mềm** được bản quyền (c) 2026 Vansh Singh Ruhela (rootcoder007) và được cấp phép theo bất kỳ giấy phép nào trong số [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), tùy chọn của bạn (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Các đóng góp được chấp nhận theo cả ba.
- **Kết quả và dữ liệu benchmark** (`BENCH.md` và các câu hỏi, dữ liệu và kết quả trong `bench/accuracy/` và `bench/redteam/`) được cấp phép theo [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Bạn có thể tái sử dụng chúng nếu ghi công "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" và chia sẻ những gì bạn tạo ra từ chúng tương tự. Xem [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` liệt kê chính xác các tệp.
