<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · **日本語** · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> 日本語: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 12f4cde8143b8c44 -->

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

pacwiz は 7 つの言語のパッケージをインストールおよび更新し、git リポジトリのコピーを追跡し、モデルを提供すればサンドボックス内でコードを実行して研究質問に答えます。

このパッケージマネージャーは AI なしで単独で動作します。モデルを使用すれば、平易な言葉で指示できます：これらのパッケージをインストール、何が古いかを確認、これらのマネージャーを更新、など。

## リポジトリの散在と pacwiz がそれに対して行うこと

コーディングエージェントは自由にクローンやコピー、ワークツリーの追加を行うため、同じプロジェクトが多数のフォルダーや複数のマシンに存在するようになります。pacwiz が開発されているマシンで、`pacwiz repos` が 2026-12-09 に見つかりました:

| | |
|---|---|
| プロジェクト | 49 |
| それらのコピー（クローン、コピーされたフォルダー、ワークツリー） | 258 |
| ワークツリー | 151 |
| 1つのプロジェクトの最大コピー数 | 60 |
| プッシュされなかったコミットを保持するコピー | 104 |
| リモートより遅れているコピー | 128 |
| 余分なコピー（メインに欠けているものが何もない） | 83 |

遅れているコピーで行われた作業は、プッシュ時に GitHub 上の既存の作業を取り消す可能性があります。余分なコピーに残された作業は失われやすいです。pacwiz はこれらを管理します:

- `pacwiz repos` は各コピーを最初のコミットでグループ化し、メインのコピーに名前を付け、各コピーが現在か、遅れているか、プッシュされていないコミットや変更されたファイルを保持しているか、または余分かを示します。
- `pacwiz repos check --push` はプッシュが危険なコピーで終了コード 1 を返し、`pacwiz repos guard` はそのチェックを pre‑push フックとしてインストールします。`pacwiz repos check hook` は Claude Code フック用に同様の動作を行い、エージェントが古いコピーからプッシュしようとする前に停止させます。
- `pacwiz repos sync --apply` はメインのコピーを fast‑forward し、`pacwiz repos tidy --apply` は余分なコピーを保管庫に移動し、削除は行いません。
- `pacwiz repos --on machine1,machine2` は SSH を介してマシン間でも同様の処理を行います。
- モデルはこれを `repos` ツールとして持ち、どのフォルダーが実際のリポジトリか不明なときにコミットやプッシュの前に呼び出します。

## 用途

