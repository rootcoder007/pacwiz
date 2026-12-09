<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · **繁體中文** · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> 繁體中文: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 345937ead18c783d -->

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

pacwiz 會為七種語言安裝與更新套件，追蹤您 git 儲存庫的副本，且如果您提供模型，則會透過在沙箱中執行程式碼來回答研究問題。

此套件管理器可自行運作，無需 AI。若有模型，您也可以用口語請求它：安裝這些套件、哪些已過時、更新這些管理器。

## 倉庫蔓延，以及 pacwiz 的對策

程式編寫代理會自由地克隆、複製並新增 worktree，導致同一個專案出現在許多資料夾以及多台機器上。在開發 pacwiz 的筆記型電腦上，`pacwiz repos` 於 2026-12-09 發現：

| | |
|---|---|
| 專案 | 49 |
| 它們的副本（克隆、複製的資料夾、worktree） | 258 |
| worktree | 151 |
| 單一專案的最多副本數 | 60 |
| 包含從未推送的提交的副本 | 104 |
| 落後於遠端的副本 | 128 |
| 備用副本，未缺少主副本的任何內容 | 83 |

在落後的副本中所做的工作在推送時可能會覆蓋 GitHub 上已存在的工作；備用副本中的工作則很容易遺失。pacwiz 能掌握這些情況：

- `pacwiz repos` 依照每個副本的第一個提交將其分組，命名主要副本，並說明每個副本是最新、落後、包含未推送的提交或已變更檔案，或是備用副本。
- `pacwiz repos check --push` 在不宜推送的副本中退出代碼 1，且 `pacwiz repos guard` 將此檢查安裝為 pre‑push hook；`pacwiz repos check hook` 為 Claude Code 的 hook 提供相同功能，使代理在從過時的副本推送前被阻止。
- `pacwiz repos sync --apply` 快速前移主要副本；`pacwiz repos tidy --apply` 將備用副本移至閣樓，且永不刪除。
- `pacwiz repos --on laptop,server` 在不同機器之間透過 ssh 執行相同操作。
- 模型將其作為 `repos` 工具，並在不確定哪個資料夾是真正的倉庫時，在提交或推送前呼叫它。

## 用法

