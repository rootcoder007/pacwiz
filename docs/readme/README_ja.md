<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · **日本語** · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> 日本語: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz は 7 つの言語のパッケージをインストールおよび更新し、git リポジトリのコピーを追跡します。また、モデルを提供すれば、サンドボックス内でコードを実行して研究質問に答えます。

このパッケージマネージャーは AI なしで単独で動作します。モデルを使用すれば、平易な言葉で「これらのパッケージをインストール」「何が古くなっているか」「これらのマネージャーを更新」などと指示できます。

## リポジトリの散在、そして pacwiz がそれに対して行うこと

コーディングエージェントは自由にクローンやコピー、ワークツリーの追加を行うため、同じプロジェクトが多数のフォルダーや複数のマシンに存在するようになります。pacwiz が開発されているマシンで、`pacwiz repos` が 2026-12-09 に見つかりました:

| | |
|---|---|
| プロジェクト | 49 |
| それらのコピー（クローン、コピーされたフォルダー、ワークツリー） | 258 |
| ワークツリー | 151 |
| 1つのプロジェクトの最大コピー数 | 60 |
| プッシュされなかったコミットを保持するコピー | 104 |
| リモートより遅れているコピー | 128 |
| 余分なコピー（メインが欠いているものは何もない） | 83 |

- `pacwiz repos` は各コピーを最初のコミットでグループ化し、メインのものに名前を付け、各コピーが現在か、遅れているか、プッシュされていないコミットや変更されたファイルを保持しているか、あるいは余分かを示します。
- `pacwiz repos check --push` はプッシュが危険なコピーで終了コード 1 を返し、`pacwiz repos guard` はそのチェックを pre‑push フックとしてインストールします。`pacwiz repos check hook` は Claude Code フック用に同様のことを行い、エージェントが古いコピーからプッシュしようとする前に停止させます。
- `pacwiz repos sync --apply` はメインのコピーを fast‑forward し、`pacwiz repos tidy --apply` は余分なコピーを attic に移動し、決して削除しません。
- `pacwiz repos --on machine1,machine2` は SSH を介してマシン間でも同様に行います。
- モデルはそれを `repos` ツールとして持ち、どのフォルダーが実際のリポジトリか不明なときにコミットやプッシュの前に呼び出します。

## 使い方

