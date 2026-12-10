<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · **日本語** · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> 日本語: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 386b294d374bebe5 -->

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

pacwiz は 7 つの言語向けのパッケージをインストールおよび更新し、git リポジトリのコピーを追跡し、モデルを提供すれば、サンドボックス内でコードを実行して研究質問に答えます。

このパッケージマネージャは AI なしで単独で動作します。モデルを使用すれば、平易な言葉で「これらのパッケージをインストールして」「何が古いか」「これらのマネージャを更新して」などと指示できます。

## リポジトリの散在と pacwiz がそれに対して行うこと

コーディングエージェントは自由にクローンやコピー、ワークツリーの追加を行うため、同じプロジェクトが多数のフォルダーや複数のマシンにまたがって存在します。pacwiz が開発されているマシンで、`pacwiz repos` が 2026-12-09 に見つかりました：

| | |
|---|---|
| プロジェクト数 | 49 |
| それらのコピー数（クローン、コピーされたフォルダー、ワークツリー） | 258 |
| ワークツリー数 | 151 |
| 1つのプロジェクトの最大コピー数 | 60 |
| プッシュされていないコミットを保持しているコピー数 | 104 |
| リモートより遅れているコピー数 | 128 |
| 主要なコピーに欠けているものが何もない余剰コピー数 | 83 |

遅れているコピーで行われた作業は、プッシュ時に GitHub 上の既存の作業を取り消す可能性があります。余剰コピーに残された作業は失われやすいです。pacwiz はこれらを管理します：

- `pacwiz repos` はすべてのコピーを最初のコミットでグループ化し、主要なコピーに名前を付け、各コピーが現在か、遅れているか、プッシュされていないコミットや変更ファイルを保持しているか、余剰かを示します。
- `pacwiz repos check --push` はプッシュが危険なコピーで 1 を終了させ、`pacwiz repos guard` はそのチェックを pre‑push フックとしてインストールします。`pacwiz repos check hook` は Claude Code フックでも同様に動作し、エージェントが古いコピーからプッシュしようとする前に停止させます。
- `pacwiz repos sync --apply` は主要なコピーを早送りし、`pacwiz repos tidy --apply` は余剰コピーを倉庫に移動させ、決して削除しません。
- `pacwiz repos --on machine1,machine2` は ssh を介してマシン間でも同様の操作を行います。
- モデルはこれを `repos` ツールとして保持し、どのフォルダーが実際のリポジトリか不確かな場合に、コミットやプッシュの前に呼び出します。

## Usages

