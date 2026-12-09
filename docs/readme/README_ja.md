<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · **日本語** · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> 日本語: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source bdf8150fdd22c509 -->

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
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

pacwiz は 7 つの言語のパッケージをインストールおよび更新し、git リポジトリのコピーを追跡し、モデルを提供すれば、サンドボックス内でコードを実行して研究質問に答えます。

このパッケージマネージャーは AI なしで単独で動作します。モデルを使用すれば、平易な言葉でも指示できます：これらのパッケージをインストール、何が古くなっているか、これらのマネージャーを更新、など。

## Repository sprawl, and what pacwiz does about it

Coding agents clone, copy and add worktrees freely, and the same project ends up in many folders and on several machines. On the laptop pacwiz is developed on, `pacwiz repos` found, on 2026-12-09:

| | |
|---|---|
| プロジェクト | 49 |
| それらのコピー（クローン、コピーされたフォルダー、ワークツリー） | 258 |
| ワークツリー | 151 |
| 1つのプロジェクトの最大コピー数 | 60 |
| プッシュされなかったコミットを保持するコピー | 104 |
| リモートより遅れているコピー | 128 |
| 余分なコピー（メインに欠けているものが何もない） | 83 |

Work done in a copy that is behind can undo, on push, work already on GitHub; work left in a spare copy is easy to lose. pacwiz keeps this in hand:

- `pacwiz repos` は各コピーを最初のコミットでグループ化し、メインのものに名前を付け、各コピーが現在か、遅れているか、プッシュされていないコミットや変更されたファイルを保持しているか、余分かを示す。
- `pacwiz repos check --push` はプッシュが危険なコピーでステータス 1 で終了し、`pacwiz repos guard` はそのチェックを pre‑push フックとしてインストールする。`pacwiz repos check hook` は Claude Code フック用に同様の動作を行い、エージェントが古いコピーからプッシュしようとしたときに停止させる。
- `pacwiz repos sync --apply` はメインのコピーを fast‑forward し、`pacwiz repos tidy --apply` は余分なコピーを attic に移動し、決して削除しない。
- `pacwiz repos --on laptop,server` は SSH 経由でマシン間でも同様の処理を行う。
- モデルはこれを `repos` ツールとして持ち、どのフォルダーが実際のリポジトリか不明なときにコミットやプッシュの前に呼び出す。

## Usages