- **一次設定多種語言的專案。** `pacwiz add fixest pypi:polars npm:typescript` 安裝每個套件於其語言預期的位置，並帶入相依性。已存在但版本較舊的套件（CRAN、r-universe、GitHub、PyPI、npm、crates.io、Go、RubyGems）會升級至最新，且 pacwiz 會說明，而不是因為已安裝而保留舊版。
- **讓整台機器保持最新。** `pacwiz up` 會向它所知道的 24 個套件管理員詢問哪些是過期的（其中包括 Homebrew、apt、apk、npm、uv、cargo、R、winget 與 Scoop），並檢查沒有管理員追蹤的 git clone 與 GitHub 安裝。`pacwiz up --apply` 會更新它們。
- **避免在錯誤的倉庫副本上工作。** 當同一專案在多個位置被 clone 時，`pacwiz repos` 會指出哪個副本是最新的，哪些落後或有未推送的變更。`pacwiz repos guard` 加入檢查以阻止從過時的副本推送。`pacwiz repos --on laptop,server` 透過 ssh 比較多台機器上的副本，說明哪台機器擁有最新的版本。
- **以實際程式碼驗證統計主張。** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` 讓模型同時執行並以數字與產生該數字的程式碼回覆。每一步都被保留，`pacwiz replay` 在套件更新後再次執行，以顯示變更內容。
- **將環境交給審稿人，而不僅是答案。** `pacwiz export LAB` 記錄問題每一步載入的內容與精確版本（`renv.lock`、`requirements.txt`、`package.json`），以及步驟本身、`run.sh` 與 Dockerfile，讓結果能在沒有 pacwiz 的情況下重新建置與執行。
- **在不將你的機器交給模型的情況下分析資料檔案。** `pacwiz aye --data survey.csv "..."` 在沙盒中執行模型的程式碼：它只寫入自己的實驗室，無法讀取你的憑證，也不會連到未授權的網站。
- **在發佈前檢查名稱是否可用。** `pacwiz name mylib` 同時向 33 個註冊中心與發行平台查詢（crates.io、PyPI、npm、CRAN、Bioconductor、Maven Central、conda-forge、Homebrew、Debian、Fedora、Arch、AUR、Nixpkgs、Docker Hub、GitHub 等），並說明名稱已被佔用或仍可使用。未回應的註冊中心會被標示為未回應，而不會被視為可用。
- **讀取任何資料庫。** `pacwiz db TARGET` 列出、描述並查詢 SQLite、PostgreSQL、MySQL 與 MariaDB、SQL Server、Oracle、ClickHouse、MongoDB、Redis、DuckDB、Parquet/CSV/JSON 檔案與 ArcticDB，每個皆透過其專屬驅動程式，以唯讀方式在沙盒中執行；模型取得的結果與資料庫工具相同。當 PostgreSQL 與 MySQL 的驅動程式無法安裝時，DuckDB 會代替它們。
- **從編輯器使用它。** `pacwiz editor install nvim` 為 Neovim 加入 :Pacwiz（詢問，帶選擇）、:PacwizRun（在沙盒實驗室中的緩衝區）以及報告；`pacwiz editor install obsidian VAULT` 讓 Obsidian 筆記能詢問 pacwiz 並執行其程式碼區塊，答案會保留在筆記中。
- **在發佈前修復已知漏洞。** `pacwiz vulns` 針對所有相依套件（Rust、npm、R、Python、Ruby、.NET、Go）對照 OSV.dev 進行檢查：檢查鎖定檔案所指定的版本，包含該資料夾及其所有子資料夾內的 (Cargo.lock、package-lock.json、requirements 檔案、Gemfile.lock、packages.lock.json、go.sum、renv.lock)，而非僅檢查此機器已安裝的套件。OSV.dev 收集 GitHub 的建議、NVD 的 CVE 以及各生態系統的資料庫；每項發現皆附帶其 CVE、嚴重性、CWE、是否允許攻擊者執行程式碼 (RCE) 以及修補的版本。`pacwiz vulns --fix` 使用專案自己的工具安裝這些版本（安裝至專案環境，而非系統），並再次檢查直到沒有遺留。只要仍有漏洞即以非零退出碼結束，讓 CI 能以此作為門檻；模型將其視為 vulns 工具。已知即指已發布：未被報告的缺陷不會出現在任何資料庫中。
- **以 rOpenSci 與 CRAN 審查者的方式審查 R 套件。** `pacwiz review` 執行 goodpractice（R CMD check、逐行測試覆蓋率、複雜度、lintr 的 linter、拼寫及建議），並針對符合 rOpenSci 統計軟體標準（`@srrstats` 標籤）的套件，使用 srr 檢查每項標準是否已處理。工具與套件的相依會放入 pacwiz 自己的函式庫，使用最新版本，絕不放入你的環境。只要仍有需要修正的項目即以非零退出碼結束，讓 CI 能以此作為門檻。套件本身的測試與範例會如同你執行一般：因為是針對你自己的套件，所以模型無法直接呼叫此工具。
- **檢查你所依賴的授權條款。** `pacwiz license` 讀取每個相依套件的授權（Rust、npm、R、Python），說明哪些與你的授權相容、哪些會將整個程式拉入 GPL、哪些衝突，以及你可以採用哪些授權；`pacwiz license Apache-2.0 in GPL-2.0-only` 回答單一問題。若有衝突則以非零退出碼結束，讓 CI 能以此作為門檻。它只讀取授權名稱而非全文：它找出問題，並非法律意見。
- **安全地將相同工具提供給其他代理。** `pacwiz serve` 向 Claude Code、Codex、Cursor 以及任何 MCP 客戶端提供 pacwiz 的工具，使用相同的沙盒與對外文字的相同檢查。反向來說，`pacwiz mcp add rea` 為 pacwiz 的模型提供 [REA](https://github.com/morluto/rea) 的逆向工程工具，與 `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) 的 3D 建模；任何 MCP 伺服器皆可以相同方式加入。