- **一度に複数の言語でプロジェクトをセットアップする。** `pacwiz add fixest pypi:polars npm:typescript` は各言語が期待する場所にパッケージとその依存関係をインストールします。すでに存在するが最新リリースより古いパッケージ（CRAN、r-universe、GitHub、PyPI、npm、crates.io、Go、RubyGems）は最新に更新され、pacwiz がその旨を通知します。何かがインストールされているために古いコピーが残ることはありません。新しいリリースがある依存関係（R と Python）は一覧表示され、提案されます；`pacwiz add --deps` は確認なしでそれらを更新します。
- **マシン全体を最新の状態に保つ。** `pacwiz up` は、認識している24のパッケージマネージャ（Homebrew、apt、apk、npm、uv、cargo、R、winget、Scoop など）に対し、何が古くなっているかを問い合わせ、マネージャが追跡しない git クローンや GitHub インストールもチェックします。`pacwiz up --apply` はそれらを更新します。
- **リポジトリの誤ったコピーで作業するのを防止する。** 同じプロジェクトが複数箇所にクローンされている場合、`pacwiz repos` はどのコピーが最新で、どれが遅れているか、または未プッシュの作業があるかを示します。`pacwiz repos guard` は古いコピーからのプッシュを阻止するチェックを追加します。`pacwiz repos --on machine1,machine2` は ssh 経由で複数マシン上のコピーを比較し、どのマシンが最新かを示します。
- **実際のコードで統計的主張を検証する。** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` はモデルを実行させ、数値とそれを生成したコードで回答します。すべてのステップが保持され、`pacwiz replay` はパッケージ更新後に再実行して何が変わったかを示します。
- **回答だけでなく環境全体をレビュアーに提供する。** `pacwiz export LAB` は質問の各ステップでロードされたものを正確なバージョン（`renv.lock`、`requirements.txt`、`package.json`）とともに記述し、ステップ自体、`run.sh`、Dockerfile も出力します。これにより pacwiz なしで結果を再構築・再実行できます。
- **マシンをモデルに渡さずにデータファイルを解析する。** `pacwiz aye --data survey.csv "..."` はモデルのコードをサンドボックスで実行します：ラボ内にのみ書き込み、あなたの認証情報を読むことはできず、許可していないウェブサイトにもアクセスしません。
- **公開前に名前をチェックする。** `pacwiz name mylib` は 33 のレジストリと配布先（crates.io、PyPI、npm、CRAN、Bioconductor、Maven Central、conda-forge、Homebrew、Debian、Fedora、Arch、AUR、Nixpkgs、Docker Hub、GitHub など）に同時に問い合わせ、名前が使用されているか空いているかを示します。応答しないレジストリはその旨が報告され、空きとして扱われることはありません。
- **任意のデータベースを読む。** `pacwiz db TARGET` は SQLite、PostgreSQL、MySQL、MariaDB、SQL Server、Oracle、ClickHouse、MongoDB、Redis、DuckDB、Parquet/CSV/JSON ファイル、ArcticDB をそれぞれ専用ドライバで一覧表示・説明・クエリします。サンドボックス内で読み取り専用で、モデルはデータベースツールと同じ結果を得ます。DuckDB はドライバがインストールできない PostgreSQL や MySQL の代替として機能します。
- **エディタから利用する。** `pacwiz editor install nvim` は Neovim に :Pacwiz（選択付きで質問）、:PacwizRun（サンドボックス化されたラボのバッファ）とレポートを追加します。`pacwiz editor install obsidian VAULT` は Obsidian のノートから pacwiz に質問し、コードブロックを実行でき、回答がノートに保存されます。
- **出荷前に既知の脆弱性を修正する。** `pacwiz vulns` はすべての依存関係（Rust、npm、R、Python、Ruby、.NET、Go）を OSV.dev と照合します：ロックファイルが固定しているものを、対象フォルダとそのサブフォルダ（Cargo.lock、package-lock.json、requirements ファイル、Gemfile.lock、packages.lock.json、go.sum、renv.lock）からチェックし、マシンにインストールされているものは対象外です。OSV.dev は GitHub のアドバイザリ、NVD の CVE、各エコシステムのデータベースを集約し、各検出項目に CVE、深刻度、CWE、コード実行可能性（RCE）有無、修正バージョンを付与します。`pacwiz vulns --fix` はプロジェクト固有のツールでそれらのバージョンをインストール（プロジェクト環境へ、システムには入れない）し、残りがなくなるまで再チェックします。残っている間は非ゼロ終了コードを返すので CI がゲートとして利用できます。モデルはこれを脆弱性ツールとして扱います。Known は公開済みを意味し、報告されていない欠陥はデータベースに存在しません。
- **rOpenSci や CRAN のレビュアーと同様に R パッケージをレビューする。** `pacwiz review` は goodpractice（R CMD check、行ごとのテストカバレッジ、複雑度、lintr のリンター、スペルチェックと助言）を実行し、rOpenSci の統計ソフトウェア基準（`@srrstats` タグ）に沿ったパッケージについては srr がすべての基準が満たされているかチェックします。ツールとパッケージの依存関係は pacwiz の独自ライブラリに、最新バージョンで配置され、あなたの環境には入れません。修正すべき点が残っている間は非ゼロ終了し、CI がゲートとして利用できます。パッケージ自身のテストと例はあなたと同様に実行されます：これはあなた自身のパッケージ向けで、モデルが呼び出すツールではありません。
- **依存しているライセンスをチェックする。** `pacwiz license` はすべての依存関係（Rust、npm、R、Python）のライセンスを読み取り、あなたのライセンスと合致するもの、GPL に引きずり込むもの、衝突するもの、取得可能なライセンスを示します。`pacwiz license Apache-2.0 in GPL-2.0-only` は単一の質問に回答します。衝突がある場合は非ゼロ終了し、CI がゲートとして利用できます。ライセンス名のみを読み取り、本文は読まないので、質問を抽出するだけで法的助言ではありません。
- **他のエージェントにも同じツールを安全に提供する。** `pacwiz serve` は Claude Code、Codex、Cursor、任意の MCP クライアントに pacwiz のツールを、同一サンドボックスと外部テキストに対する同様のチェックと共に提供します。逆に、`pacwiz mcp add rea` は pacwiz のモデルに [REA](https://github.com/morluto/rea) のリバースエンジニアリングツール、`pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) の 3D モデリング] を与えます；任意の MCP サーバーも同様に追加可能です。

