<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · **日本語** · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> 日本語: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 4097a604fa9c9b70 -->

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

pacwiz は 7 つの言語のパッケージをインストールおよび更新し、git リポジトリのコピーを追跡し、モデルを与えるとサンドボックス内でコードを実行して研究質問に答えます。

このパッケージマネージャーは AI なしで単独で動作します。モデルがあれば、平易な言葉で指示できます：これらのパッケージをインストール、何が古いか、これらのマネージャーを更新、など。

## リポジトリの散在と pacwiz が行うこと

コーディングエージェントは自由にクローンやコピー、ワークツリーの追加を行うため、同じプロジェクトが多数のフォルダーや複数のマシンに存在するようになります。pacwiz が開発されているラップトップ上で、`pacwiz repos` が 2026-12-09 に見つかりました:

| | |
|---|---|
| プロジェクト | 49 |
| それらのコピー（クローン、コピーされたフォルダー、ワークツリー） | 258 |
| ワークツリー | 151 |
| 1つのプロジェクトの最大コピー数 | 60 |
| プッシュされなかったコミットを保持するコピー | 104 |
| リモートより遅れているコピー | 128 |
| 余分なコピー（メインが欠いているものが何もない） | 83 |

- `pacwiz repos` は各コピーを最初のコミットでグループ化し、メインのものに名前を付け、各コピーが現在か、遅れているか、プッシュされていないコミットや変更されたファイルを保持しているか、あるいは余分かを示します。
- `pacwiz repos check --push` はプッシュがリスクのあるコピーでステータス 1 で終了し、`pacwiz repos guard` はそのチェックを pre‑push フックとしてインストールします。`pacwiz repos check hook` は Claude Code フック用に同様の動作を行い、エージェントが古いコピーからプッシュしようとする前に停止させます。
- `pacwiz repos sync --apply` はメインのコピーを fast‑forward し、`pacwiz repos tidy --apply` は余分なコピーを attic に移動し、決して削除しません。
- `pacwiz repos --on laptop,server` はマシン間で同様の操作を ssh 経由で行います。
- モデルはこれを `repos` ツールとして持ち、どのフォルダーが実際のリポジトリか不明なときにコミットやプッシュの前に呼び出します。

## 用途