## 要求

| | |
|---|---|
| **系統** | Linux（x86_64、aarch64；glibc 或 musl）、macOS（Apple silicon、Intel）、Windows（x86_64、arm64）：即用即建。FreeBSD、OpenBSD 與 NetBSD：由安裝程式從原始碼建置（CI 會建置並測試全部三種）。 |
| **沙盒** | macOS（Seatbelt）、Windows（AppContainer）或 Linux 5.13 以上（Landlock 與 seccomp）皆無需安裝任何東西。Linux 上若模型程式碼需要存取您在 `hosts` 設定中的站點，或您的核心較舊，則同時需要 bubblewrap。Windows 上存取允許的站點需要一次性的回環例外，必須由管理員執行。 |
| **模型**（僅供提問使用） | Ollama（本機或其他機器上），或 Anthropic、OpenAI、Google Gemini、DeepSeek、xAI Grok、Meta Muse、OpenRouter 的 API 金鑰；或 Claude Code。套件管理員 `repos`、`name`、`license`、`vulns` 與 `db` 均不需要。 |
| **語言**（僅限您使用的） | R 4.1+；Python 3.9+（uv 讓安裝更快）；Node.js 22.6+（TypeScript 從 22.6 起原生執行）；Go；Rust；Java（JDK，用於代理代理程式）；Ruby。`git` 用於 `pacwiz repos`，`ssh` 用於 `--on`。 |
| **客戶端** | R 4.1+、Python 3.9+、Node.js 22.6+、Go 1.26+、Java 11+、C++17、Rust 1.80+、Ruby 3.1+、.NET 8+，每個皆配有 pacwiz 程式於 `PATH`。 |
| **從原始碼建置** | Rust 1.88+（`cargo`），以及 `git` 或下載工具。 |

`pacwiz doctor` 會顯示它在您的機器上找到的資訊。

## 安裝

macOS 與 Linux：

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

沒有 curl？同樣適用於 wget（busybox 版也可），安裝程式接著會使用 wget 下載：

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows（PowerShell）：

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

從 `cmd`，或在腳本可能無法從管道執行的情況下（`curl.exe` 隨 Windows 10 及之後版本提供）：

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**手動安裝，完全不使用下載工具：** 從瀏覽器取得適用於您系統的檔案（[newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)]），（`pacwiz-linux-x86_64`、`pacwiz-macos-aarch64`、`pacwiz-windows-x86_64.exe` 等），連同其 `.sha256`，驗證它（`sha256sum pacwiz-linux-x86_64`，macOS 上使用 `shasum -a 256`，Windows 上使用 `Get-FileHash`），使其可執行（`chmod +x`），並將其放置於您的 `PATH`，命名為 `pacwiz`。每個檔案亦提供 Sigstore 捆綁檔（`.sigstore.json`）供 `cosign verify-blob` 使用。

**從原始碼**（Rust 1.88+）：`cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`。

Arch Linux 與 Omarchy：PKGBUILD 位於 [packaging/community/aur](../../packaging/community/aur)。CI 會建置、安裝並在每次變更時執行它。

**安裝程式的工作原理。** 每個程式會下載適用於您系統的建置，並在安裝前檢查其 SHA-256：
- macOS 與 Linux：放入 `~/.local/bin`；
- Windows：放入 `%LOCALAPPDATA%\pacwiz\bin`，並將其加入您的 PATH。

目前尚未有正式發行版，因此會使用主分支的最新建置。

**沙箱不需要任何安裝**，在 macOS、Windows 或 Linux 5.13 及以上皆可使用。於 Linux 上，pacwiz 使用 kernel 自帶的 Landlock 與 seccomp。如需模型程式碼能存取您 `hosts` 設定中的站點，或您的 kernel 較舊，請同時安裝 bubblewrap（`apt install bubblewrap`、`dnf install bubblewrap` 或 `pacman -S bubblewrap`）。