## 必要条件

| | |
|---|---|
| **システム** | Linux (x86_64、aarch64；glibc または musl)、macOS (Apple silicon、Intel)、Windows (x86_64、arm64)：ビルド済み。FreeBSD、OpenBSD、NetBSD：インストーラがソースからビルド（CI が 3 つすべてをビルド・テスト）。 |
| **サンドボックス** | macOS (Seatbelt)、Windows (AppContainer)、Linux 5.13 以降 (Landlock と seccomp) ではインストール不要。Linux では、モデルコードが `hosts` 設定のサイトにアクセスする必要がある場合や、カーネルが古い場合に bubblewrap も必要です。Windows では、許可されたサイトにアクセスするために一度だけのループバック例外が必要で、管理者権限が必要です。 |
| **モデル**（質問用のみ） | Ollama（ローカルまたは別マシン）、または Anthropic、OpenAI、Google Gemini、DeepSeek、xAI Grok、Meta Muse、OpenRouter の API キー、あるいは Claude Code。パッケージマネージャー `repos`、`name`、`license`、`vulns`、`db` は不要です。 |
| **言語**（使用するものだけ） | R 4.1+；Python 3.9+（uv によりインストールが高速化）；Node.js 22.6+（TypeScript は 22.6 からネイティブ実行）；Go；Rust；Java（プロキシエージェント用の JDK）；Ruby。`git` は `pacwiz repos` 用、`ssh` は `--on` 用。 |
| **クライアント** | R 4.1+、Python 3.9+、Node.js 22.6+、Go 1.26+、Java 11+、C++17、Rust 1.80+、Ruby 3.1+、.NET 8+、すべて `PATH` 上の pacwiz プログラムと共に。 |
| **ソースからのビルド** | Rust 1.88+（`cargo`）、および `git` またはダウンロードツール。 |

`pacwiz doctor` はマシン上で見つけたものを表示します。

## インストール

macOS と Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl がないですか？ wget（busybox のものも動作します）でも同様で、インストーラはその後 wget でダウンロードします:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows（PowerShell）:

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd` から、またはスクリプトがパイプから実行できない場合（`curl.exe` は Windows 10 以降に付属）:

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**手動で、ダウンロードツールを全く使わずに:** ブラウザで [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] からシステム用のファイルを取得し（`pacwiz-linux-x86_64`、`pacwiz-macos-aarch64`、`pacwiz-windows-x86_64.exe` など）、その `.sha256` と共に、チェック（`sha256sum pacwiz-linux-x86_64`、macOS では `shasum -a 256`、Windows では `Get-FileHash`）し、実行可能にして（`chmod +x`）`PATH` に `pacwiz` として配置します。各ファイルには `cosign verify-blob` 用の Sigstore バンドル（`.sigstore.json`）もあります。

**ソースから** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux と Omarchy: PKGBUILD は [packaging/community/aur](../../packaging/community/aur)] にあります。CI がビルドし、インストールし、変更があるたびに実行します。

**インストーラが行うこと。** 各インストーラはシステム用のビルドをダウンロードし、インストール前に SHA-256 をチェックします:
- macOS と Linux: `~/.local/bin` に;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` に、PATH に追加されます。

まだリリースはありませんので、メインブランチの最新ビルドを使用します。

**サンドボックスは macOS、Windows、または Linux 5.13 以降で何もインストールする必要がありません。** Linux では pacwiz がカーネル固有の Landlock と seccomp を使用します。モデルコードが `hosts` 設定内のサイトに到達できるように、またはカーネルが古い場合は bubblewrap もインストールしてください（`apt install bubblewrap`、`dnf install bubblewrap`、`pacman -S bubblewrap`）。