- **Set up a project in several languages at once.** `pacwiz add fixest pypi:polars npm:typescript` は各言語が期待する場所にパッケージをインストールし、依存関係も同時に解決します。  
- **Keep a whole machine up to date.** `pacwiz up` は、Pacwiz が認識している 24 のパッケージマネージャ（Homebrew、apt、apk、npm、uv、cargo、R、winget、Scoop など）に対して何が古くなっているかを問い合わせ、git クローンや GitHub からのインストール（どのマネージャでも追跡できないもの）もチェックします。`pacwiz up --apply` がそれらを更新します。  
- **Stop working in the wrong copy of a repository.** 同じプロジェクトが複数の場所にクローンされている場合、`pacwiz repos` がどのコピーが最新で、どれが遅れているか、未プッシュの作業があるかを示します。`pacwiz repos guard` は古いコピーからのプッシュを防止するチェックを追加します。`pacwiz repos --on laptop,server` は ssh 経由で複数マシン上のコピーを比較し、どのマシンが最も新しいかを教えます。  
- **Check a statistical claim with real code.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` はモデルを実行し、数値とそれを生成したコードを回答します。すべてのステップが保持され、`pacwiz replay` はパッケージ更新後に再実行して何が変わったかを示します。  
- **Hand a reviewer the environment, not just the answer.** `pacwiz export LAB` は質問の各ステップでロードされたもの、正確なバージョン（`renv.lock`、`requirements.txt`、`package.json`）、ステップ自体、`run.sh`、そして Dockerfile を書き出し、結果を pacwiz なしで再構築・再実行できるようにします。  
- **Analyse a data file without handing your machine to a model.** `pacwiz aye --data survey.csv "..."` はモデルのコードをサンドボックス内で実行します。ラボにだけ書き込み、資格情報は読めず、許可していないウェブサイトにもアクセスできません。  
- **Check a name before you publish.** `pacwiz name mylib` は 33 のレジストリとディストリビューション（crates.io、PyPI、npm、CRAN、Bioconductor、Maven Central、conda‑forge、Homebrew、Debian、Fedora、Arch、AUR、Nixpkgs、Docker Hub、GitHub など）に同時に問い合わせ、名前が使用中か空きかを教えます。応答がないレジストリは「未回答」として報告し、決して「空き」とはしません。  
- **Read any database.** `pacwiz db TARGET` は SQLite、PostgreSQL、MySQL、MariaDB、SQL Server、Oracle、ClickHouse、MongoDB、Redis、DuckDB、Parquet/CSV/JSON ファイル、ArcticDB をそれぞれ専用ドライバで読み取り専用かつサンドボックス内で一覧・説明・クエリします。モデルはデータベースツールと同じ結果を得ます。DuckDB は PostgreSQL と MySQL のドライバがインストールできない場合の代替として機能します。  
- **Use it from your editor.** `pacwiz editor install nvim` は Neovim に :Pacwiz（選択付きで質問）、:PacwizRun（サンドボックス化されたラボでバッファ実行）とレポートを追加します。`pacwiz editor install obsidian VAULT` は Obsidian のノートから pacwiz に質問しコードブロックを実行でき、回答はノートに保存されます。  
- **Fix known vulnerabilities before you ship.** `pacwiz vulns` はすべての依存関係（Rust、npm、R、Python、Go）を OSV.dev と照合し、GitHub のアドバイザリ、NVD の CVE、各エコシステムのデータベースを集約した情報を取得、CVE、深刻度、CWE、コード実行リスク（RCE）有無、修正バージョンを報告します。`pacwiz vulns --fix` はプロジェクト固有のツールでそれらのバージョンをインストールし（システム全体ではなくプロジェクト環境に）、再度チェックします。残っているものがある限り非ゼロで終了し、CI がゲートできるようにします。モデルはこの機能を vulns ツールとして扱います。既知とは公開済みを指し、未報告の欠陥はデータベースに含まれません。  
- **Check the licences you depend on.** `pacwiz license` はすべての依存ライセンス（Rust、npm、R、Python）を読み取り、あなたのライセンスと合致するか、GPL に引きずり込まれるか、衝突するか、取得可能なライセンスは何かを示します。`pacwiz license Apache-2.0 in GPL-2.0-only` は 1 つの質問に答え、衝突があれば非ゼロで終了し CI がゲートできます。ライセンス名だけを読み取り、テキスト全文は参照しません。質問を見つけ出すだけで、法的助言ではありません。  
- **Give other agents the same tools, safely.** `pacwiz serve` は Pacwiz のツールを Claude Code、Codex、Cursor、任意の MCP クライアントに提供し、同じサンドボックスと外部テキストに対するチェックを適用します。逆に、`pacwiz mcp add rea` は Pacwiz のモデルに REA](https://github.com/morluto/rea) のリバースエンジニアリングツールと `pacwiz mcp add sculta` Sculta](https://github.com/wrong-nebula/sculta) の 3D モデリングツールを提供し、任意の MCP サーバーに同様に追加できます。

## 要件

| | |
|---|---|
| **システム** | Linux（x86_64、aarch64；glibc または musl）、macOS（Apple silicon、Intel）、Windows（x86_64、arm64）：ビルド済み。FreeBSD、OpenBSD、NetBSD：インストーラがソースからビルド（CI が 3 つすべてをビルド・テスト）。 |
| **サンドボックス** | macOS（Seatbelt）、Windows（AppContainer）または Linux 5.13 以降（Landlock と seccomp）ではインストール不要。Linux では、モデルコードが `hosts` 設定のサイトに到達する必要がある場合や、カーネルが古い場合に bubblewrap も必要です。Windows では、許可されたサイトに到達するために一度だけのループバック免除が必要で、管理者権限が必要です。 |
| **モデル** (質問のみ) | Ollama（ローカルまたは別マシン）、または Anthropic、OpenAI、Google Gemini、DeepSeek、xAI Grok、Meta Muse、OpenRouter の API キー、あるいは Claude Code。パッケージマネージャー `repos`、`name`、`license`、`vulns`、`db` は不要です。 |
| **言語** (使用するものだけ) | R 4.1 以上；Python 3.9 以上（uv によりインストールが高速化）；Node.js 22.6 以上（TypeScript は 22.6 からネイティブ実行可能）；Go；Rust；Java（プロキシエージェント用の JDK）；Ruby。`git` は `pacwiz repos` 用、`ssh` は `--on` 用。 |
| **クライアント** | R 4.1 以上、Python 3.9 以上、Node.js 22.6 以上、Go 1.26 以上、Java 11 以上、C++17、Rust 1.80 以上、Ruby 3.1 以上、.NET 8 以上、すべて `PATH` 上の pacwiz プログラムと共に。 |
| **ソースからのビルド** | Rust 1.88 以上（`cargo`）、および `git` またはダウンロードツール。 |

`pacwiz doctor` はマシン上で見つけたものを表示します。

## Install

macOS と Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl がない？同様に wget（busybox のものでも可）でも、インストーラは wget でダウンロードします:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd` から、またはスクリプトがパイプから実行できない場合（`curl.exe` は Windows 10 以降に同梱）:

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**手動で、ダウンロードツールを全く使わずに:** ブラウザで [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] からシステム用のファイルを取得し（`pacwiz-linux-x86_64`、`pacwiz-macos-aarch64`、`pacwiz-windows-x86_64.exe` など）、その `.sha256` と共に、検証します（`sha256sum pacwiz-linux-x86_64`、macOS では `shasum -a 256`、Windows では `Get-FileHash`）、実行可能にし（`chmod +x`）、`PATH` に `pacwiz` として配置します。各ファイルには `cosign verify-blob` 用の Sigstore バンドル（`.sigstore.json`）も含まれています。