**要檢查 pacwiz 在您的機器上能使用哪些功能，** 請執行 `pacwiz doctor`。

**要解除安裝，** 刪除二進位檔，若也想移除您的實驗室與設定，請同時刪除其資料夾：
- macOS：`~/Library/Application Support/pacwiz`
- Linux：`~/.local/share/pacwiz`
- Windows：`%APPDATA%\pacwiz`

## 首次發行之後

目前尚未發布任何內容。每個發行版都會透過此儲存庫中的發行工作流程 (`release.yml`、`publish.yml`，在此之前會對每個頻道進行 dry‑run)：

| 位置 | 內容 | 安裝方式 |
|---|---|---|
| GitHub Releases | 適用於所有系統的程式，附帶 SHA-256、Sigstore 簽章、SBOM 與 SLSA provenance | 上述安裝程式 |
| Homebrew | 程式 (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | 程式與 Rust 用戶端 | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python 用戶端 | `pip install pacwiz` |
| npm | TypeScript 用戶端 | `npm install pacwiz` |
| Go | Go 用戶端 (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java 用戶端 | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby 用戶端 | `gem install pacwiz` |
| NuGet | .NET 用戶端 | `dotnet add package Pacwiz` |
| r-universe, then CRAN | R 用戶端 | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi 映像 | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux、Omarchy | `yay -S pacwiz` |
| COPR | Fedora、EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE、Debian、Ubuntu | build.opensuse.org 上的套件庫 |
| Scoop, winget | Windows（清單由 `publish.yml` 製作，於發行時送出） | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux（套件正如 noqtis 所做的那樣正在準備，供 crimlab.dev 與 noqtis.dev 上的 T2 鏡像使用） | `t2 install pacwiz` |

## 套件管理員（不需要模型）

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** 逐一執行套件管理員自己的更新指令。需要 root 權限的管理員會列印出來讓你執行，pacwiz 不會自行執行。

**`pacwiz repos`** 讀取每個副本的分支、工作樹、暫存區以及已暫存、已變更和未追蹤的檔案。除非你要求（`pacwiz repos sync --apply`），否則不會執行 fetch。

### 相同，但使用模型

模型也具備套件管理員的工具：`find`（搜尋註冊表）、`install`、`updates`（哪些已過時）、`update` 與 `repos`。以簡單文字提問：

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **安裝位置。** 若未使用 `--here`，模型會安裝到問題的實驗室中，而你的自有函式庫保持不變。若使用 `--here`，則會安裝到套件通常所在的位置，就像 `pacwiz add` 那樣。
- **需要你確認的項目。** 它僅在使用 `--allow-update` 時或在你同意後才套用更新。不存在的套件會被拒絕，而新套件或少用的套件則需要你的確認。

## 研究問題（需要模型）

執行 `pacwiz setup` 一次。它會檢查你已有的內容並讓你選擇：

- **在你的機器上使用 Ollama。** 免費且私密：安裝 [Ollama](https://ollama.com)，然後 `ollama pull qwen3.5:4b`。
- **在其他機器上使用 Ollama，** 例如透過 SSH 或 Tailscale 連線的伺服器：將 `OLLAMA_HOST` 設定為該伺服器（`OLLAMA_HOST=myserver:11434`），或使用 `ssh -N -L 11434:localhost:11434 myserver` 轉發埠口，讓它看起來像是本機。
- **Ollama 雲端模型**（`ollama-cloud:NAME`）。
- **API 金鑰**，適用於 Anthropic、OpenAI、Google Gemini、DeepSeek、xAI（Grok）、Meta（Muse Spark）或 OpenRouter，或任何相容 OpenAI 的伺服器。以提供者命名模型，例如 `gemini:MODEL` 代表 Google 的新模型之一。
- **Claude Code**，如果已安裝。

如果你使用 Claude Code、Claude Desktop、Codex、Hermes、Cursor、OpenCode、Gemini CLI 或 Antigravity，`pacwiz import` 會帶入：
- 他們關於你的筆記；
- 他們的 MCP 伺服器，包括僅保留給單一專案的伺服器，這些伺服器只會在該專案內啟動；
- 他們的 API 金鑰；
- 他們的模型。

pacwiz 會在你第一次開啟時提供這些資訊，之後若有新內容也會提示。

然後詢問：

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**問題會產生什麼。** 每個問題都在一個實驗室中執行：一個擁有自己套件庫的資料夾。它會保留程式碼、輸出、每一步以及對其所作的所有決策。

**實驗室指令：**
- `pacwiz labs` 列出所有實驗室。
- `pacwiz replay LAB` 再次執行實驗室並報告變更內容。

**選項：**
- `--allow-install` 讓模型在實驗室中安裝套件。
- `--here` 使用你自己的 R 或 Python、當前資料夾以及你慣用的函式庫。

**在互動畫面中，** 模型可以啟動同時執行的輔助程式（子任務），你也可以使用 `/bg` 將問題送到背景。`/agents` 列出所有正在執行的項目；使用方向鍵和 Enter 可開啟其中一個。

**長問題。** 當問題包含多個步驟時，pacwiz 會像 Hermes 與 Claude Code 那樣，將對話保留在模型的上下文視窗內。當視窗使用到 75% 時，它會裁剪舊的工具輸出，若仍不足，則會濃縮對話的中間部分。你的問題與最新的步驟始終會被保留。

## 來自其他代理

pacwiz 也是一個 MCP 伺服器，因此其他代理可以使用它的工具（搜尋套件、閱讀文件、在沙盒實驗室中執行程式碼、尋找更新、比較倉庫）：

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` 知道 38 個代理以及它們各自在 Linux、macOS 與 Windows 上保存 MCP 設定的位置：Claude Code 與 Claude Desktop、Codex、Cursor、VS Code（以及其中的 Copilot）、Copilot CLI、Gemini CLI、Antigravity、OpenCode、Hermes、Windsurf 與 Devin、Cline、Zed、Goose、Kiro、Qwen Code、Trae、Junie、Factory Droid、Amp、Kilo Code、Grok Build、Mistral Vibe、LM Studio 等（清單遵循 [REA](https://github.com/morluto/rea)'s catalogue]）。若某個代理有自己的指令可執行此操作（`claude mcp add`、`codex mcp add`、`code --add-mcp`），則使用該指令；否則，代理的設定檔會以該檔案自己的格式加入一筆 pacwiz 的條目，保留其他所有設定，並在旁邊保存舊檔的副本（`FILE.pacwiz-backup`）。若設定檔內有註解，則保持不變，pacwiz 會列印出需要手動加入的條目。`--dry-run` 顯示會有哪些變更。

寫入的指令是 pacwiz 的絕對路徑，因為從 Dock 或選單啟動的應用程式無法看到你的 shell 的 `PATH`；`--use-path` 會改寫為純粹的 `pacwiz`，以因應會移動的 pacwiz（例如版本管理器）。手動操作時也是同樣的情況：

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**更多連結：**
- `pacwiz call TOOL JSON` 執行單一工具並列印結果。
- `pacwiz bridge` 在你的機器上執行 Claude Managed Agents 工作階段的工具。

## 來自 R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

不使用 remotes 或 pak，base R 就能做到：

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

在 `clients/` 中有 Python、Go、TypeScript、Java、C++、Rust、Ruby 和 .NET 的客戶端。每個都有手冊，包含入門指南以及每個呼叫的說明頁面： [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## 安全

模型可能會出錯，且可能被它閱讀的文字所欺騙。pacwiz 無論如何都會限制其程式碼的行為。

- **沙盒。** 模型所寫的程式碼在作業系統的沙盒中執行：
  - 在 macOS 上使用 Seatbelt，Windows 上使用 AppContainer，Linux 上則使用帶 seccomp 的 Landlock（當程式碼可能訪問允許的站點，或內核版本低於 5.13 時使用 bubblewrap）；
  - 它只能寫入其實驗室；
  - 它無法讀取 `~/.ssh`、雲端登入資訊、瀏覽器設定檔或 `keys.env`；
  - 其環境不包含任何金鑰、令牌或密碼。
- **網路。** 除非您在 `hosts` 設定中列出站點，否則預設關閉。
- **API 金鑰。** 您允許的站點金鑰僅在前往該站點的途中被替換，且僅用於讀取請求。程式碼只會看到代替品。
- **批准。** 刪除檔案、讀取憑證、安裝新或少用套件，或使用其他 MCP 伺服器工具的步驟，都會等待您的確認。不存在的套件會被拒絕。
- **外部文字。** 檔案、頁面與工具輸出會被清除隱藏字元並檢查是否有注入指令。任何發現的內容都會顯示給您，並標記給模型。
- **記錄。** 每個實驗室的 `decisions.jsonl` 會記錄被允許與被拒絕的項目。
- **檢查您的設定。** `pacwiz audit` 列出任何可能留下漏洞的設定，以及防禦至今已阻止的項目。

[THREATS.md](../../THREATS.md) 逐一說明 AI 工具可能造成傷害的已知方式，以及 pacwiz 的對策。 [SECURITY.md](../../SECURITY.md) 說明如何回報問題。

## 設定

`pacwiz config` 列出每個設定及其環境變數和預設值。`pacwiz config set KEY VALUE` 保存一個。

| 設定 | 它的作用 |
|---|---|
| `model` | 使用哪個模型 |
| `approvals` | `ask`（每一步），`auto`（僅風險步驟），`off` |
| `hosts` | 模型程式碼可能到達的站點，例如 `pypi.org,cran.r-project.org` |
| `keyhosts` | 哪個金鑰可能對應到哪個站點（`NAME=host`；`NAME:write=host` 允許寫入） |
| `ctx` | 模型的上下文視窗，以 token 計 |
| `steps` | 問題最多可經過的回合數（預設 25） |
| `max_tokens` | 每個問題的 token 限制；預設關閉 |

金鑰位於 pacwiz 資料夾中的 `keys.env`，僅您可讀取。

## 基準測試與測試

- [BENCH.md](../../BENCH.md)：速度、大小與安裝時間，由 `bench/` 中的腳本測量，並在每次推送至 main 後更新。
- [bench/accuracy](../../bench/accuracy)：pacwiz、Claude Code、Codex 與 Hermes 在相同模型上回答相同問題。
- [bench/redteam](../../bench/redteam)：隱藏在資料檔中的十二個注入攻擊，透過真實模型執行。
- `core/tests/breach.sh` 在每次推送時於 Linux、macOS 與 Windows 上執行。它會檢查當模型被欺騙時程式碼能夠觸及的內容：檔案、憑證、金鑰、網路。

## 存儲庫

| 資料夾 | 內容 |
|---|---|
| `core/` | pacwiz 程式 (Rust) |
| `r/`, `clients/` | R 客戶端以及其他語言的客戶端 |
| `bench/` | 基準測試 |
| `.github/workflows/` | CI：Linux、macOS 與 Windows（x86 與 ARM）、FreeBSD、OpenBSD 與 NetBSD、九個 Linux 發行版（其中包括 Wolfi）、模糊測試、CodeQL、清理工具 |

文件：https://pacwiz.crimlab.dev

## Citing pacwiz

使用 GitHub 的「Cite this repository」按鈕，該按鈕會讀取 [CITATION.cff](../../CITATION.cff). 它會提供 pacwiz 的引用資訊，若您使用其結果，亦會在參考文獻中列出基準測試。

## 授權條款

- **軟體** 版權 (c) 2026 Vansh Singh Ruhela (rootcoder007)，並可依您選擇的任一以下授權條款使用： [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT)，於您的選項 (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`)。貢獻皆接受上述三種授權。
- **基準測試結果與資料** (`BENCH.md` 以及 `bench/accuracy/` 與 `bench/redteam/` 中的問題、資料與結果) 授權於 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)。若您註明「pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)」即可重新使用，並以相同方式分享您所產生的作品。請參閱 [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` 列出檔案的確切清單。