- **一度に複数の言語でプロジェクトをセットアップする。** `pacwiz add fixest pypi:polars npm:typescript` は各言語が期待する場所に各パッケージをインストールし、依存関係も同時に処理します。
- **マシン全体を最新の状態に保つ。** `pacwiz up` は、認識している24のパッケージマネージャ（Homebrew、apt、apk、npm、uv、cargo、R、winget、Scoop など）に対し、何が古くなっているかを問い合わせ、さらにマネージャが追跡しない git クローンや GitHub インストールもチェックします。 `pacwiz up --apply` はそれらを更新します。
- **リポジトリの誤ったコピーで作業するのを防ぐ。** 同じプロジェクトが複数箇所にクローンされている場合、`pacwiz repos` はどのコピーが最新で、どれが遅れているか、または未プッシュの作業があるかを示します。 `pacwiz repos guard` は、古いコピーからのプッシュを阻止するチェックを追加します。 `pacwiz repos --on laptop,server` は、ssh 経由で複数マシン上のコピーを比較し、どのマシンが最も新しいかを示します。
- **実際のコードで統計的主張を検証する。** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` はモデルを実行し、数値とそれを生成したコードで回答します。すべてのステップが保持され、`pacwiz replay` はパッケージ更新後に再実行して何が変わったかを示します。
- **レビュアーに回答だけでなく環境も提供する。** `pacwiz export LAB` は質問の各ステップでロードされた内容を、正確なバージョン（`renv.lock`、`requirements.txt`、`package.json`）とともに記録し、ステップ自体、`run.sh`、そして Dockerfile を出力します。これにより、pacwiz を使わずに結果を再構築・再実行できます。
- **マシンをモデルに渡さずにデータファイルを解析する。** `pacwiz aye --data survey.csv "..."` はモデルのコードをサンドボックスで実行します。書き込みは自身のラボに限定され、資格情報を読むことはできず、許可していないウェブサイトにもアクセスしません。
- **公開前に名前をチェックする。** `pacwiz name mylib` は 33 のレジストリとディストリビューション（crates.io、PyPI、npm、CRAN、Bioconductor、Maven Central、conda-forge、Homebrew、Debian、Fedora、Arch、AUR、Nixpkgs、Docker Hub、GitHub など）に同時に問い合わせ、名前が使用中か空きかを示します。応答しないレジストリは「未回答」として報告され、決して空きとは扱われません。
- **あらゆるデータベースを読み取る。** `pacwiz db TARGET` は SQLite、PostgreSQL、MySQL、MariaDB、SQL Server、Oracle、ClickHouse、MongoDB、Redis、DuckDB、Parquet/CSV/JSON ファイル、ArcticDB をそれぞれ専用ドライバで一覧表示、説明、クエリ実行します。すべて読み取り専用でサンドボックス内です；モデルはデータベースツールと同じ結果を得ます。DuckDB は、ドライバがインストールできない PostgreSQL や MySQL の代替として機能します。
- **エディタから利用する。** `pacwiz editor install nvim` は Neovim に :Pacwiz（選択付きで質問）、:PacwizRun（サンドボックス化されたラボ内のバッファ）およびレポート機能を追加します。`pacwiz editor install obsidian VAULT` は Obsidian のノートから pacwiz に質問し、コードブロックを実行でき、回答はノート内に保持されます。
- **出荷前に既知の脆弱性を修正する。** `pacwiz vulns` はすべての依存関係（Rust、npm、R、Python、Go）を OSV.dev と照合し、GitHub のアドバイザリ、NVD の CVE、各エコシステムのデータベースを集約して、CVE、深刻度、CWE、攻撃者がコード実行できるか（RCE）および修正バージョンを報告します。`pacwiz vulns --fix` はプロジェクト固有のツールでそれらのバージョンをインストール（プロジェクト環境内、システム全体ではなく）し、残りがなくなるまで再チェックします。残っている間は非ゼロで終了し、CI がゲートとして利用できます；モデルはこれを vulns ツールとして扱います。Known は公開済みを意味し、未報告の欠陥はデータベースに含まれません。
- **依存しているライセンスをチェックする。** `pacwiz license` はすべての依存関係（Rust、npm、R、Python）のライセンスを読み取り、あなたのライセンスと合致するもの、GPL に引き込むもの、衝突するもの、取得可能なライセンスを示します。`pacwiz license Apache-2.0 in GPL-2.0-only` は単一の質問に答えます。衝突がある場合は非ゼロで終了し、CI がゲートとして利用できます。ライセンス名のみを読み取り、本文は読みません：質問を見つけますが、法的助言ではありません。
- **他のエージェントにも安全に同じツールを提供する。** `pacwiz serve` は Claude Code、Codex、Cursor、任意の MCP クライアントに pacwiz のツールを提供し、同じサンドボックスと外部テキストに対する同様のチェックを行います。逆に、`pacwiz mcp add rea` は pacwiz のモデルに [REA](https://github.com/morluto/rea) のリバースエンジニアリングツール、`pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) の 3D モデリングを提供します；任意の MCP サーバーも同様に追加可能です。

## 要件

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc or musl)、macOS (Apple silicon、Intel)、Windows (x86_64、arm64)：ビルド済み。FreeBSD、OpenBSD、NetBSD：インストーラがソースからビルド（CI が3つすべてをビルド・テスト）。 |
| **Sandbox** | macOS (Seatbelt)、Windows (AppContainer)、Linux 5.13 以降 (Landlock と seccomp) ではインストール不要。Linux では、モデルコードが `hosts` 設定のサイトにアクセスする必要がある場合や、カーネルが古い場合に bubblewrap も必要です。Windows では、許可されたサイトにアクセスするために一度だけループバック例外が必要で、管理者権限が必要です。 |
| **A model** (only for questions) | Ollama（ローカルまたは別マシン）、または Anthropic、OpenAI、Google Gemini、DeepSeek、xAI Grok、Meta Muse、OpenRouter の API キー、あるいは Claude Code。パッケージマネージャー `repos`、`name`、`license`、`vulns`、`db` は不要です。 |
| **Languages** (only those you use) | R 4.1+；Python 3.9+（uv を使うとインストールが速くなります）；Node.js 22.6+（TypeScript は 22.6 からネイティブ実行可能）；Go；Rust；Java（プロキシエージェント用の JDK）；Ruby。`git` は `pacwiz repos` 用、`ssh` は `--on` 用。 |
| **Clients** | R 4.1+、Python 3.9+、Node.js 22.6+、Go 1.26+、Java 11+、C++17、Rust 1.80+、Ruby 3.1+、.NET 8+、それぞれ `PATH` 上の pacwiz プログラム付き。 |
| **Building from source** | Rust 1.88+（`cargo`）、および `git` またはダウンロードツール。 |