**ソースから**（Rust 1.88 以上）: `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`。

Arch Linux と Omarchy: PKGBUILD は [packaging/community/aur](../../packaging/community/aur)] にあります。CI がビルドし、インストールし、変更があるたびに実行します。

**インストーラが行うこと。** 各インストーラはシステム用のビルドをダウンロードし、インストール前に SHA-256 をチェックします:
- macOS と Linux: `~/.local/bin` に配置;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` に配置し、PATH に追加します。

まだリリースはありませんので、メインブランチの最新ビルドを使用します。

**サンドボックスは macOS、Windows、Linux 5.13 以降で何もインストールする必要がありません。** Linux では pacwiz がカーネルの Landlock と seccomp を使用します。モデルコードが `hosts` 設定内のサイトに到達できるように、またはカーネルが古い場合は bubblewrap もインストールしてください（`apt install bubblewrap`、`dnf install bubblewrap`、`pacman -S bubblewrap`）。

**pacwiz がマシンで使用できるものを確認するには、** `pacwiz doctor` を実行してください。

**アンインストールするには、** バイナリを削除し、ラボや設定も削除したい場合はフォルダも削除してください:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## 最初のリリース後

まだ何も公開されていません。このリポジトリのリリースワークフロー（`release.yml`、`publish.yml`、それぞれがリリース前にすべてのチャネルをドライランします）から、各リリースは以下に配布されます：

| 配布先 | 内容 | インストール方法 |
|---|---|---|
| GitHub Releases | すべてのシステム向けプログラム、SHA-256、Sigstore署名、SBOM、SLSAプロビナンス付き | 上記のインストーラー |
| Homebrew | プログラム（tap `rootcoder007/pacwiz`） | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | プログラムとRustクライアント | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Pythonクライアント | `pip install pacwiz` |
| npm | TypeScriptクライアント | `npm install pacwiz` |
| Go | Goクライアント（タグ `clients/go/vX.Y.Z`） | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Javaクライアント | `io.github.rootcoder007:pacwiz` |
| RubyGems | Rubyクライアント | `gem install pacwiz` |
| NuGet | .NETクライアント | `dotnet add package Pacwiz` |
| r-universe, then CRAN | Rクライアント | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfiイメージ | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux、Omarchy | `yay -S pacwiz` |
| COPR | Fedora、EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE、Debian、Ubuntu | build.opensuse.org のリポジトリ |
| Scoop, winget | Windows（マニフェストは`publish.yml`が作成し、リリース時に送信） | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux（パッケージは準備中で、noqtis のものと同様に crimlab.dev と noqtis.dev の T2 ミラー用） | `t2 install pacwiz` |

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

### 同じこと、モデルあり

モデルにもパッケージマネージャーのツールがあります：`find`（レジストリを検索）、`install`、`updates`（何が古いか）、`update`、`repos`。平易な言葉で尋ねてください：

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **インストール先**。`--here` がない場合、モデルは質問のラボにインストールし、あなたのライブラリはそのままです。`--here` がある場合、パッケージが通常置かれる場所にインストールされ、`pacwiz add` と同様です。
- **あなたの許可が必要なもの**。`--allow-update` がある場合、または確認時に「はい」と答えたときだけ更新を適用します。存在しないパッケージは拒否され、新規または使用頻度の低いパッケージはあなたの許可が必要です。

## 研究質問（モデルが必要）

`pacwiz setup` を一度実行します。既に持っているものを探し、選択できるようにします：

- **Ollama on your machine.** 無料でプライベートに使用できます: [Ollama](https://ollama.com) をインストールし、次に `ollama pull qwen3.5:4b` を実行してください。
- **Ollama on another machine,** SSHやTailscaleでアクセスできるサーバーなどの場合: `OLLAMA_HOST` をそれに設定します（`OLLAMA_HOST=myserver:11434`）、または `ssh -N -L 11434:localhost:11434 myserver` でポートを転送し、ローカルのように使用します。
- **Ollama cloud models**（`ollama-cloud:NAME`）。
- **An API key** は Anthropic、OpenAI、Google Gemini、DeepSeek、xAI（Grok）、Meta（Muse Spark）または OpenRouter、あるいは任意の OpenAI 互換サーバー用です。プロバイダー名でモデルを命名し、例えば Google の新しいモデルの一つは `gemini:MODEL` とします。
- **Claude Code** がインストールされている場合。

Claude Code、Claude Desktop、Codex、Hermes、Cursor、OpenCode、Gemini CLI、または Antigravity を使用している場合、`pacwiz import` が以下を引き継ぎます：
- あなたに関するメモ；
- MCP サーバー（特定プロジェクト用に保持され、そのプロジェクト内でのみ起動するサーバーを含む）；
- API キー；
- モデル。

pacwiz は初めて開くときにこれを提供し、後で新しいものがあれば通知します。

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**質問が生成するもの。** 各質問はラボ内で実行されます：独自のパッケージライブラリを持つフォルダーです。コード、出力、すべてのステップ、およびそれに関するすべての決定が保存されます。

**ラボ用コマンド：**
- `pacwiz labs` はそれらを一覧表示します。
- `pacwiz replay LAB` はラボを再実行し、変更点を報告します。

**オプション：**
- `--allow-install` はモデルがラボにパッケージをインストールできるようにします。
- `--here` はあなた自身の R または Python、現在のフォルダー、そして通常使用するライブラリを使用します。

**インタラクティブ画面では、** モデルは同時に実行されるヘルパー（サブタスク）を開始でき、`/bg` を使って質問をバックグラウンドに送ることができます。`/agents` は実行中のすべてを一覧表示し、矢印キーと Enter で選択できます。

**長い質問。** 質問に多くのステップがある場合、pacwiz は Hermes や Claude Code と同様に、会話をモデルのコンテキストウィンドウ内に保持します。ウィンドウの 75% に達すると古いツール出力を削除し、必要に応じて会話の中間部分を要約します。質問と最新のステップは常に保持されます。

## 他のエージェントから

pacwiz は MCP サーバーでもあるので、他のエージェントはそのツール（パッケージ検索、ドキュメント閲覧、サンドボックス化されたラボでコード実行、アップデートの確認、リポジトリ比較）を利用できます：

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` は 38 のエージェントと、それぞれが Linux、macOS、Windows 上で MCP 設定をどこに保持しているかを把握しています：Claude Code と Claude Desktop、Codex、Cursor、VS Code（その中の Copilot も含む）、Copilot CLI、Gemini CLI、Antigravity、OpenCode、Hermes、Windsurf と Devin、Cline、Zed、Goose、Kiro、Qwen Code、Trae、Junie、Factory Droid、Amp、Kilo Code、Grok Build、Mistral Vibe、LM Studio など（リストは [REA](https://github.com/morluto/rea) のカタログ] に続きます）。エージェントがこれに対して独自のコマンド（`claude mcp add`、`codex mcp add`、`code --add-mcp`）を持っている場合はそれが使用されます；それ以外の場合、エージェントの設定ファイルは pacwiz 用のエントリをそのファイル独自の形式で1つ追加し、他の設定はそのまま保持し、古いファイルのコピーを横に保存します（`FILE.pacwiz-backup`）。コメント付きの設定ファイルはそのままにし、pacwiz は手動で追加するエントリを出力します。`--dry-run` は何が変わるかを示します。

書き込まれるコマンドは pacwiz の絶対パスです。これは、ドックやメニューから起動したアプリはシェルの `PATH` を参照できないためです；`--use-path` は代わりにプレーンな `pacwiz` を書き込みます（例えば、移動可能な pacwiz、バージョンマネージャーなどの場合）。手動でも同じことです：

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**さらに接続:**
- `pacwiz call TOOL JSON` は1つのツールを実行し、結果を出力します。
- `pacwiz bridge` はあなたのマシン上で Claude Managed Agents セッションのツールを実行します。

## Rから

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

remotesやpakを使わずに、ベースRだけで実行できます：

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/`にはPython、Go、TypeScript、Java、C++、Rust、Ruby、.NET向けのクライアントがあります。 それぞれにマニュアルがあり、入門ガイドと各呼び出しごとのページが用意されています: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## 安全

モデルは間違えることがあり、読んだテキストに騙されることもあります。pacwiz はコードが何をできるかをいずれの場合も制限します。

- **サンドボックス。** モデルが書くコードはオペレーティングシステムのサンドボックス内で実行されます：
  - macOS では Seatbelt、Windows では AppContainer、Linux では seccomp を伴う Landlock（コードが許可されたサイトに到達する可能性がある場合やカーネルが 5.13 未満の場合は bubblewrap）
  - コードは自分のラボにのみ書き込むことができます
  - `~/.ssh`、クラウドログイン、ブラウザプロファイル、または `keys.env` を読むことはできません
  - その環境にはキー、トークン、パスワードは含まれていません
- **ネットワーク。** `hosts` 設定でサイトをリストアップしない限りオフです。
- **API キー。** サイト用に許可したキーは、そのサイトへ向かう途中でのみ差し替えられ、読み取りリクエストにのみ使用されます。コードは代替キーしか見えません。
- **承認。** ファイル削除、認証情報の読み取り、新規またはあまり使われていないパッケージのインストール、他の MCP サーバーのツール使用などの手順は、あなたの許可があるまで待機します。存在しないパッケージは拒否されます。
- **外部からのテキスト。** ファイル、ページ、ツール出力は隠し文字が除去され、注入された指示がないかチェックされます。検出されたものはすべてあなたに表示され、モデル用にマークされます。
- **記録。** 各ラボの `decisions.jsonl` は許可されたものと拒否されたものを記録します。
- **自分の設定の確認。** `pacwiz audit` は抜け穴となる設定と、これまで防御が阻止した内容を一覧します。

[THREATS.md](../../THREATS.md) は AI ツールが害を及ぼす既知の方法と pacwiz の対策をすべて解説しています。 [SECURITY.md](../../SECURITY.md) は問題の報告方法を示しています。

## 設定

`pacwiz config` はすべての設定とその環境変数およびデフォルトを一覧表示します。`pacwiz config set KEY VALUE` は1つ保存します。

| 設定 | 何をするか |
|---|---|
| `model` | 使用するモデル |
| `approvals` | `ask`（すべてのステップ）、`auto`（リスクのあるステップのみ）、`off` |
| `hosts` | モデルコードが到達し得るサイト、例として `pypi.org,cran.r-project.org` |
| `keyhosts` | どのキーがどのサイトに行くか（`NAME=host`; `NAME:write=host` は書き込みを許可） |
| `ctx` | モデルのコンテキストウィンドウ、トークン単位 |
| `steps` | 質問が取る最大ターン数（デフォルトは25） |
| `max_tokens` | 質問ごとのトークン上限；デフォルトはオフ |

キーは pacwiz のフォルダー内の `keys.env` に保存され、あなたのみが読み取れます。

## ベンチマークとテスト

- [BENCH.md](../../BENCH.md): 速度、サイズ、インストール時間を測定し、`bench/` のスクリプトで測定、そして main へのプッシュごとに更新されます。
- [bench/accuracy](../../bench/accuracy): pacwiz、Claude Code、Codex、Hermes が同じモデルで同じ質問に回答します。
- [bench/redteam](../../bench/redteam): データファイルに隠された 12 件のインジェクション攻撃を、実際のモデルで実行します。
- `core/tests/breach.sh` はすべてのプッシュで、Linux、macOS、Windows 上で実行されます。モデルが騙された場合にコードが到達できるもの（ファイル、認証情報、キー、ネットワーク）をチェックします。

## Repository

| Folder | Contents |
|---|---|
| `core/` | pacwiz プログラム (Rust) |
| `r/`, `clients/` | R クライアントおよび他の言語用クライアント |
| `bench/` | ベンチマーク |
| `.github/workflows/` | CI: Linux、macOS、Windows（x86 と ARM）、FreeBSD、OpenBSD、NetBSD、9 つの Linux ディストリビューション（Wolfi を含む）、ファジング、CodeQL、サニタイザ |

ドキュメント: https://pacwiz.crimlab.dev

## pacwiz の引用

GitHub の「Cite this repository」ボタンを使用してください。このボタンは [CITATION.cff](../../CITATION.cff) を読み取ります。pacwiz の引用情報が得られ、結果を使用した場合は参照文献にベンチマークが一覧表示されます。

## ライセンス

- **The software** は (c) 2026 Vansh Singh Ruhela (rootcoder007) の著作権であり、[Apache License 2.0](../../LICENSE-APACHE)、[BSD 3-Clause License](../../LICENSE-BSD)、または [MIT License](../../LICENSE-MIT) のいずれかでライセンスされます（SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`）。貢献はすべての3つのライセンスの下で受け入れられます。
- **The benchmark results and data** (`BENCH.md` と `bench/accuracy/` および `bench/redteam/` の質問、データ、結果) は [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) の下でライセンスされています。"pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" とクレジットすれば再利用でき、同様に作成したものを共有してください。See [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` はファイルを正確に一覧しています。