- **複数の言語で同時にプロジェクトをセットアップする。** `pacwiz add fixest pypi:polars npm:typescript` は各パッケージをその言語が期待する場所に、依存関係とともにインストールします。すでに存在するが最新リリースより古いパッケージ（CRAN、r-universe、GitHub、PyPI、npm、crates.io、Go、RubyGems）は最新に更新され、pacwiz がその旨を通知します。何かがインストールされているために古いコピーが残ることはありません。新しいリリースがある依存関係（R と Python）も一覧表示され、提案されます；`pacwiz add --deps` は確認なしでそれらを更新します。
- **マシン全体を最新の状態に保つ。** `pacwiz up` は、認識している24のパッケージマネージャ（Homebrew、apt、apk、npm、uv、cargo、R、winget、Scoop など）に対し、何が古くなっているかを問い合わせ、さらにマネージャが追跡しない git クローンや GitHub インストールもチェックします。`pacwiz up --apply` はそれらを更新します。
- **リポジトリの誤ったコピーで作業するのを防ぐ。** 同じプロジェクトが複数の場所にクローンされている場合、`pacwiz repos` はどのコピーが最新で、どれが遅れているか、または未プッシュの作業があるかを示します。`pacwiz repos guard` は古いコピーからのプッシュを阻止するチェックを追加します。`pacwiz repos --on machine1,machine2` は ssh 経由で複数マシン上のコピーを比較し、どのマシンが最新かを示します。
- **実際のコードで統計的主張を検証する。** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` はモデルが両方を実行し、数値とそれを生成したコードで回答します。すべてのステップが保持され、`pacwiz replay` はパッケージ更新後に再実行して何が変わったかを示します。
- **レビュアーに回答だけでなく環境も提供する。** `pacwiz export LAB` は質問の各ステップがロードした正確なバージョン（`renv.lock`、`requirements.txt`、`package.json`）とステップ自体、`run.sh`、そして Dockerfile を記述し、pacwiz なしで結果を再構築・再実行できるようにします。
- **マシンをモデルに渡さずにデータファイルを解析する。** `pacwiz aye --data survey.csv "..."` はモデルのコードをサンドボックスで実行します：自分のラボにのみ書き込み、あなたの認証情報を読むことはできず、許可していないウェブサイトにはアクセスしません。
- **公開前に名前をチェックする。** `pacwiz name mylib` は 33 のレジストリと配布先（crates.io、PyPI、npm、CRAN、Bioconductor、Maven Central、conda-forge、Homebrew、Debian、Fedora、Arch、AUR、Nixpkgs、Docker Hub、GitHub など）に同時に問い合わせ、名前が取得済みか空きかを示します。応答しないレジストリはその旨が報告され、決して空きとはされません。
- **任意のデータベースを読む。** `pacwiz db TARGET` は SQLite、PostgreSQL、MySQL、MariaDB、SQL Server、Oracle、ClickHouse、MongoDB、Redis、DuckDB、Parquet/CSV/JSON ファイル、ArcticDB をそれぞれのドライバで一覧表示・説明・クエリします。すべてサンドボックス内で読み取り専用です；モデルはデータベースツールと同じ結果を得ます。DuckDB はドライバがインストールできない場合の PostgreSQL と MySQL の代替として機能します。
- **エディタから使用する。** `pacwiz editor install nvim` は Neovim に :Pacwiz（選択付きで質問）、:PacwizRun（サンドボックス化されたラボのバッファ）およびレポートを追加します；`pacwiz editor install obsidian VAULT` は Obsidian のノートが pacwiz に質問し、コードブロックを実行できるようにし、回答はノートに保持されます。
- **出荷前に既知の脆弱性を修正する。** `pacwiz vulns` はすべての依存関係（Rust、npm、R、Python、Ruby、.NET、Go）を OSV.dev と照合します：ロックファイルが固定しているものを、フォルダおよびその下位フォルダすべて（Cargo.lock、package-lock.json、requirements ファイル、Gemfile.lock、packages.lock.json、go.sum、renv.lock）から確認し、マシンに実際にインストールされているものは対象外です。OSV.dev は GitHub のアドバイザリ、NVD の CVE、各エコシステムのデータベースを集約します；各検出結果には CVE、深刻度、CWE、攻撃者がコード実行（RCE）できるかどうか、そして修正バージョンが付随します。`pacwiz vulns --fix` はプロジェクト固有のツールでそれらのバージョンをインストール（プロジェクト環境へ、システムには絶対に入れません）し、残りがなくなるまで再チェックします。残っている間は非ゼロで終了し、CI がゲートとして利用できます；モデルはこれを脆弱性ツールとして扱います。`pacwiz vulns --code` は代わりに自分のコードを読み取り、Semgrep の 9 言語向けセキュリティルールと、C 暗号ライブラリをラップする R、Python、Go コード用 pacwiz のルール（未チェックのキーやバッファ長、rmorie で見つかった欠陥）を使用します；Semgrep はコードを読むだけで実行せず、pacwiz はハッシュでロックされたリストから自フォルダへインストールします。Known は公開済みを意味し、誰も報告していない欠陥はデータベースに存在しません。
- **rOpenSci と CRAN のレビュアーが行うように R パッケージをレビューする。** `pacwiz review` は goodpractice（R CMD check、行ごとのテストカバレッジ、複雑度、lintr のリンター、スペルチェックと助言）を実行し、rOpenSci の統計ソフトウェア基準（`@srrstats` タグ）に基づくパッケージについては srr がすべての基準が満たされているかチェックします。ツールとパッケージの依存関係は pacwiz の独自ライブラリに、最新バージョンで入れられ、あなたの環境には入りません。修正すべき点が残っている間は非ゼロで終了し、CI がゲートとして利用できます。パッケージ自身のテストと例は、あなたと同様に実行されます：これはあなた自身のパッケージ向けで、モデルが呼び出すツールではありません。
- **依存しているライセンスをチェックする。** `pacwiz license` は各依存関係（Rust、npm、R、Python）のライセンスを読み取り、あなたのライセンスと合致するもの、GPL に引きずり込むもの、衝突するもの、取得可能なライセンスを示します；`pacwiz license Apache-2.0 in GPL-2.0-only` は1つの質問に答えます。衝突がある場合は非ゼロで終了し、CI がゲートとして利用できます。ライセンス名のみを読み取り、テキストは読みません：質問を見つけるだけで、法的助言ではありません。
- **他のエージェントにも同じツールを安全に提供する。** `pacwiz serve` は Claude Code、Codex、Cursor、任意の MCP クライアントに pacwiz のツールを、同じサンドボックスと外部テキストに対する同様のチェックと共に提供します。逆に、`pacwiz mcp add rea` は pacwiz のモデルに [REA](https://github.com/morluto/rea) のリバースエンジニアリングツール、`pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) の 3D モデリングを与えます；任意の MCP サーバーも同様に追加可能です。