`pacwiz doctor` はマシン上で見つかったものを示します。

## インストール

macOS と Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl がない？ wget（busybox のものも可）でも同様で、インストーラは wget でダウンロードします:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows（PowerShell）:

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd` から、またはスクリプトがパイプから実行できない場合（`curl.exe` は Windows 10 以降に同梱）:

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**ダウンロードツールを全く使わずに手動で:** ブラウザで [最新ビルド](https://github.com/rootcoder007/pacwiz/releases/tag/dev) (`pacwiz-linux-x86_64`、`pacwiz-macos-aarch64`、`pacwiz-windows-x86_64.exe` など) を取得し、その `.sha256` を入手し、検証します（`sha256sum pacwiz-linux-x86_64`、macOS では `shasum -a 256`、Windows では `Get-FileHash`）、実行可能にします（`chmod +x`）そして `PATH` に `pacwiz` として配置します。各ファイルには `cosign verify-blob` 用の Sigstore バンドル（`.sigstore.json`）もあります。

**ソースから**（Rust 1.88 以上）: `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`。

Arch Linux と Omarchy: PKGBUILD は [packaging/community/aur](../../packaging/community/aur)] にあります。CI がビルドし、インストールし、変更があるたびに実行します。

**インストーラの動作** 各インストーラはシステム用ビルドをダウンロードし、インストール前に SHA-256 を検証します:
- macOS と Linux: `~/.local/bin` に配置;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` に配置し、PATH に追加します。

まだリリースはありません。そのためメインブランチの最新ビルドを使用します。

**サンドボックスは macOS、Windows、Linux 5.13 以降で何もインストールする必要がありません。** Linux では pacwiz がカーネルの Landlock と seccomp を使用します。モデルコードが `hosts` 設定内のサイトに到達できるように、またはカーネルが古い場合は bubblewrap もインストールしてください（`apt install bubblewrap`、`dnf install bubblewrap`、`pacman -S bubblewrap`）。

**pacwiz がマシンで使用できるものを確認するには**、`pacwiz doctor` を実行します。

**アンインストールするには**、バイナリを削除し、ラボや設定も削除したい場合はフォルダも削除します:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## 最初のリリース後

まだ何も公開されていません。各リリースは、このリポジトリのリリースワークフロー（`release.yml`、`publish.yml`、それぞれがリリース前にすべてのチャネルでドライランを行います）から、以下の場所へ配布されます：

| 場所 | 内容 | インストール方法 |
|---|---|---|
| GitHub Releases | すべてのシステム向けプログラム、SHA-256、Sigstore 署名、SBOM、SLSA プロビナンス付き | 上記のインストーラ |
| Homebrew | プログラム（tap `rootcoder007/pacwiz`） | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | プログラムと Rust クライアント | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python クライアント | `pip install pacwiz` |
| npm | TypeScript クライアント | `npm install pacwiz` |
| Go | Go クライアント（タグ `clients/go/vX.Y.Z`） | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java クライアント | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby クライアント | `gem install pacwiz` |
| NuGet | .NET クライアント | `dotnet add package Pacwiz` |
| r-universe, then CRAN | R クライアント | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi イメージ | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux、Omarchy | `yay -S pacwiz` |
| COPR | Fedora、EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE、Debian、Ubuntu | build.opensuse.org 上のリポジトリ |
| Scoop, winget | Windows（マニフェストは `publish.yml` によって作成され、リリース時に送信されます） | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux（パッケージは準備中で、noqtis のものと同様に crimlab.dev と noqtis.dev の T2 ミラー用です） | `t2 install pacwiz` |

## パッケージマネージャー（モデル不要）

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** はパッケージマネージャー自身の更新コマンドを1つずつ実行します。root が必要なマネージャーは実行用に表示されますが、pacwiz が実行することはありません。

**`pacwiz repos`** は各コピーのブランチ、ワークツリー、スタッシュ、ステージされたファイル、変更されたファイル、未追跡ファイルを読み取ります。`pacwiz repos sync --apply` を除き、要求しない限りフェッチは行いません。

### 同様、モデルありの場合