- **複数の言語でプロジェクトを一度にセットアップする。** `pacwiz add fixest pypi:polars npm:typescript` は各言語が期待する場所にパッケージとその依存関係をインストールします。すでに存在するが最新リリースより古いパッケージ（CRAN、r-universe、GitHub、PyPI、npm、crates.io、Go、RubyGems）は最新に更新され、pacwiz がその旨を通知します。古いコピーがインストール済みであるために残されることはありません。R と Python のように、より新しいリリースがある依存関係も一覧表示され、提案されます。`pacwiz add --deps` は確認なしでそれらを更新します。
- **マシン全体を最新の状態に保つ。** `pacwiz up` は、認識している 24 のパッケージマネージャ（Homebrew、apt、apk、npm、uv、cargo、R、winget、Scoop など）に対し、何が古くなっているかを問い合わせ、さらにマネージャが追跡しない git クローンや GitHub インストールもチェックします。`pacwiz up --apply` がそれらを更新します。
- **リポジトリの誤ったコピーで作業するのを防止する。** 同じプロジェクトが複数箇所にクローンされている場合、`pacwiz repos` はどのコピーが最新で、どれが遅れているか、または未プッシュの作業があるかを示します。`pacwiz repos guard` は、古いコピーからのプッシュを阻止するチェックを追加します。`pacwiz repos --on machine1,machine2` は、SSH 経由で複数マシン上のコピーを比較し、どのマシンが最新かを示します。
- **実際のコードで統計的主張を検証する。** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` は、モデルに両方を実行させ、数値とそれを生成したコードを回答として提供します。すべてのステップが保存され、`pacwiz replay` はパッケージ更新後に再実行して変更点を示します。
- **回答だけでなく環境全体をレビュアーに渡す。** `pacwiz export LAB` は、質問の各ステップでロードされた内容と正確なバージョン（`renv.lock`、`requirements.txt`、`package.json`）、ステップ自体、`run.sh`、そして Dockerfile を記録し、pacwiz がなくても結果を再構築・再実行できるようにします。
- **マシンをモデルに渡さずにデータファイルを解析する。** `pacwiz aye --data survey.csv "..."` はモデルのコードをサンドボックス内で実行します。コードは自分のラボにのみ書き込み、あなたの認証情報を読むことはできず、許可していないウェブサイトにもアクセスしません。
- **公開前に名前をチェックする。** `pacwiz name mylib` は 33 のレジストリと配布先（crates.io、PyPI、npm、CRAN、Bioconductor、Maven Central、conda-forge、Homebrew、Debian、Fedora、Arch、AUR、Nixpkgs、Docker Hub、GitHub など）に同時に問い合わせ、名前が使用中か空きかを示します。応答しないレジストリは「応答なし」と報告され、空きとして扱われることはありません。
- **任意のデータベースを読む。** `pacwiz db TARGET` は SQLite、PostgreSQL、MySQL、MariaDB、SQL Server、Oracle、ClickHouse、MongoDB、Redis、DuckDB、Parquet/CSV/JSON ファイル、ArcticDB をそれぞれ専用ドライバで一覧表示・説明・クエリを実行します。すべては読み取り専用のサンドボックス内で行われ、モデルはデータベースツールと同じ結果を得ます。ドライバがインストールできない場合は、DuckDB が PostgreSQL や MySQL の代替として機能します。
- **エディタから利用する。** `pacwiz editor install nvim` は Neovim に :Pacwiz（選択付きで質問）、:PacwizRun（サンドボックス化されたラボ内のバッファ）およびレポートを追加します。`pacwiz editor install obsidian VAULT` は Obsidian のノートから pacwiz に質問し、コードブロックを実行でき、回答がノートに保存されます。
- **出荷前に既知の脆弱性を修正する。** `pacwiz vulns` は、Rust、npm、R、Python、Ruby、.NET、Go といったすべての依存関係を OSV.dev と照合し、ロックファイルが指すバージョン（フォルダ内およびサブフォルダの Cargo.lock、package‑lock.json、requirements ファイル、Gemfile.lock、packages.lock.json、go.sum、renv.lock など）をチェックします。OSV.dev は GitHub のアドバイザリ、NVD の CVE、各エコシステム独自のデータベースを集約し、各検出結果に CVE、深刻度、CWE、攻撃者がコード実行（RCE）できるかどうか、修正バージョンを付与します。`pacwiz vulns --fix` はプロジェクト固有のツールでそれらのバージョンをインストール（プロジェクト環境へ、システムには絶対に入れない）し、残りがなくなるまで再チェックします。未解決が残っている間は非ゼロ終了コードを返すため CI がゲートとして利用できます。モデルはこれを脆弱性ツールとして扱います。`pacwiz vulns --code` は代わりに自分のコードを読み取り、Semgrep の 9 言語向けセキュリティルールと、C 暗号ライブラリをラップする R、Python、Go コード向け pacwiz のルール（未チェックのキー長・バッファ長、rmorie で見つかった欠陥）を適用します。Semgrep はコードを読むだけで実行せず、pacwiz はハッシュロックされたリストから自フォルダへインストールします。Known は「公開済み」を意味し、誰も報告していない欠陥はデータベースに存在しません。
- **rOpenSci と CRAN のレビュアーが行うように R パッケージをレビューする。** `pacwiz review` は goodpractice（R CMD check、行単位のテストカバレッジ、複雑度、lintr のリンター、スペルチェックと助言）を実行し、rOpenSci の統計ソフトウェア標準（`@srrstats` タグ）に基づくパッケージについては srr がすべての基準が満たされているかをチェックします。ツールとパッケージの依存関係は pacwiz の専用ライブラリに、常に最新バージョンで格納され、利用者の環境には入りません。修正すべき点が残っている間は非ゼロ終了し、CI がゲートとして利用できます。パッケージ自身のテストと例は利用者と同様に実行され、これは利用者自身のパッケージ向けであり、モデルが呼び出すツールではありません。
- **依存しているライセンスをチェックする。** `pacwiz license` は各依存関係（Rust、npm、R、Python）が採用しているライセンスを読み取り、利用者のライセンスと合致するもの、GPL に全体が引きずり込まれるもの、衝突するもの、取得可能なライセンスを示します。`pacwiz license Apache-2.0 in GPL-2.0-only` は 1 つの質問に回答します。衝突がある場合は非ゼロ終了し、CI がゲートとして利用できます。テキスト全文ではなくライセンス名だけを読み取り、質問を抽出するだけで、法的助言ではありません。
- **他のエージェントにも安全に同じツールを提供する。** `pacwiz serve` は pacwiz のツールを Claude Code、Codex、Cursor、任意の MCP クライアントに対し、同一のサンドボックスと外部テキストに対する同一のチェックを付与して提供します。逆に、`pacwiz mcp add rea` は pacwiz のモデルに REA](https://github.com/morluto/rea) のリバースエンジニアリングツール、`pacwiz mcp add sculta` の Sculta](https://github.com/wrong-nebula/sculta) の 3D モデリングを与え、任意の MCP サーバーを同様に追加できます。

## Requirements

| | |
|---|---|
| **システム** | Linux (x86_64、aarch64；glibc または musl)、macOS (Apple silicon、Intel)、Windows (x86_64、arm64)：ビルド済み。FreeBSD、OpenBSD、NetBSD：インストーラがソースからビルド（CI が 3 つすべてをビルド・テスト）。 |
| **サンドボックス** | macOS (Seatbelt)、Windows (AppContainer)、Linux 5.13 以降 (Landlock と seccomp) ではインストール不要。Linux では、モデルコードが `hosts` 設定のサイトにアクセスする必要がある場合や、カーネルが古い場合に bubblewrap も必要です。Windows では、許可されたサイトにアクセスするために一度だけのループバック免除が必要で、管理者権限が必要です。 |
| **モデル** (質問のみ) | Ollama（ローカルまたは別マシン）、または Anthropic、OpenAI、Google Gemini、DeepSeek、xAI Grok、Meta Muse、Amazon Bedrock（Amazon のオープンウェイト Ergo）または OpenRouter の API キー、あるいは Claude Code。パッケージマネージャー `repos`、`name`、`license`、`vulns`、`db` は不要です。 |
| **言語** (使用するものだけ) | R 4.1+；Python 3.9+（uv によりインストールが高速化）；Node.js 22.6+（TypeScript は 22.6 からネイティブ実行）；Go；Rust；Java（プロキシエージェント用の JDK）；Ruby。`git` は `pacwiz repos` 用、`ssh` は `--on` 用。 |
| **クライアント** | R 4.1+、Python 3.9+、Node.js 22.6+、Go 1.26+、Java 11+、C++17、Rust 1.80+、Ruby 3.1+、.NET 8+、それぞれ `PATH` 上の pacwiz プログラムと共に。 |
| **ソースからのビルド** | Rust 1.88+（`cargo`）、および `git` またはダウンロードツール。 |

`pacwiz doctor` はマシン上で見つかったものを表示します。

## インストール

macOS と Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl がないですか？wget（busybox のものも可）でも同様で、インストーラは wget でダウンロードします:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows（PowerShell）:

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd` から、またはスクリプトがパイプから実行できない環境（`curl.exe` は Windows 10 以降に同梱）:

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**ダウンロードツールを全く使わずに手動で:** ブラウザで [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] からシステム用のファイルを取得し（`pacwiz-linux-x86_64`、`pacwiz-macos-aarch64`、`pacwiz-windows-x86_64.exe` など）、その `.sha256` と共に、チェック（`sha256sum pacwiz-linux-x86_64`、macOS では `shasum -a 256`、Windows では `Get-FileHash`）し、実行可能にして（`chmod +x`）`PATH` に `pacwiz` として配置します。各ファイルには `cosign verify-blob` 用の Sigstore バンドル（`.sigstore.json`）もあります。