**pacwiz がマシンで使用できるものを確認するには、** `pacwiz doctor` を実行してください。

**アンインストールするには、** バイナリを削除し、ラボや設定も削除したい場合はフォルダも削除してください:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## 最初のリリース後

まだ何も公開されていません。各リリースはこのリポジトリのリリースワークフロー（`release.yml`、`publish.yml`、それぞれがその前にすべてのチャンネルでドライランを行います）から、以下に配布されます：

| where | what | how you will install |
|---|---|---|
| GitHub Releases | すべてのシステム向けプログラム、SHA-256、Sigstore 署名、SBOM、SLSA プロビナンス付き | 上記のインストーラー |
| Homebrew | プログラム（tap `rootcoder007/pacwiz`） | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | プログラムと Rust クライアント | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python クライアント | `pip install pacwiz` |
| npm | TypeScript クライアント | `npm install pacwiz` |
| Go | Go クライアント（タグ `clients/go/vX.Y.Z`） | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java クライアント | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby クライアント | `gem install pacwiz` |
| NuGet | .NET クライアント | `dotnet add package Pacwiz` |
| r-universe、次に CRAN | R クライアント | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi イメージ | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux、Omarchy | `yay -S pacwiz` |
| COPR | Fedora、EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE、Debian、Ubuntu | build.opensuse.org のリポジトリ |
| Scoop、winget | Windows（マニフェストは `publish.yml` が作成し、リリース時に送信） | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux（パッケージは準備中で、noqtis のものと同様に crimlab.dev と noqtis.dev の T2 ミラー用） | `t2 install pacwiz` |

## パッケージマネージャー（モデル不要）

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** はパッケージマネージャー自身の更新コマンドを1つずつ実行します。root が必要なマネージャーは実行するために表示されますが、pacwiz が実行することはありません。

**`pacwiz repos`** は各コピーのブランチ、ワークツリー、スタッシュ、ステージされたファイル、変更されたファイル、未追跡ファイルを読み取ります。`pacwiz repos sync --apply` を要求しない限り、フェッチは行いません。

### 同じこと、モデルあり

モデルにもパッケージマネージャーのツールが備わっています: `find`（レジストリを検索）、`install`、`updates`（何が古いか）、`update`、`repos`。平易な言葉で質問してください:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **インストール先**。`--here` がない場合、モデルは質問のラボにインストールし、あなたのライブラリはそのままです。`--here` がある場合、パッケージが通常置かれる場所にインストールされ、`pacwiz add` と同様です。
- **どの操作にあなたの許可が必要か**。`--allow-update` がある場合のみ更新を適用し、または質問されたときに「はい」と答えたときに適用します。存在しないパッケージは拒否され、新規またはあまり使用されていないパッケージはあなたの許可が必要です。

## 研究質問（モデルが必要）

`pacwiz setup` を一度実行します。既に持っているものを探し、選択できるようにします：