モデルにもパッケージマネージャーのツールがあり、`find`（レジストリ検索）、`install`、`updates`（何が古いか）、`update`、`repos` が利用できます。平易な言葉で質問してください：

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **インストール先**。`--here` が無い場合、モデルは質問のラボにインストールし、あなたのライブラリはそのまま残ります。`--here` を使用すると、`pacwiz add` が行うように、パッケージが通常置かれる場所にインストールされます。
- **何が確認を必要とするか**。`--allow-update` がある場合、または質問されたときにあなたが「はい」と答えた後にのみ更新を適用します。存在しないパッケージは拒否され、新規または使用頻度の低いパッケージはあなたの「はい」が必要です。

## 研究質問（モデルが必要）

`pacwiz setup` を一度実行します。既に持っているものを探し、選択できるようにします：

- **お使いのマシン上の Ollama**。無料でプライベート: インストール [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`。
- **別のマシン上の Ollama**、たとえば SSH や Tailscale でアクセスできるサーバー: `OLLAMA_HOST` をそれに設定 (`OLLAMA_HOST=myserver:11434`)、または `ssh -N -L 11434:localhost:11434 myserver` でポートを転送し、ローカルのように使用します。
- **Ollama クラウドモデル** (`ollama-cloud:NAME`)。
- **API キー**（Anthropic、OpenAI、Google Gemini、DeepSeek、xAI（Grok）、Meta（Muse Spark）または OpenRouter、あるいは任意の OpenAI 互換サーバー用）。プロバイダー名でモデルを命名し、たとえば Google の新しいモデルの一つは `gemini:MODEL` とします。
- **Claude Code**、インストールされている場合。

Claude Code、Claude Desktop、Codex、Hermes、Cursor、OpenCode、Gemini CLI、または Antigravity を使用している場合、`pacwiz import` が以下を引き継ぎます：
- あなたに関するメモ；
- それらの MCP サーバー（1つのプロジェクト用に保持され、そのプロジェクト内でのみ起動するサーバーを含む）；
- それらの API キー；
- それらのモデル。

pacwiz は初めて開くときにこれを提供し、後で新しいものがあれば通知します。

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**質問が生成するもの。** 各質問はラボで実行されます：独自のパッケージライブラリを持つフォルダーです。コード、出力、すべてのステップ、そしてそれに関するすべての決定が保存されます。

**ラボ用コマンド:**
- `pacwiz labs` がそれらを一覧表示します。
- `pacwiz replay LAB` がラボを再実行し、変更点を報告します。

**オプション:**
- `--allow-install` がモデルにラボ内へパッケージをインストールさせます。
- `--here` が自分の R または Python、現在のフォルダー、普段使っているライブラリを使用します。

**インタラクティブ画面では、** モデルは同時に実行されるヘルパー（サブタスク）を開始でき、`/bg` で質問をバックグラウンドに送ることができます。`/agents` が実行中のすべてを一覧表示し、矢印キーと Enter でそれらを開きます。

**長い質問。** 質問に多くのステップがある場合、pacwiz は Hermes や Claude Code と同様に、会話をモデルのコンテキストウィンドウ内に保持します。ウィンドウの 75% に達すると古いツール出力を削除し、必要に応じて会話の中間部分を要約します。質問と最新のステップは常に保持されます。

## 他のエージェントから

pacwiz は MCP サーバーでもあるため、他のエージェントはそのツール（パッケージ検索、ドキュメント閲覧、サンドボックスラボでのコード実行、アップデートの確認、リポジトリの比較）を使用できます：

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**さらに接続:**
- `pacwiz call TOOL JSON` は 1 つのツールを実行し、結果を出力します。
- `pacwiz bridge` は、あなたのマシン上で Claude Managed Agents セッションのツールを実行します。

## Rから

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

remotesやpakを使わずに、ベースRだけで実行できます:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/`にはPython、Go、TypeScript、Java、C++、Rust、Ruby、.NET向けのクライアントがあります。各クライアントにはマニュアルがあり、入門ガイドと各呼び出しごとのページが用意されています: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Safety

モデルは間違えることがあり、読んだテキストに騙されることがあります。pacwiz はどちらの場合でもコードができることを制限します。

- **The sandbox.** モデルが書くコードはオペレーティングシステムのサンドボックス内で実行されます:
  - macOS ではシートベルト、Windows では AppContainer、Linux では seccomp を伴う Landlock（コードが許可されたサイトに到達する可能性がある場合やカーネルが 5.13 未満の場合は bubblewrap）;
  - ラボ内にしか書き込めません;
  - `~/.ssh`、クラウドログイン、ブラウザプロファイル、または `keys.env` を読むことはできません;
  - 環境にはキー、トークン、パスワードが含まれていません。
- **The network.** `hosts` 設定でサイトをリストアップしない限りオフです。
- **API keys.** サイト用に許可したキーは、そのサイトへ向かう途中でのみ差し替えられ、読み取りリクエストにだけ使用されます。コードは代替キーを見るだけです。
- **Approvals.** ファイル削除、認証情報の読み取り、新規またはあまり使用されていないパッケージのインストール、他の MCP サーバーのツール使用などのステップは、あなたの「はい」の確認が必要です。存在しないパッケージは拒否されます。
- **Text from outside.** ファイル、ページ、ツールの出力は隠し文字が除去され、注入された指示がないかチェックされます。見つかったものはあなたに表示され、モデル用にマークされます。
- **The record.** 各ラボの `decisions.jsonl` が許可されたものと拒否されたものを記録します。
- **Checking your own setup.** `pacwiz audit` は開口部が残っている設定と、これまでに防御が止めた内容を一覧します。

[THREATS.md](../../THREATS.md) は AI ツールが害を及ぼす可能性のある既知の方法と pacwiz の対策を解説しています。 [SECURITY.md](../../SECURITY.md) は問題の報告方法を示しています。

## 設定

`pacwiz config` は、すべての設定とその環境変数、デフォルトを一覧表示します。 `pacwiz config set KEY VALUE` は1つ保存します。

| 設定 | 何をするか |
|---|---|
| `model` | どのモデルを使用するか |
| `approvals` | `ask`（すべてのステップ）、`auto`（リスクのあるステップのみ）、`off` |
| `hosts` | モデルコードが到達し得るサイト、例として`pypi.org,cran.r-project.org` |
| `keyhosts` | どのキーがどのサイトに行くか（`NAME=host`; `NAME:write=host` が書き込みを許可） |
| `ctx` | モデルのコンテキストウィンドウ（トークン数） |
| `steps` | 質問が取る最大ターン数（デフォルトは25） |
| `max_tokens` | 質問ごとのトークン上限；デフォルトではオフ |

キーは pacwiz のフォルダー内の `keys.env` に保存され、あなたのみが読み取れます。

## ベンチマークとテスト

- [BENCH.md](../../BENCH.md): 速度、サイズ、インストール時間を、`bench/` のスクリプトで測定し、main へのプッシュごとに更新します。
- [bench/accuracy](../../bench/accuracy): pacwiz、Claude Code、Codex、Hermes が同じモデルで同じ質問に回答します。
- [bench/redteam](../../bench/redteam): データファイルに隠された12件のインジェクション攻撃を、実際のモデルで実行します。
- `core/tests/breach.sh` は各プッシュ時に、Linux、macOS、Windows で実行されます。モデルが騙された場合にコードが到達できるもの（ファイル、認証情報、キー、ネットワーク）をチェックします。

## Repository

| Folder | Contents |
|---|---|
| `core/` | pacwiz プログラム (Rust) |
| `r/`, `clients/` | R クライアントと他の言語用クライアント |
| `bench/` | ベンチマーク |
| `.github/workflows/` | CI: Linux、macOS、Windows（x86 と ARM 上）、FreeBSD、OpenBSD、NetBSD、9 つの Linux ディストリビューション（Wolfi を含む）、ファジング、CodeQL、サニタイザ |

ドキュメント: https://pacwiz.crimlab.dev

## Citing pacwiz

GitHub の「Cite this repository」ボタンを使用してください。このボタンは [CITATION.cff](../../CITATION.cff). を読み取ります。pacwiz の引用情報を提供し、結果を使用する場合は、その参照にベンチマークが一覧表示されます。

## ライセンス

- **The software** は (c) 2026 Vansh Singh Ruhela (rootcoder007) の著作権であり、[Apache License 2.0](../../LICENSE-APACHE)、[BSD 3-Clause License](../../LICENSE-BSD)、または [MIT License](../../LICENSE-MIT) のいずれかでライセンスされます (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`)。貢献はすべて 3 つのライセンスの下で受け入れられます。
- **The benchmark results and data** (`BENCH.md` と `bench/accuracy/` および `bench/redteam/` の質問、データ、結果) は [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) の下でライセンスされています。 "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" とクレジットすれば再利用でき、同様に作成物を共有できます。 [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` はファイルを正確に一覧しています。
