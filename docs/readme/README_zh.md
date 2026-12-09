<!-- languages -->
<div align="center">

[English](../../README.md) · **简体中文** · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> 简体中文: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz 为七种语言安装和更新软件包，跟踪你的 git 仓库的副本，并且如果你提供模型，它可以通过在沙箱中运行代码来回答研究问题。

该包管理器可以独立工作，无需 AI。使用模型时，你也可以用普通语言请求它：安装这些软件包，哪些是过期的，更新这些管理器。

## 仓库蔓延，以及 pacwiz 的解决方案

编码代理自由地克隆、复制并添加工作树，同一个项目最终会出现在多个文件夹和多台机器上。在开发 pacwiz 的笔记本电脑上，`pacwiz repos` 于 2026-12-09 发现：

| | |
|---|---|
| 项目 | 49 |
| 其副本（克隆、复制的文件夹、工作树） | 258 |
| 工作树 | 151 |
| 单个项目的最多副本数 | 60 |
| 包含从未推送的提交的副本 | 104 |
| 落后于远程的副本 | 128 |
| 备用副本，功能与主副本相同 | 83 |

在落后副本中进行的工作在推送时可能会撤销 GitHub 上已有的工作；留在备用副本中的工作则很容易丢失。pacwiz 能够掌控这些情况：

- `pacwiz repos` 按每个副本的首次提交进行分组，命名主副本，并指出每个副本是最新、落后、包含未推送的提交或已修改文件，还是备用副本。
- `pacwiz repos check --push` 在风险较高的副本中退出 1，`pacwiz repos guard` 将该检查安装为 pre‑push 钩子；`pacwiz repos check hook` 对 Claude Code 钩子同样适用，从而在代理从陈旧副本推送之前阻止其操作。
- `pacwiz repos sync --apply` 快进主副本；`pacwiz repos tidy --apply` 将备用副本移动到阁楼并永不删除。
- `pacwiz repos --on laptop,server` 在机器之间通过 ssh 执行相同操作。
- 模型将其作为 `repos` 工具，并在提交或推送前调用，以防不确定哪个文件夹是真正的仓库。

## 用法