**ソースから**（Rust 1.88 以上）:

`cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`

Arch Linux と Omarchy: PKGBUILD は [packaging/community/aur](../../packaging/community/aur)] にあります。CI がビルドし、インストールし、変更があるたびに実行します。

**インストーラの動作** 各インストーラはシステム用のビルドをダウンロードし、インストール前に SHA-256 を検証します:
- macOS と Linux: `~/.local/bin` に配置;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` に配置し、PATH に追加します。

まだリリースはありませんので、メインブランチの最新ビルドを使用します。

**サンドボックスは** macOS、Windows、または Linux 5.13 以降では何もインストールする必要がありません。Linux では pacwiz がカーネルの Landlock と seccomp を使用します。モデルコードが `hosts` 設定内のサイトに到達する必要がある場合や、カーネルが古い場合は bubblewrap もインストールしてください（`apt install bubblewrap`、`dnf install bubblewrap`、`pacman -S bubblewrap`）。

**pacwiz がマシンで使用できるものを確認するには** `pacwiz doctor` を実行してください。

**アンインストールするには** バイナリを削除し、ラボや設定も削除したい場合はフォルダも削除してください:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## 最初のリリース後

まだ何も公開されていません。各リリースは、リポジトリ内のリリースワークフロー（`release.yml`、`publish.yml`、それぞれがその前にすべてのチャンネルでドライランを行います）から、以下に配布されます：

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
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org のリポジトリ |
| Scoop, winget | Windows（マニフェストは `publish.yml` によって作成され、リリース時に送信されます） | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux（パッケージは準備中で、noqtis のものと同様に、crimlab.dev と noqtis.dev の T2 ミラー用です） | `t2 install pacwiz` |

## パッケージマネージャー（モデル不要）

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** はパッケージマネージャー自身の更新コマンドを1つずつ実行します。root が必要なマネージャーは、実行するために表示されますが、pacwiz が実行することはありません。

**`pacwiz repos`** は各コピーのブランチ、ワークツリー、スタッシュ、ステージされたファイル、変更されたファイル、未追跡ファイルを読み取ります。`pacwiz repos sync --apply` を要求しない限り、フェッチは行いません。

### 同様、モデルありの場合

モデルにもパッケージマネージャーのツールがあります: `find`（レジストリを検索）、`install`、`updates`（何が古いか）、`update`、`repos`。平易な言葉で質問してください:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **インストール先。** `--here` がない場合、モデルは質問のラボにインストールし、あなたのライブラリはそのままです。`--here` がある場合、パッケージが通常置かれる場所にインストールされ、`pacwiz add` と同様です。
- **何が確認を必要とするか。** `--allow-update` がある場合のみ更新を適用するか、質問されたときにあなたが「はい」と答えた後に適用します。存在しないパッケージは拒否され、新規またはあまり使われていないパッケージはあなたの「はい」が必要です。

## 研究質問（モデルが必要）

`pacwiz setup` を一度実行します。既に持っているものを検索し、選択できるようにします：

- **お使いのマシン上の Ollama。** 無料でプライベート: [Ollama](https://ollama.com) をインストールし、次に `ollama pull qwen3.5:4b`。
- **別のマシン上の Ollama、** SSH や Tailscale でアクセスできるサーバーなど: `OLLAMA_HOST` をそれに設定（`OLLAMA_HOST=myserver:11434`）、または `ssh -N -L 11434:localhost:11434 myserver` でポート転送し、ローカルのように使用します。
- **Ollama クラウドモデル**（`ollama-cloud:NAME`）。
- **API キー**（Anthropic、OpenAI、Google Gemini、DeepSeek、xAI（Grok）、Meta（Muse Spark）、Amazon Bedrock（`bedrock`、デフォルトは Amazon のオープンウェイト Ergo 1.0 を `global.amazon.ergo-1.0` として、`AWS_BEARER_TOKEN_BEDROCK` と `AWS_REGION` を使用）または OpenRouter、あるいは任意の OpenAI 互換サーバー用）。vLLM や SGLang が提供する Ergo のオープンウェイト（`Amazon-FMR/Ergo` on Hugging Face）は OpenAI 互換ルートで機能します。プロバイダー名をモデル名に付けてください、例として Google の新しいモデルの一つは `gemini:MODEL` です。
- **Claude Code**、インストールされている場合。

Claude Code、Claude Desktop、Codex、Hermes、Cursor、OpenCode、Gemini CLI、または Antigravity を使用する場合、`pacwiz import` が以下を引き継ぎます：
- あなたに関するメモ；
- その MCP サーバー（特定プロジェクト用に保持され、そのプロジェクト内でのみ起動するサーバーを含む）；
- API キー；
- モデル。

pacwiz は初めて開くときにこれを提供し、後で新しいものがあれば通知します。

次に尋ねます：

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**質問が生成するもの。** 各質問はラボで実行されます：独自のパッケージライブラリを持つフォルダーです。コード、出力、すべてのステップ、そしてそれに関するすべての決定が保存されます。

**ラボ用コマンド：**
- `pacwiz labs` はそれらを一覧表示します。
- `pacwiz replay LAB` はラボを再実行し、変更点を報告します。

**オプション：**
- `--allow-install` はモデルがラボにパッケージをインストールできるようにします。
- `--here` はあなた自身の R または Python、現在のフォルダー、そして普段使っているライブラリを使用します。

**インタラクティブ画面では、** モデルは同時に実行されるヘルパー（サブタスク）を開始でき、`/bg` で質問をバックグラウンドに送信できます。`/agents` は実行中のすべてを一覧表示します；矢印キーと Enter でひとつを開きます。

**長い質問。** 質問に多くのステップがある場合、pacwiz は Hermes や Claude Code と同様に、会話をモデルのコンテキストウィンドウ内に保持します。ウィンドウの 75% に達すると古いツール出力を削除し、必要に応じて会話の中間部分を要約します。質問と最新のステップは常に保持されます。

## 他のエージェントから

pacwiz は MCP サーバーでもあるため、他のエージェントはそのツール（パッケージ検索、ドキュメント閲覧、サンドボックス化されたラボでコード実行、アップデート確認、リポジトリ比較）を利用できます。各エージェントが pacwiz を追加する独自の方法は次のとおりです：

| エージェント | pacwiz の追加 |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`、次に `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`、次に `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Cursor に追加](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [VS Code に追加](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), または [integrations/vscode](../../integrations/vscode) の拡張機能（`PATH` にない pacwiz 用の `pacwiz.path` 設定） |
| Every agent found here | `pacwiz connect all`（以下） |

これらはすべて `pacwiz serve` を実行するため、最初に pacwiz プログラムをインストールする必要があります。

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` は 38 のエージェントと、それぞれが Linux、macOS、Windows 上で MCP 設定を保持している場所を把握しています: Claude Code と Claude Desktop、Codex、Cursor、VS Code（その中の Copilot も含む）、Copilot CLI、Gemini CLI、Antigravity、OpenCode、Hermes、Windsurf と Devin、Cline、Zed、Goose、Kiro、Qwen Code、Trae、Junie、Factory Droid、Amp、Kilo Code、Grok Build、Mistral Vibe、LM Studio など（リストは [REA](https://github.com/morluto/rea) のカタログに続きます）。エージェントがこれに対して独自のコマンド（`claude mcp add`、`codex mcp add`、`code --add-mcp`）を持っている場合はそれが使用されます。そうでない場合は、エージェントの設定ファイルに pacwiz 用のエントリがそのファイル独自の形式で追加され、他の設定はすべて保持され、元のファイルのコピーが隣に保存されます（`FILE.pacwiz-backup`）。コメントが含まれる設定ファイルはそのままにし、pacwiz は手動で追加するエントリを出力します。`--dry-run` は変更される内容を示します。

書き込まれるコマンドは pacwiz の絶対パスです。これは、ドックやメニューから起動したアプリはシェルの `PATH` を参照できないためです。`--use-path` は代わりにプレーンな `pacwiz` を書き込みます（移動可能な pacwiz、たとえばバージョンマネージャーの場合）。手動でも同じことができます：

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**さらに接続:**
- `pacwiz call TOOL JSON` はツールを 1 つ実行し、結果を出力します。
- `pacwiz bridge` はマシン上で Claude Managed Agents セッションのツールを実行します。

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

## 安全

モデルは間違えることがあり、読んだテキストに騙されることがあります。pacwiz はコードが何をできるかをどちらの場合も制限します。

- **サンドボックス**。モデルが書くコードはオペレーティングシステムのサンドボックス内で実行されます：
  - macOS の Seatbelt、Windows の AppContainer、Linux の seccomp を伴う Landlock（コードが許可されたサイトに到達する可能性がある場合やカーネルが 5.13 未満の場合は bubblewrap）;
  - ラボへの書き込みのみ可能です；
  - `~/.ssh`、クラウドログイン、ブラウザプロファイル、または `keys.env` を読むことはできません；
  - 環境にはキー、トークン、パスワードが含まれていません。
- **ネットワーク**。`hosts` 設定でサイトをリストアップしない限り、オフです。
- **API キー**。サイト用に許可したキーは、そのサイトへの途中でのみ差し替えられ、読み取りリクエストにのみ使用されます。コードは代替キーを見るだけです。
- **承認**。ファイル削除、認証情報の読み取り、新規またはあまり使用されていないパッケージのインストール、他の MCP サーバーのツール使用などの手順は、あなたの許可を待ちます。存在しないパッケージは拒否されます。
- **外部からのテキスト**。ファイル、ページ、ツール出力は隠し文字が除去され、注入された指示がチェックされます。検出されたものはすべてあなたに表示され、モデル用にマークされます。
- **記録**。各ラボの `decisions.jsonl` が許可されたものと拒否されたものを記録します。
- **自分の設定の確認**。`pacwiz audit` は脆弱性を残す設定と、これまで防御が阻止した内容を一覧表示します。

[THREATS.md](../../THREATS.md) は、AI ツールが害を及ぼす既知の方法と pacwiz の対策をすべて解説しています。  
[SECURITY.md](../../SECURITY.md) は問題の報告方法を説明しています。

## 設定

`pacwiz config` は、すべての設定とその環境変数およびデフォルトを一覧表示します。 `pacwiz config set KEY VALUE` は1つ保存します。

| 設定 | 何をするか |
|---|---|
| `model` | どのモデルを使用するか |
| `approvals` | `ask`（すべてのステップ）、`auto`（リスクのあるステップのみ）、`off` |
| `hosts` | モデルコードが到達できるサイト（例：`pypi.org,cran.r-project.org`） |
| `keyhosts` | どのキーがどのサイトに行くか（`NAME=host`；`NAME:write=host` が書き込みを許可） |
| `ctx` | モデルのコンテキストウィンドウ（トークン） |
| `steps` | 質問が取る最大ターン数（デフォルトは25） |
| `max_tokens` | 質問ごとのトークン上限；デフォルトではオフ |

キーは pacwiz のフォルダー内の `keys.env` に保存され、あなただけが読み取れます。

## ベンチマークとテスト

- [BENCH.md](../../BENCH.md): スピード、サイズ、インストール時間を、`bench/` のスクリプトで測定。ナイトリィ `bench` ワークフローがそれを再生成し、各実行でサマリーページに新しいテーブルを表示し、`bench` アーティファクトとして保持します。
- [bench/accuracy](../../bench/accuracy): pacwiz、Claude Code、Codex、Hermes が同じモデルで同じ質問に回答。
- [bench/redteam](../../bench/redteam): データファイルに隠された12件のインジェクション攻撃を、実際のモデルで実行。
- `core/tests/breach.sh` はプッシュごとに、Linux、macOS、Windows で実行されます。モデルが騙された場合にコードが到達できるもの（ファイル、認証情報、キー、ネットワーク）をチェックします。

## リポジトリ

| フォルダー | 内容 |
|---|---|
| `core/` | pacwiz プログラム (Rust) |
| `r/`, `clients/` | R クライアントと他の言語用クライアント |
| `bench/` | ベンチマーク |
| `.github/workflows/` | CI: Linux、macOS、Windows（x86 と ARM）、FreeBSD、OpenBSD、NetBSD、9 つの Linux ディストリビューション（Wolfi を含む）、ファジング、CodeQL、サニタイザー |

ドキュメント: https://pacwiz.crimlab.dev

## pacwiz の引用

GitHub の「Cite this repository」ボタンを使用してください。このボタンは [CITATION.cff](../../CITATION.cff) を読み取ります。pacwiz の引用情報が取得でき、結果を使用した場合はベンチマークが参照リストに掲載されます。

## ライセンス

- **ソフトウェア** は (c) 2026 Vansh Singh Ruhela (rootcoder007) の著作権であり、[Apache License 2.0](../../LICENSE-APACHE)、[BSD 3-Clause License](../../LICENSE-BSD)、または[MIT License](../../LICENSE-MIT) のいずれかでライセンスされています（SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`）。貢献はすべてのライセンスの下で受け付けます。
- **ベンチマーク結果とデータ** (`BENCH.md` と `bench/accuracy/` および `bench/redteam/` の質問、データ、結果) は [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) の下でライセンスされています。 "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" とクレジットすれば再利用でき、作成したものを同様に共有してください。 詳細は [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` がファイルを正確に一覧しています。
