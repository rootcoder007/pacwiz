<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · **日本語** · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> 日本語: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz は 7 つの言語のパッケージをインストールおよび更新し、git リポジトリのコピーを追跡し、モデルを提供すればサンドボックス内でコードを実行して研究質問に答えます。

パッケージマネージャーは AI なしで単独で動作します。モデルがあれば、平易な言葉で指示できます：これらのパッケージをインストール、何が古いかを確認、これらのマネージャーを更新、など。

## リポジトリの散在と pacwiz がそれに対して行うこと

コーディングエージェントは自由にクローンやコピー、ワークツリーの追加を行い、同じプロジェクトが多数のフォルダーや複数のマシンに散らばります。pacwiz が開発されているラップトップで、`pacwiz repos` が 2026-12-09 に見つかりました:

| | |
|---|---|
| プロジェクト | 49 |
| それらのコピー（クローン、コピーされたフォルダー、ワークツリー） | 258 |
| ワークツリー | 151 |
| 1つのプロジェクトの最大コピー数 | 60 |
| プッシュされなかったコミットを保持しているコピー | 104 |
| リモートより遅れているコピー | 128 |
| 余分なコピー（メインが欠いているものが何もない） | 83 |

遅れているコピーで行われた作業は、プッシュ時に GitHub 上の既存の作業を取り消す可能性があります。余分なコピーに残された作業は失われやすいです。pacwiz はこれらを管理します:

- `pacwiz repos` は各コピーを最初のコミットでグループ化し、メインのものに名前を付け、各コピーが現在か、遅れているか、プッシュされていないコミットや変更されたファイルを保持しているか、あるいは余分かを示します。
- `pacwiz repos check --push` はプッシュが危険なコピーでステータス 1 で終了し、`pacwiz repos guard` はそのチェックを pre‑push フックとしてインストールします。`pacwiz repos check hook` は Claude Code フック用に同様の動作を行い、エージェントが古いコピーからプッシュしようとしたときに停止させます。
- `pacwiz repos sync --apply` はメインのコピーを fast‑forward し、`pacwiz repos tidy --apply` は余分なコピーを attic に移動し、決して削除しません。
- `pacwiz repos --on laptop,server` はマシン間でも同様に、ssh 経由で実行します。
- モデルはこれを `repos` ツールとして持ち、どのフォルダーが実際のリポジトリか不明なときにコミットやプッシュの前に呼び出します。

## 用途