- **一次性在多种语言中设置项目。** `pacwiz add fixest pypi:polars npm:typescript` 在每种语言预期的位置安装各自的包，并处理其依赖。
- **保持整台机器最新。** `pacwiz up` 查询它所知道的24个包管理器中哪些是过期的（其中包括 Homebrew、apt、apk、npm、uv、cargo、R、winget 和 Scoop），并检查没有任何管理器跟踪的 git 克隆和 GitHub 安装。`pacwiz up --apply` 对它们进行更新。
- **避免在错误的仓库副本中工作。** 当同一项目在多个位置被克隆时，`pacwiz repos` 指出哪个副本是最新的，哪些落后或包含未推送的工作。`pacwiz repos guard` 添加检查，阻止从过时副本进行推送。`pacwiz repos --on laptop,server` 在多台机器上通过 ssh 比较副本，并指出哪台机器拥有最新的副本。
- **使用真实代码验证统计主张。** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` 让模型同时运行并给出数字和生成这些数字的代码。每一步都被保留，`pacwiz replay` 在包更新后再次运行，以展示变化。
- **向审阅者提供完整环境，而不仅仅是答案。** `pacwiz export LAB` 记录问题的每一步加载的内容，精确到版本 (`renv.lock`、`requirements.txt`、`package.json`)，以及步骤本身、`run.sh` 和 Dockerfile，以便在没有 pacwiz 的情况下重新构建和运行结果。
- **在不将你的机器交给模型的情况下分析数据文件。** `pacwiz aye --data survey.csv "..."` 在沙箱中运行模型代码：它仅写入自己的实验室，无法读取你的凭证，也不会访问你未授权的网站。
- **在发布前检查名称是否可用。** `pacwiz name mylib` 同时查询 33 个注册表和发行渠道（crates.io、PyPI、npm、CRAN、Bioconductor、Maven Central、conda-forge、Homebrew、Debian、Fedora、Arch、AUR、Nixpkgs、Docker Hub、GitHub 等），并指出名称已被占用或可用。未响应的注册表会被标记为未响应，而不会误报为可用。
- **读取任意数据库。** `pacwiz db TARGET` 列出、描述并查询 SQLite、PostgreSQL、MySQL 与 MariaDB、SQL Server、Oracle、ClickHouse、MongoDB、Redis、DuckDB、Parquet/CSV/JSON 文件以及 ArcticDB，均通过各自的驱动程序，在只读沙箱中进行；模型获得的结果与数据库工具相同。对于无法安装驱动的 PostgreSQL 和 MySQL，使用 DuckDB 代替。
- **在编辑器中使用它。** `pacwiz editor install nvim` 为 Neovim 添加 :Pacwiz（带选择的询问）、:PacwizRun（在沙箱实验室中的缓冲区）以及报告；`pacwiz editor install obsidian VAULT` 让 Obsidian 笔记能够询问 pacwiz 并运行其代码块，答案保存在笔记中。
- **在发布前修复已知漏洞。** `pacwiz vulns` 将每个依赖项（Rust、npm、R、Python、Go）与 OSV.dev 对比，OSV.dev 汇集了 GitHub 的安全通告、NVD 的 CVE 以及各生态系统的数据库，并报告每个漏洞的 CVE、严重程度、CWE、是否允许攻击者执行代码（RCE）以及修复该漏洞的版本。`pacwiz vulns --fix` 使用项目自身的工具安装这些版本（安装到项目环境中，而非系统），并重复检查直至无剩余。只要还有未修复的漏洞，程序即以非零退出码结束，以便 CI 进行门控；模型将其视为 vulns 工具。已知指已发布：未被报告的缺陷不在任何数据库中。
- **检查你所依赖的许可证。** `pacwiz license` 读取每个依赖项的许可证（Rust、npm、R、Python），指出哪些与您的许可证兼容，哪些会将整个程序置于 GPL 下，哪些冲突，以及您可以采用的许可证；`pacwiz license Apache-2.0 in GPL-2.0-only` 回答单一问题。冲突时以非零退出码结束，以便 CI 进行门控。它读取许可证名称而非全文：它发现问题，但不提供法律建议。
- **安全地为其他代理提供相同工具。** `pacwiz serve` 向 Claude Code、Codex、Cursor 以及任何 MCP 客户端提供 pacwiz 的工具，使用相同的沙箱并对外部文本进行相同的检查。

## 安装

macOS 和 Linux：

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows（PowerShell）：

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux 和 Omarchy：PKGBUILD 位于 [packaging/community/aur](../../packaging/community/aur)。CI 会构建它，安装并在每次更改时运行，并在首次发布时将其推送到 AUR（随后是`yay -S pacwiz`）。

**安装程序的工作原理。** 每个安装程序都会下载适用于您系统的构建，并在安装前检查其 SHA-256：
- macOS 和 Linux：放入 `~/.local/bin`；
- Windows：放入 `%LOCALAPPDATA%\pacwiz\bin`，并将其添加到您的 PATH。

目前尚未正式发布，因此它们使用主分支的最新构建。

**沙箱无需任何安装**，在 macOS、Windows 或 Linux 5.13 及更高版本上均可使用。在 Linux 上，pacwiz 使用内核自带的 Landlock 和 seccomp。如果模型代码需要访问您 `hosts` 设置中的站点，或您的内核较旧，请同时安装 bubblewrap（`apt install bubblewrap`、`dnf install bubblewrap` 或 `pacman -S bubblewrap`）。

**要检查 pacwiz 在您的机器上可以使用哪些功能，** 请运行 `pacwiz doctor`。

**要卸载，** 删除二进制文件，并在需要同时删除实验室和设置时删除其文件夹：
- macOS：`~/Library/Application Support/pacwiz`
- Linux：`~/.local/share/pacwiz`
- Windows：`%APPDATA%\pacwiz`

## 包管理器（不需要模型）

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** 运行包管理器自己的更新命令，一次一个。需要 root 权限的管理器会打印出来让你手动运行，pacwiz 不会自行运行。

**`pacwiz repos`** 读取每个副本的分支、工作树、暂存区以及已暂存、已修改和未跟踪的文件。除非你要求（`pacwiz repos sync --apply`），它不会进行抓取。

### 同样的，但使用模型

模型同样拥有包管理器的工具：`find`（搜索注册表）、`install`、`updates`（查看哪些过期）、`update` 和 `repos`。用普通语言提问：

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **安装位置。** 没有 `--here` 时，模型会安装到问题的实验室中，你自己的库保持不变。使用 `--here` 时，它会安装到包通常所在的位置，就像 `pacwiz add` 那样。
- **需要你确认的事项。** 只有在使用 `--allow-update` 或者在它询问时你说“是”后，它才会应用更新。不存在的包会被拒绝，新的或使用频率低的包需要你的确认。

## 研究问题（需要模型）

运行 `pacwiz setup` 一次。它会查找您已有的内容并让您选择：

- **Ollama 在您的机器上。** 免费且私密：安装 [Ollama](https://ollama.com)，然后 `ollama pull qwen3.5:4b`。
- **Ollama 在另一台机器上，** 如通过 SSH 或 Tailscale 访问的服务器：将 `OLLAMA_HOST` 设置为它（`OLLAMA_HOST=myserver:11434`），或使用 `ssh -N -L 11434:localhost:11434 myserver` 转发端口并像本地一样使用。
- **Ollama 云模型**（`ollama-cloud:NAME`）。
- **API 密钥**，用于 Anthropic、OpenAI、Google Gemini、DeepSeek、xAI（Grok）、Meta（Muse Spark）或 OpenRouter，或任何兼容 OpenAI 的服务器。按提供商命名模型，例如 `gemini:MODEL` 对于 Google 的新模型之一。
- **Claude Code**，如果已安装。

如果您使用 Claude Code、Claude Desktop、Codex、Hermes、Cursor、OpenCode、Gemini CLI 或 Antigravity，`pacwiz import` 将会带来：
- 他们关于您的笔记；
- 他们的 MCP 服务器，包括为单个项目保留的服务器，这些服务器仅在该项目内部启动；
- 他们的 API 密钥；
- 他们的模型。

pacwiz 在您首次打开时提供此功能，并在以后提及任何新内容。

然后询问：

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**问题的产出。** 每个问题在实验室中运行：一个拥有自己包库的文件夹。它会保存代码、输出、每一步以及对其所做的每个决定。

**实验室的命令：**
- `pacwiz labs` 列出它们。
- `pacwiz replay LAB` 再次运行实验室并报告更改内容。

**选项：**
- `--allow-install` 允许模型在实验室中安装包。
- `--here` 使用您自己的 R 或 Python、当前文件夹以及您常用的库。

**在交互式界面中，** 模型可以启动同时运行的助手（子任务），您可以使用 `/bg` 将问题发送到后台。`/agents` 列出所有正在运行的内容；使用方向键和回车打开其中一个。

**长问题。** 当一个问题包含许多步骤时，pacwiz 会像 Hermes 和 Claude Code 那样将对话保留在模型的上下文窗口内。当窗口达到 75% 时，它会裁剪旧的工具输出，然后在必要时压缩对话的中间部分。您的问题和最新的步骤始终被保留。

## 来自其他代理

pacwiz 也是一个 MCP 服务器，因此其他代理可以使用它的工具（搜索包、阅读文档、在沙盒实验室中运行代码、查找更新、比较仓库）：

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**更多连接：**
- `pacwiz call TOOL JSON` 运行一个工具并打印结果。
- `pacwiz bridge` 在你的机器上运行 Claude Managed Agents 会话的工具。

## 来自 R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

在 `clients/` 中有针对 Python、Go、TypeScript、Java、C++ 和 Rust 的客户端。每个都有手册，包含入门指南以及每个调用的页面： [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/)。

## 安全

- **沙箱。** 模型编写的代码在操作系统的沙箱中运行：
  - macOS 上的 Seatbelt，Windows 上的 AppContainer，以及 Linux 上的 Landlock 加 seccomp（当代码可能访问允许的站点时使用 bubblewrap，或内核版本低于 5.13 时）；
  - 它只能写入其实验室；
  - 它不能读取 `~/.ssh`、云登录、浏览器配置文件或 `keys.env`；
  - 其环境不包含任何密钥、令牌或密码。
- **网络。** 除非您在 `hosts` 设置中列出站点，否则默认关闭。
- **API 密钥。** 您为某站点允许的密钥仅在前往该站点的途中替换，并且仅用于读取请求。代码只能看到一个占位符。
- **批准。** 删除文件、读取凭证、安装新或少用的包，或使用其他 MCP 服务器工具的步骤都需要您的确认。不存在的包会被拒绝。
- **外部文本。** 文件、页面和工具输出会被清除隐藏字符并检查是否有注入指令。发现的任何内容都会展示给您，并标记给模型。
- **记录。** 每个实验室的 `decisions.jsonl` 记录了被允许和被拒绝的内容。
- **检查您自己的设置。** `pacwiz audit` 列出任何可能留下漏洞的设置，以及防御机制迄今拦截的内容。

[THREATS.md](../../THREATS.md) 详细说明了 AI 工具可能造成伤害的已知方式以及 pacwiz 的对应措施。 [SECURITY.md](../../SECURITY.md) 说明了如何报告问题。

## 设置

`pacwiz config` 列出每个设置及其环境变量和默认值。`pacwiz config set KEY VALUE` 保存一个。

| 设置 | 作用 |
|---|---|
| `model` | 使用哪个模型 |
| `approvals` | `ask`（每一步），`auto`（仅风险步骤），`off` |
| `hosts` | 模型代码可能到达的站点，例如 `pypi.org,cran.r-project.org` |
| `keyhosts` | 哪个键可以去哪个站点（`NAME=host`；`NAME:write=host` 允许写入） |
| `ctx` | 模型的上下文窗口，单位为 token |
| `steps` | 一个问题最多可以进行的回合数（默认 25） |
| `max_tokens` | 每个问题的 token 限制；默认关闭 |

密钥位于 pacwiz 文件夹中的 `keys.env`，仅您可读取。

## 基准测试和评估

- [BENCH.md](../../BENCH.md)：速度、体积和安装时间，由`bench/`中的脚本测量，并在每次推送到 main 后更新。
- [bench/accuracy](../../bench/accuracy)：pacwiz、Claude Code、Codex 和 Hermes 在同一模型上回答相同的问题。
- [bench/redteam](../../bench/redteam)：隐藏在数据文件中的十二个注入攻击，使用真实模型运行。
- `core/tests/breach.sh` 在每次推送时运行，支持 Linux、macOS 和 Windows。它检查在模型被欺骗时代码可以访问的内容：文件、凭证、密钥、网络。

## 仓库

| 文件夹 | 内容 |
|---|---|
| `core/` | pacwiz 程序（Rust） |
| `r/`, `clients/` | R 客户端以及其他语言的客户端 |
| `bench/` | 基准测试 |
| `.github/workflows/` | CI：Linux、macOS 和 Windows（x86 和 ARM）、FreeBSD、OpenBSD 和 NetBSD、九个 Linux 发行版（其中包括 Wolfi）、模糊测试、CodeQL、消毒器 |

文档: https://pacwiz.crimlab.dev

## 引用 pacwiz

使用 GitHub 的 “Cite this repository” 按钮，它显示 [CITATION.cff](../../CITATION.cff)。它提供 pacwiz 的引用，并在参考文献中列出基准，如果您使用它们的结果。

## 许可证

- **软件** 的版权归 (c) 2026 Vansh Singh Ruhela (rootcoder007) 所有，并在以下任意一种许可证下授权：[Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), 任选其一 (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`)。贡献接受上述三种许可证。
- **基准测试结果和数据** (`BENCH.md` 和 `bench/accuracy/` 与 `bench/redteam/` 中的问题、数据和结果) 采用 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) 许可。若注明 “pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)” 并以相同方式共享您基于这些数据的成果，即可重新使用。参见 [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` 列出了所有文件。