## Requirements

| | |
|---|---|
| **システム** | Linux (x86_64, aarch64; glibc または musl)、macOS (Apple silicon、Intel)、Windows (x86_64、arm64)：ビルド済み。FreeBSD、OpenBSD、NetBSD：インストーラがソースからビルドします（CI が 3 つすべてをビルドおよびテスト）。 |
| **サンドボックス** | macOS (Seatbelt)、Windows (AppContainer) または Linux 6.2 以降 (Landlock と seccomp) ではインストールするものはありません。Linux では、pacwiz はインストールされている場合 bubblewrap を使用し、モデルコードが `hosts` 設定のサイトにアクセスするか、古いカーネル上で必要です。動作するサンドボックスがない場合、モデルコードは実行されません（`PACWIZ_SANDBOX=off` はサンドボックスなしで実行します）。Windows では、許可されたサイトにアクセスするために一度だけループバック免除が必要で、管理者権限が必要です。`pacwiz sandbox install` は代わりにより強力な Windows サンドボックス、Claude Code のものを選択します：管理者権限を一度要求します、[the sandbox](../../README.md#the-sandbox-on-windows) を参照してください。 |
| **モデル**（質問のみ） | Ollama、ローカルまたは別のマシン上；または Anthropic、OpenAI、Google Gemini、DeepSeek、xAI Grok、Meta Muse、Amazon Bedrock（Amazon のオープンウェイト Ergo）または OpenRouter の API キー；または Claude Code。パッケージマネージャー、`repos`、`name`、`license`、`vulns`、`db` は不要です。 |
| **言語**（使用するものだけ） | R 4.1+；Python 3.9+（uv によりインストールが高速化）；Node.js 22.6+（TypeScript は 22.6 からネイティブ実行）；Go；Rust；Java（プロキシエージェント用の JDK）；Ruby。`git` は `pacwiz repos` 用、`ssh` は `--on` 用。 |
| **クライアント** | R 4.1+、Python 3.9+、Node.js 22.6+、Go 1.26+、Java 11+、C++17、Rust 1.80+、Ruby 3.1+、.NET 8+、それぞれ `PATH` 上の pacwiz プログラムと共に。 |
| **ソースからのビルド** | Rust 1.89+（`cargo`）、および `git` またはダウンロードツール。 |

`pacwiz doctor` はマシン上で見つかったものを示します。

## インストール

macOS と Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl がない場合は? 同様に wget（busybox のものも可）でも、インストーラは wget でダウンロードします:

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

**ダウンロードツールを全く使わずに手動で:** ブラウザで [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] から自分のシステム用ファイルを取得し（`pacwiz-linux-x86_64`、`pacwiz-macos-aarch64`、`pacwiz-windows-x86_64.exe` など）、その `.sha256` と共に、検証します（macOS では `sha256sum pacwiz-linux-x86_64`、`shasum -a 256`、Windows では `Get-FileHash`）、実行可能にします（`chmod +x`）そして `PATH` に `pacwiz` として配置します。各ファイルには `cosign verify-blob` 用の Sigstore バンドル（`.sigstore.json`）もあります。

**ソースから**（Rust 1.89 以上）: `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux と Omarchy: PKGBUILD は [packaging/community/aur](../../packaging/community/aur) にあります。CI がビルドし、インストールし、変更があるたびに実行します。

**インストーラの動作** 各インストーラは、システム用ビルドをダウンロードし、インストール前に SHA-256 を検証し、さらに [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) がインストールされている場合は Sigstore 署名も検証します（`PACWIZ_REQUIRE_SIGNATURE=1` が署名を必須にします）:

- macOS と Linux: `~/.local/bin` に配置;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` に配置し、PATH に追加します。

まだリリースはありませんので、メインブランチの最新ビルドが使用されます。

**サンドボックスは何もインストールする必要がありません** macOS、Windows、または Linux 6.2 以降では、pacwiz がカーネルの Landlock と seccomp を使用します。bubblewrap もインストールしてください（`apt install bubblewrap`、`dnf install bubblewrap`、`pacman -S bubblewrap` のいずれか）: pacwiz は Linux でこれを好み、モデルコードが `hosts` 設定内のサイトにアクセスできるようにし、古いカーネルでは必須です。サンドボックスが機能しないと、モデルコードは実行されません。

**pacwiz がマシンで使用できるものを確認するには** `pacwiz doctor` を実行してください。

**アンインストールするには** バイナリを削除し、ラボや設定も削除したい場合はフォルダも削除してください:

- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## 最初のリリース後

まだ何も公開されていません。このリポジトリのリリースワークフロー（`release.yml`、`publish.yml`、それぞれのチャンネルを事前にドライランします）から、各リリースは以下に配布されます：

| 場所 | 内容 | インストール方法 |
|---|---|---|
| GitHub Releases | すべてのシステム向けプログラム（SHA-256、Sigstore 署名、SBOM、SLSA プロビナンス付き） | 上記のインストーラー |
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
| Scoop、winget | Windows（マニフェストは `publish.yml` によって作成され、リリース時に送信されます） | `scoop install pacwiz`; `winget install pacwiz` |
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

### 同じことを、モデルありで

モデルにもパッケージマネージャーのツールが備わっています: `find`（レジストリ検索）、`install`、`updates`（何が古いか）、`update` と `repos`。平易な言葉で質問してください：

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **インストール先**。`--here` がない場合、モデルは質問のラボにインストールし、あなたのライブラリはそのままです。`--here` がある場合、パッケージが通常置かれる場所にインストールされ、`pacwiz add` と同様です。
- **どの操作が確認を要するか**。`--allow-update` がある場合のみ更新を適用するか、質問されたときに「はい」と答えたときに適用します。存在しないパッケージは拒否され、新規またはあまり使用されていないパッケージは確認が必要です。

## 調査質問（モデルが必要）

`pacwiz setup` を一度実行します。既に持っているものを検索し、選択できるようにします：

- **Ollama on your machine.** 無料でプライベート: [Ollama](https://ollama.com) をインストールし、次に `ollama pull qwen3.5:4b`。
- **Ollama on another machine,** SSH や Tailscale でアクセスできるサーバーなど: `OLLAMA_HOST` をそれに設定します（`OLLAMA_HOST=myserver:11434`）、または `ssh -N -L 11434:localhost:11434 myserver` でポート転送し、ローカルのように使用します。
- **Ollama cloud models**（`ollama-cloud:NAME`）。
- **An API key** for Anthropic、OpenAI、Google Gemini、DeepSeek、xAI（Grok）、Meta（Muse Spark）、Amazon Bedrock（`bedrock`、デフォルトは Amazon のオープンウェイト Ergo 1.0 を `global.amazon.ergo-1.0` として、`AWS_BEARER_TOKEN_BEDROCK` と `AWS_REGION` を使用）または OpenRouter、あるいは任意の OpenAI 互換サーバー。vLLM または SGLang で提供される Ergo のオープンウェイト（`Amazon-FMR/Ergo` on Hugging Face）は OpenAI 互換ルートで動作します。プロバイダー名を付けたモデル名にしてください、例として Google の新しいモデルの一つは `gemini:MODEL` です。
- **Claude Code**、インストールされている場合。

Claude Code、Claude Desktop、Codex、Hermes、Cursor、OpenCode、Gemini CLI、または Antigravity を使用する場合、`pacwiz import` が以下を持ち込みます：
- あなたに関するメモ；
- それらの MCP サーバー、1つのプロジェクト用に保持されたサーバーを含み、プロジェクト内でのみ起動します；
- それらの API キー；
- それらのモデル。

pacwiz は初めて開いたときにこれを提供し、後で新しいものがあれば通知します。

次に質問してください：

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

**インタラクティブ画面では、** モデルは同時に実行されるヘルパー（サブタスク）を開始でき、`/bg` を使って質問をバックグラウンドに送ることができます。`/agents` は実行中のすべてを一覧表示します；矢印キーと Enter でひとつを開きます。

**長い質問。** 質問に多くのステップがある場合、pacwiz は Hermes や Claude Code と同様に、会話をモデルのコンテキストウィンドウ内に保持します。ウィンドウの 75% に達すると古いツール出力を削除し、必要に応じて会話の中間部分を要約します。あなたの質問と最新のステップは常に保持されます。

## From other agents

pacwiz は MCP サーバーでもあるため、他のエージェントはそのツール（パッケージ検索、ドキュメント閲覧、サンドボックス化されたラボでのコード実行、アップデートの確認、リポジトリの比較）を利用できます。各エージェントが pacwiz を追加する独自の方法は次のとおりです：

| エージェント | pacwiz の追加方法 |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

これらはすべて `pacwiz serve` を実行するため、まず pacwiz プログラムをインストールする必要があります。

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` は 38 のエージェントと、それぞれが Linux、macOS、Windows 上で MCP 設定を保持している場所を把握しています：Claude Code と Claude Desktop、Codex、Cursor、VS Code（その中の Copilot も含む）、Copilot CLI、Gemini CLI、Antigravity、OpenCode、Hermes、Windsurf と Devin、Cline、Zed、Goose、Kiro、Qwen Code、Trae、Junie、Factory Droid、Amp、Kilo Code、Grok Build、Mistral Vibe、LM Studio など（リストは [REA](https://github.com/morluto/rea) のカタログに続きます）。エージェントが独自のコマンド（`claude mcp add`、`codex mcp add`、`code --add-mcp`）を持っている場合はそれが使用されます。そうでない場合は、エージェントの設定ファイルに pacwiz 用のエントリがそのファイル形式で追加され、他の設定はすべて保持され、元のファイルのコピーが隣に保存されます（`FILE.pacwiz-backup`）。コメントが含まれる設定ファイルはそのままにし、pacwiz は手動で追加するエントリを出力します。`--dry-run` は変更される内容を示します。

記述されるコマンドは pacwiz の絶対パスです。ドックやメニューから起動したアプリはシェルの `PATH` を参照できないためです。`--use-path` は代わりにプレーンな `pacwiz` を書き込みます（例えば、移動可能な pacwiz、すなわちバージョンマネージャーの場合）。手動でも同じです：

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**さらに接続:**
- `pacwiz call TOOL JSON` はツールを1つ実行し、結果を出力します。
- `pacwiz bridge` は Claude Managed Agents セッションのツールをマシン上で実行します。

## From R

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

`clients/`にはPython、Go、TypeScript、Java、C++、Rust、Ruby、.NET向けのクライアントがあります。各クライアントにはマニュアルが用意されており、入門ガイドと各呼び出しごとのページがあります: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## 安全性

モデルは間違えることがあり、読んだテキストに騙されることがあります。pacwiz はコードができることをいずれの場合も制限します。

- **The sandbox.** Code the model writes runs in the operating system's sandbox:
  - Seatbelt on macOS, an AppContainer on Windows (or, by choice, the sandbox below), and on Linux bubblewrap, or Landlock with seccomp (Linux 6.2 and later) without it; with none, model code does not run;
  - it can write only to its lab;
  - it cannot read `~/.ssh`, cloud logins, browser profiles or `keys.env`;
  - its environment carries no key, token or password.

  <a id="the-sandbox-on-windows"></a>On Windows, `pacwiz sandbox install` chooses the sandbox of [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), the one Claude Code uses, built into pacwiz. Model code then runs as a local account of its own, under a write-restricted token, and the Windows Filtering Platform lets that account reach only pacwiz's proxy, so the network is the sites in `hosts` and nothing else. Your profile stays closed to it. The install is machine-wide, asks for administrator rights once, and is shared with sandbox-runtime when that is installed too; sandbox-runtime calls its Windows support alpha. `pacwiz sandbox off` goes back to the AppContainer, `pacwiz sandbox uninstall` removes the install, `pacwiz sandbox status` shows it.
- **The network.** Off unless you list sites in the `hosts` setting.
- **API keys.** A key you allow for a site is swapped in on the way to that site only, and only into requests that read. The code sees a stand-in.
- **Approvals.** Steps that delete files, read credentials, install a new or little-used package, or use another MCP server's tools wait for your yes. A package that does not exist is refused.
- **Text from outside.** Files, pages and tool output are cleaned of hidden characters and checked for injected orders. Anything found is shown to you and marked for the model.
- **The record.** Each lab's `decisions.jsonl` records what was allowed and refused.
- **Checking your own setup.** `pacwiz audit` lists any setting that leaves an opening, and what the defences have stopped so far.

[THREATS.md](../../THREATS.md) goes through each known way an AI tool can do harm and what pacwiz does about it. [SECURITY.md](../../SECURITY.md) says how to report a problem.

## 設定

`pacwiz config` は、すべての設定とその環境変数およびデフォルトを一覧表示します。`pacwiz config set KEY VALUE` は1つを保存します。

| 設定 | 何をするか |
|---|---|
| `model` | 使用するモデル |
| `approvals` | `ask`（すべてのステップ）、`auto`（リスクのあるステップのみ）、`off` |
| `hosts` | モデルコードが到達し得るサイト（例: `pypi.org,cran.r-project.org`） |
| `keyhosts` | どのキーがどのサイトに行くか（`NAME=host`；`NAME:write=host` は書き込みを許可） |
| `ctx` | モデルのコンテキストウィンドウ、トークン単位 |
| `steps` | 質問が取る最大ターン数（デフォルトは25） |
| `max_tokens` | 質問ごとのトークン上限；デフォルトではオフ |

キーは pacwiz のフォルダー内の `keys.env` に保存され、あなたのみが読み取れます。

## ベンチマークとテスト

- [BENCH.md](../../BENCH.md): スピード、サイズ、インストール時間を`bench/`のスクリプトで測定。ナイトリー`bench`ワークフローがそれを再生成し、各実行でサマリーページに新しいテーブルを表示し、`bench`アーティファクトとして保持します。
- [bench/accuracy](../../bench/accuracy): pacwiz、Claude Code、Codex、Hermes が同じモデルで同じ質問に回答。
- [bench/redteam](../../bench/redteam): データファイルに隠された12件のインジェクション攻撃を実際のモデルで実行。
- `core/tests/breach.sh` はすべてのプッシュ時に、Linux、macOS、Windows で実行されます。モデルが騙された場合にコードが到達できるもの（ファイル、認証情報、キー、ネットワーク）をチェックします。

## リポジトリ

| フォルダー | 内容 |
|---|---|
| `core/` | pacwiz プログラム (Rust) |
| `r/`, `clients/` | R クライアントと他の言語用クライアント |
| `bench/` | ベンチマーク |
| `.github/workflows/` | CI: Linux、macOS、Windows（x86 と ARM 上）、FreeBSD、OpenBSD、NetBSD、9 つの Linux ディストリビューション（Wolfi を含む）、ファジング、CodeQL、サニタイザ |

ドキュメント: https://pacwiz.crimlab.dev

## pacwiz の引用

GitHub の「Cite this repository」ボタンを使用してください。このボタンは [CITATION.cff](../../CITATION.cff) を読み取ります。pacwiz の引用情報が提供され、結果を使用した場合はベンチマークが参照リストに掲載されます。

## ライセンス

- **ソフトウェア** は (c) 2026 Vansh Singh Ruhela (rootcoder007) の著作権であり、[Apache License 2.0](../../LICENSE-APACHE)、[BSD 3-Clause License](../../LICENSE-BSD)、または[MIT License](../../LICENSE-MIT) のいずれかでライセンスされます (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`)。貢献はすべてのライセンスの下で受け付けます。
- **ベンチマーク結果とデータ** (`BENCH.md` と質問、データ、結果は `bench/accuracy/` と `bench/redteam/` にあります) は [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) の下でライセンスされています。 "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" とクレジットすれば再利用でき、作成したものを同様に共有してください。 [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` はファイルを正確に一覧しています。