- **マシン上の Ollama**。無料でプライベートに使用できます：インストール [Ollama](https://ollama.com), その後 `ollama pull qwen3.5:4b`。
- **別のマシン上の Ollama**、SSH や Tailscale でアクセスできるサーバーなどの場合：`OLLAMA_HOST` をそれに設定します（`OLLAMA_HOST=myserver:11434`）、または `ssh -N -L 11434:localhost:11434 myserver` でポートを転送し、ローカルのように使用します。
- **Ollama クラウドモデル**（`ollama-cloud:NAME`）。
- **API キー**、Anthropic、OpenAI、Google Gemini、DeepSeek、xAI（Grok）、Meta（Muse Spark）または OpenRouter、あるいは任意の OpenAI 互換サーバー用です。プロバイダー名でモデルに名前を付けます。例：Google の新しいモデルの一つの場合は `gemini:MODEL`。
- **Claude Code** がインストールされている場合。

Claude Code、Claude Desktop、Codex、Hermes、Cursor、OpenCode、Gemini CLI、または Antigravity を使用している場合、`pacwiz import` が以下を引き継ぎます：
- あなたに関するメモ；
- MCP サーバー（プロジェクトごとに保持され、そのプロジェクト内でのみ起動するサーバーを含む）；
- API キー；
- モデル。

pacwiz は初めて開くときにこれを提供し、後で新しいものがあれば通知します。

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**質問が生成するもの**。各質問はラボで実行されます：独自のパッケージライブラリを持つフォルダーです。コード、出力、すべてのステップ、そしてそれに関するすべての決定が保存されます。

**ラボ用コマンド**：
- `pacwiz labs` はそれらを一覧表示します。
- `pacwiz replay LAB` はラボを再実行し、変更点を報告します。

**オプション**：
- `--allow-install` はモデルがラボにパッケージをインストールできるようにします。
- `--here` は自分の R または Python、現在のフォルダー、そして通常使用するライブラリを使用します。

**インタラクティブ画面で**、モデルは同時に実行されるヘルパー（サブタスク）を開始でき、`/bg` で質問をバックグラウンドに送信できます。`/agents` は実行中のすべてを一覧表示し、矢印キーと Enter でひとつを開きます。

**長い質問**。質問に多くのステップがある場合、pacwiz は Hermes や Claude Code と同様に、会話をモデルのコンテキストウィンドウ内に保持します。ウィンドウの 75% に達すると古いツール出力を削除し、必要に応じて会話の中間部分を要約します。質問と最新のステップは常に保持されます。

## 他のエージェントから

pacwiz は MCP サーバーでもあるため、他のエージェントはそのツール（パッケージ検索、ドキュメント閲覧、サンドボックス化されたラボでのコード実行、アップデートの確認、リポジトリの比較）を利用できます：

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` は 38 のエージェントと、それぞれが Linux、macOS、Windows 上で MCP 設定をどこに保存しているかを把握しています：Claude Code と Claude Desktop、Codex、Cursor、VS Code（その中の Copilot も含む）、Copilot CLI、Gemini CLI、Antigravity、OpenCode、Hermes、Windsurf と Devin、Cline、Zed、Goose、Kiro、Qwen Code、Trae、Junie、Factory Droid、Amp、Kilo Code、Grok Build、Mistral Vibe、LM Studio など（一覧は [REA](https://github.com/morluto/rea) のカタログ] に続きます）。エージェントがこのための独自コマンド（`claude mcp add`、`codex mcp add`、`code --add-mcp`）を持っている場合はそれが使用されます；それ以外の場合、エージェントの設定ファイルに pacwiz 用のエントリがそのファイル独自の形式で追加され、他の設定はそのまま保持され、古いファイルのコピーが横に保存されます（`FILE.pacwiz-backup`）。コメント付きの設定ファイルはそのままにされ、pacwiz は手動で追加すべきエントリを出力します。`--dry-run` は何が変わるかを示します。

書き込まれるコマンドは pacwiz の絶対パスです。これは、ドックやメニューから起動したアプリはシェルの `PATH` を参照できないためです；`--use-path` は代わりにプレーンな `pacwiz` を書き込みます（移動可能な pacwiz、例えばバージョンマネージャーの場合）。手動で行う場合も同じです：

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**さらに接続:**
- `pacwiz call TOOL JSON` はツールを1つ実行し、結果を出力します。
- `pacwiz bridge` は、マシン上で Claude Managed Agents セッションのツールを実行します。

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

`clients/`にはPython、Go、TypeScript、Java、C++、Rust、Ruby、.NET向けのクライアントがあります。各クライアントにはマニュアルがあり、入門ガイドと各呼び出しごとのページが用意されています: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## 安全性

モデルは間違えることがあり、読んだテキストに騙されることもあります。pacwiz はコードが何をできるかをいずれの場合も制限します。

- **サンドボックス。** モデルが書くコードはオペレーティングシステムのサンドボックス内で実行されます:
  - macOS ではシートベルト、Windows では AppContainer、Linux では seccomp を伴う Landlock（コードが許可されたサイトに到達する可能性がある場合やカーネルが 5.13 未満の場合は bubblewrap）を使用します；
  - ラボ内にのみ書き込むことができます；
  - `~/.ssh`、クラウドログイン、ブラウザプロファイル、または `keys.env` を読むことはできません；
  - 環境にはキー、トークン、パスワードが含まれていません。
- **ネットワーク。** `hosts` 設定でサイトをリストアップしない限りオフです。
- **API キー。** サイト用に許可したキーは、そのサイトへ向かう途中でのみ差し替えられ、読み取りリクエストにだけ使用されます。コードは代替キーを見るだけです。
- **承認。** ファイル削除、認証情報の読み取り、新規またはあまり使用されていないパッケージのインストール、他の MCP サーバーのツール使用などの手順は、あなたの許可を待ちます。存在しないパッケージは拒否されます。
- **外部からのテキスト。** ファイル、ページ、ツールの出力は隠し文字が除去され、注入された指示がないかチェックされます。検出されたものはすべてあなたに表示され、モデル用にマークされます。
- **記録。** 各ラボの `decisions.jsonl` は許可されたものと拒否されたものを記録します。
- **自分の設定の確認。** `pacwiz audit` は抜け穴となる設定と、これまで防御が阻止した内容を一覧します。

[THREATS.md](../../THREATS.md) は AI ツールが危害を加える既知の方法と pacwiz の対策をすべて解説しています。 [SECURITY.md](../../SECURITY.md) は問題の報告方法を示しています。

## 設定

`pacwiz config` はすべての設定とその環境変数、デフォルトを一覧表示します。 `pacwiz config set KEY VALUE` は1つ保存します。

| 設定 | 何をするか |
|---|---|
| `model` | 使用するモデルを指定 |
| `approvals` | `ask`（すべてのステップ）、`auto`（リスクのあるステップのみ）、`off` |
| `hosts` | モデルコードが到達し得るサイト、例: `pypi.org,cran.r-project.org` |
| `keyhosts` | どのキーがどのサイトに行くか（`NAME=host`; `NAME:write=host` は書き込みを許可） |
| `ctx` | モデルのコンテキストウィンドウ（トークン数） |
| `steps` | 質問が取る最大ターン数（デフォルトは25） |
| `max_tokens` | 質問ごとのトークン上限；デフォルトはオフ |

キーは pacwiz のフォルダー内の `keys.env` に保存され、あなただけが読み取れます。

## ベンチマークとテスト

- [BENCH.md](../../BENCH.md): 速度、サイズ、インストール時間を、`bench/` のスクリプトで測定し、main へのプッシュごとに更新します。
- [bench/accuracy](../../bench/accuracy): pacwiz、Claude Code、Codex、Hermes が同じモデルで同じ質問に答える様子。
- [bench/redteam](../../bench/redteam): データファイルに隠された 12 件のインジェクション攻撃を、実際のモデルで実行します。
- `core/tests/breach.sh` は各プッシュ時に、Linux、macOS、Windows で実行されます。モデルが騙された場合にコードが到達できるもの（ファイル、認証情報、キー、ネットワーク）をチェックします。

## リポジトリ

| フォルダー | 内容 |
|---|---|
| `core/` | pacwiz プログラム (Rust) |
| `r/`, `clients/` | R クライアントと他の言語用クライアント |
| `bench/` | ベンチマーク |
| `.github/workflows/` | CI: x86 と ARM 上の Linux、macOS、Windows、FreeBSD、OpenBSD、NetBSD、9 つの Linux ディストリビューション（Wolfi を含む）、ファジング、CodeQL、サニタイザ |

ドキュメント: https://pacwiz.crimlab.dev

## pacwiz の引用

GitHub の「Cite this repository」ボタンを使用してください。このボタンは [CITATION.cff](../../CITATION.cff). pacwiz の引用情報が提供され、結果を使用した場合は参照文献にベンチマークが一覧表示されます。

## ライセンス

- **The software** は (c) 2026 Vansh Singh Ruhela (rootcoder007) の著作権であり、[Apache License 2.0](../../LICENSE-APACHE)、[BSD 3-Clause License](../../LICENSE-BSD)、または [MIT License](../../LICENSE-MIT) のいずれかでライセンスされています（SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`）。貢献はすべてのライセンスの下で受け入れられます。
- **The benchmark results and data** (`BENCH.md` と `bench/accuracy/` および `bench/redteam/` の質問、データ、結果) は [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) の下でライセンスされています。クレジットとして「pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)」を付記し、同様に作成したものを共有すれば再利用できます。詳しくは [bench/LICENSE.md](../../bench/LICENSE.md) を参照してください；`REUSE.toml` がファイルを正確に一覧しています。