- **複数の言語で同時にプロジェクトをセットアップする。** `pacwiz add fixest pypi:polars npm:typescript` は各言語が期待する場所に各パッケージをインストールし、依存関係も処理します。
- **マシン全体を最新の状態に保つ。** `pacwiz up` は、認識している24のパッケージマネージャ（Homebrew、apt、apk、npm、uv、cargo、R、winget、Scoop など）に対し、何が古くなっているかを問い合わせ、マネージャが追跡しない git クローンや GitHub インストールもチェックします。 `pacwiz up --apply` はそれらを更新します。
- **リポジトリの誤ったコピーで作業するのを防止する。** 同じプロジェクトが複数箇所にクローンされている場合、`pacwiz repos` はどのコピーが最新で、どれが遅れているか、または未プッシュの作業があるかを示します。`pacwiz repos guard` は古いコピーからのプッシュを阻止するチェックを追加します。`pacwiz repos --on laptop,server` は ssh 経由で複数マシン上のコピーを比較し、どのマシンが最も新しいかを教えます。
- **実際のコードで統計的主張を検証する。** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` はモデルを実行し、数値とそれを生成したコードで回答します。すべてのステップが保存され、`pacwiz replay` はパッケージ更新後に再実行して何が変わったかを示します。
- **レビュアーに答えだけでなく環境全体を提供する。** `pacwiz export LAB` は質問の各ステップでロードされた内容を正確なバージョン（`renv.lock`、`requirements.txt`、`package.json`）とともに記録し、ステップ自体、`run.sh`、Dockerfile も出力します。これにより pacwiz なしで結果を再構築・再実行できます。
- **マシンをモデルに渡さずにデータファイルを解析する。** `pacwiz aye --data survey.csv "..."` はモデルのコードをサンドボックスで実行します：自分のラボにのみ書き込み、あなたの認証情報を読むことはできず、許可していないウェブサイトにもアクセスしません。
- **公開前に名前をチェックする。** `pacwiz name mylib` は 33 のレジストリと配布先に同時に問い合わせ（crates.io、PyPI、npm、CRAN、Bioconductor、Maven Central、conda-forge、Homebrew、Debian、Fedora、Arch、AUR、Nixpkgs、Docker Hub、GitHub など）名前が取得済みか空きかを示します。応答しないレジストリはその旨が報告され、決して空きとして扱われません。
- **任意のデータベースを読み取る。** `pacwiz db TARGET` は SQLite、PostgreSQL、MySQL、MariaDB、SQL Server、Oracle、ClickHouse、MongoDB、Redis、DuckDB、Parquet/CSV/JSON ファイル、ArcticDB をそれぞれ専用ドライバで一覧表示・説明・クエリします。すべて読み取り専用でサンドボックス内です；モデルはデータベースツールと同じ結果を得ます。DuckDB はドライバがインストールできない場合の PostgreSQL と MySQL の代替として機能します。
- **エディタから利用する。** `pacwiz editor install nvim` は Neovim に :Pacwiz（選択付きで質問）、:PacwizRun（サンドボックス化されたラボ内のバッファ）およびレポートを追加します；`pacwiz editor install obsidian VAULT` は Obsidian のノートから pacwiz に質問し、コードブロックを実行でき、回答がノートに保存されます。
- **出荷前に既知の脆弱性を修正する。** `pacwiz vulns` はすべての依存関係（Rust、npm、R、Python、Go）を OSV.dev と照合します。OSV.dev は GitHub のアドバイザリ、NVD の CVE、各エコシステムのデータベースを集約し、CVE、深刻度、CWE、攻撃者がコード実行できるか（RCE）や修正バージョンを報告します。`pacwiz vulns --fix` はプロジェクト固有のツールでそれらのバージョンをインストール（プロジェクト環境へ、システムには絶対に入れません）し、残りがなくなるまで再チェックします。残っている間は非ゼロ終了コードになるため CI でゲートできます；モデルはこれを vulns ツールとして扱います。Known は公開済みを意味し、未報告の欠陥はデータベースに含まれません。
- **依存しているライセンスをチェックする。** `pacwiz license` はすべての依存関係（Rust、npm、R、Python）のライセンスを読み取り、あなたのライセンスと合致するもの、GPL に引きずり込まれるもの、衝突するもの、取得可能なライセンスを示します；`pacwiz license Apache-2.0 in GPL-2.0-only` は単一の質問に回答します。衝突がある場合は非ゼロ終了コードになるため CI でゲートできます。ライセンス名のみを読み取り、本文は読みません：質問を見つけ出すだけで、法的助言ではありません。
- **他のエージェントにも安全に同じツールを提供する。** `pacwiz serve` は pacwiz のツールを Claude Code、Codex、Cursor、任意の MCP クライアントに提供し、同じサンドボックスと外部テキストに対する同一のチェックを適用します。

## インストール

macOS と Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux と Omarchy: PKGBUILD は [packaging/community/aur](../../packaging/community/aur) にあります。CI がビルドし、インストールし、変更ごとに実行し、最初のリリース時に AUR に送られます（`yay -S pacwiz` の後）。

**インストーラが行うこと。** 各インストーラはシステム用のビルドをダウンロードし、インストール前に SHA-256 をチェックします:
- macOS と Linux: `~/.local/bin` に配置;
- Windows: `%LOCALAPPDATA%\pacwiz\bin` に配置し、PATH に追加します。

まだリリースはありませんので、メインブランチの最新ビルドが使用されます。

**サンドボックスは何もインストールする必要がありません** macOS、Windows、または Linux 5.13 以降で。Linux では pacwiz がカーネルの Landlock と seccomp を使用します。モデルコードが `hosts` 設定のサイトに到達する必要がある場合、またはカーネルが古い場合は bubblewrap もインストールしてください（`apt install bubblewrap`、`dnf install bubblewrap` または `pacman -S bubblewrap`）。

**pacwiz がマシンで使用できるものを確認するには、** `pacwiz doctor` を実行してください。

**アンインストールするには、** バイナリと、ラボや設定も削除したい場合はそのフォルダを削除します:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## パッケージマネージャー（モデル不要）

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** はパッケージマネージャー自身の更新コマンドを1つずつ実行します。root が必要なマネージャーは実行用に表示されますが、pacwiz が実行することはありません。

**`pacwiz repos`** は各コピーのブランチ、ワークツリー、スタッシュ、ステージされたファイル、変更されたファイル、未追跡ファイルを読み取ります。要求がない限り取得は行いません（`pacwiz repos sync --apply`）。

### 同じことをモデルと共に

モデルにもパッケージマネージャーのツールがあります：`find`（レジストリを検索）、`install`、`updates`（何が古いか）、`update` と `repos`。平易な言葉で尋ねてください：

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **インストール先**。`--here` がない場合、モデルは質問のラボにインストールし、あなたのライブラリはそのままです。`--here` がある場合、パッケージが通常置かれる場所にインストールされ、`pacwiz add` と同様です。
- **確認が必要なこと**。`--allow-update` がある場合、または質問されたときに「はい」と答えたときだけ更新を適用します。存在しないパッケージは拒否され、新規またはあまり使われていないパッケージは確認が必要です。

## 研究質問（モデルが必要）

`pacwiz setup` を一度実行します。既に持っているものを探し、選択できるようにします：

- **お使いのマシン上の Ollama。** 無料でプライベート: インストール [Ollama](https://ollama.com), その後 `ollama pull qwen3.5:4b`。
- **別のマシン上の Ollama、** たとえば SSH や Tailscale でアクセスできるサーバー: `OLLAMA_HOST` をそれに設定 (`OLLAMA_HOST=myserver:11434`)、または `ssh -N -L 11434:localhost:11434 myserver` でポート転送し、ローカルのように使用します。
- **Ollama クラウドモデル** (`ollama-cloud:NAME`)。
- **Anthropic、OpenAI、Google Gemini、DeepSeek、xAI（Grok）、Meta（Muse Spark）または OpenRouter、あるいは任意の OpenAI 互換サーバー用の API キー。** プロバイダー名でモデルを命名し、たとえば Google の新しいモデルの一つは `gemini:MODEL` とします。
- **Claude Code**、インストールされている場合。

Claude Code、Claude Desktop、Codex、Hermes、Cursor、OpenCode、Gemini CLI、または Antigravity を使用する場合、`pacwiz import` が以下を引き継ぎます：
- 彼らのあなたに関するノート；
- 彼らの MCP サーバー、プロジェクトごとに保持され、そのプロジェクト内でのみ起動するサーバーを含む；
- 彼らの API キー；
- 彼らのモデル。

pacwiz は初めて開くときにこれを提供し、後で新しいものがあれば通知します。

次に質問してください：

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**質問が生成するもの。** 各質問はラボで実行されます：独自のパッケージライブラリを持つフォルダーです。コード、出力、すべてのステップ、およびそれに関するすべての決定が保持されます。

**ラボ用コマンド:**
- `pacwiz labs` はそれらを一覧表示します。
- `pacwiz replay LAB` はラボを再実行し、変更点を報告します。

**オプション:**
- `--allow-install` はモデルがラボにパッケージをインストールできるようにします。
- `--here` はあなた自身の R または Python、現在のフォルダー、そして普段使っているライブラリを使用します。

**インタラクティブ画面では、** モデルは同時に実行されるヘルパー（サブタスク）を開始でき、`/bg` で質問をバックグラウンドに送ることができます。`/agents` は実行中のすべてを一覧表示します；矢印キーと Enter でひとつを開きます。

**長い質問。** 質問に多くのステップがある場合、pacwiz は Hermes や Claude Code と同様に、会話をモデルのコンテキストウィンドウ内に保持します。ウィンドウの 75% に達すると古いツール出力を削除し、必要に応じて会話の中間部分を要約します。質問と最新のステップは常に保持されます。

## 他のエージェントから

pacwiz は MCP サーバーでもあり、他のエージェントはそのツール（パッケージ検索、ドキュメント閲覧、サンドボックス化されたラボでのコード実行、アップデートの確認、リポジトリ比較）を利用できます:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**さらに接続:**
- `pacwiz call TOOL JSON` は 1 つのツールを実行し、結果を出力します。
- `pacwiz bridge` は、あなたのマシン上で Claude Managed Agents セッションのツールを実行します。

## From R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

`clients/` に Python、Go、TypeScript、Java、C++、Rust 用のクライアントがあります。各クライアントにはマニュアルがあり、入門ガイドと各呼び出しごとのページが用意されています: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## 安全性

モデルは間違えることがあり、読んだテキストに騙されることがあります。pacwiz はコードが何をできるかをいずれの場合も制限します。

- **サンドボックス。** モデルが書くコードはオペレーティングシステムのサンドボックス内で実行されます：
  - macOS では Seatbelt、Windows では AppContainer、Linux では seccomp を伴う Landlock（コードが許可されたサイトに到達する可能性がある場合やカーネルが 5.13 未満の場合は bubblewrap）を使用します；
  - 書き込みは自分のラボにのみ可能です；
  - `~/.ssh`、クラウドログイン、ブラウザプロファイル、または `keys.env` を読むことはできません；
  - 環境にはキー、トークン、パスワードが含まれていません。
- **ネットワーク。** `hosts` 設定でサイトをリストアップしない限り、ネットワークはオフです。
- **API キー。** サイト用に許可したキーは、そのサイトへ向かう途中でのみ差し替えられ、読み取りリクエストにのみ使用されます。コードは代替キーを見るだけです。
- **承認。** ファイル削除、認証情報の読み取り、新規またはあまり使用されていないパッケージのインストール、別の MCP サーバーのツール使用などのステップは、あなたの許可を待ちます。存在しないパッケージは拒否されます。
- **外部からのテキスト。** ファイル、ページ、ツールの出力は隠し文字が除去され、注入された指示がチェックされます。検出されたものはすべてあなたに表示され、モデル用にマークされます。
- **記録。** 各ラボの `decisions.jsonl` は許可されたものと拒否されたものを記録します。
- **自分の設定の確認。** `pacwiz audit` は開口部を残す設定と、これまで防御が阻止した内容を一覧します。

[THREATS.md](../../THREATS.md) は、AI ツールが危害を加えることが知られている各方法と pacwiz がそれに対して行うことを解説しています。  
[SECURITY.md](../../SECURITY.md) は、問題の報告方法を示しています。

## 設定

`pacwiz config` は、すべての設定とその環境変数およびデフォルトを一覧表示します。`pacwiz config set KEY VALUE` は1つを保存します。

| 設定 | 何をするか |
|---|---|
| `model` | 使用するモデル |
| `approvals` | `ask`（すべてのステップ）、`auto`（リスクのあるステップのみ）、`off` |
| `hosts` | モデルコードが到達し得るサイト、例として`pypi.org,cran.r-project.org` |
| `keyhosts` | どのキーがどのサイトに行くか（`NAME=host`；`NAME:write=host` が書き込みを許可） |
| `ctx` | モデルのコンテキストウィンドウ（トークン数） |
| `steps` | 質問が取る最大ターン数（デフォルトは25） |
| `max_tokens` | 質問ごとのトークン上限；デフォルトでは無効 |

キーは pacwiz のフォルダー内の `keys.env` に保存され、あなたのみが読み取れます。

## ベンチマークとテスト

- [BENCH.md](../../BENCH.md): 速度、サイズ、インストール時間を、`bench/` のスクリプトで測定し、main へのプッシュごとに更新。
- [bench/accuracy](../../bench/accuracy): pacwiz、Claude Code、Codex、Hermes が同じモデルで同じ質問に回答。
- [bench/redteam](../../bench/redteam): データファイルに隠された 12 のインジェクション攻撃を実際のモデルで実行。
- `core/tests/breach.sh` は各プッシュ時に、Linux、macOS、Windows で実行されます。モデルが騙された場合にコードが到達できるもの（ファイル、認証情報、キー、ネットワーク）をチェックします。

## リポジトリ

| フォルダー | 内容 |
|---|---|
| `core/` | pacwiz プログラム (Rust) |
| `r/`, `clients/` | R クライアントと他の言語用クライアント |
| `bench/` | ベンチマーク |
| `.github/workflows/` | CI: Linux、macOS、Windows（x86 と ARM）、FreeBSD、OpenBSD、NetBSD、9 つの Linux ディストリビューション（Wolfi を含む）、ファジング、CodeQL、サニタイザ |

ドキュメント: https://pacwiz.crimlab.dev

## Citing pacwiz

GitHub の「Cite this repository」ボタンを使用してください。このボタンは [CITATION.cff](../../CITATION.cff) を表示します。pacwiz の引用情報を提供し、結果を使用する場合は、その参照にベンチマークが一覧表示されます。

## ライセンス

- **The software** は (c) 2026 Vansh Singh Ruhela (rootcoder007) の著作権であり、[Apache License 2.0](../../LICENSE-APACHE)、[BSD 3-Clause License](../../LICENSE-BSD)、または[MIT License](../../LICENSE-MIT) のいずれか（SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`）でライセンスされます。貢献はすべての3つの下で受け入れられます。
- **The benchmark results and data** (`BENCH.md` と `bench/accuracy/` および `bench/redteam/` の質問、データ、結果) は [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) の下でライセンスされています。 "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" とクレジットすれば再利用でき、同様の条件で共有できます。詳細は [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` がファイルを正確に一覧しています。
