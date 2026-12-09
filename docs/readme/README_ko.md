<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · **한국어** · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> 한국어: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source bdf8150fdd22c509 -->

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

pacwiz는 일곱 가지 언어의 패키지를 설치하고 업데이트하며, git 저장소 복사본을 추적하고, 모델을 제공하면 샌드박스에서 코드를 실행하여 연구 질문에 답합니다.

패키지 관리자는 AI 없이 독립적으로 작동합니다. 모델을 사용하면 평범한 말로도 요청할 수 있습니다: 이 패키지를 설치해 주세요, 어떤 것이 오래되었나요, 이 관리자를 업데이트해 주세요.

## 저장소 확산 및 pacwiz가 하는 일

코딩 에이전트는 자유롭게 클론하고 복사하며 워크트리를 추가하고, 동일한 프로젝트가 여러 폴더와 여러 머신에 존재하게 됩니다. pacwiz가 개발되는 노트북에서 `pacwiz repos`가 2026-12-09에 발견되었습니다:

| | |
|---|---|
| 프로젝트 | 49 |
| 복사본 (클론, 복사된 폴더, 워크트리) | 258 |
| 워크트리 | 151 |
| 하나의 프로젝트에 대한 최대 복사본 수 | 60 |
| 푸시되지 않은 커밋을 보유한 복사본 | 104 |
| 원격보다 뒤처진 복사본 | 128 |
| 여분 복사본 (메인 복사본에 없는 것이 없는) | 83 |

복사본이 뒤처진 상태에서 작업하면 푸시 시 GitHub에 이미 있는 작업을 되돌릴 수 있고, 여분 복사본에 남은 작업은 쉽게 사라질 수 있습니다. pacwiz는 이를 관리합니다:

- `pacwiz repos`은 각 복사본을 첫 커밋으로 그룹화하고, 메인 복사본에 이름을 붙이며, 각 복사본이 현재인지, 뒤처졌는지, 푸시되지 않은 커밋이나 변경된 파일을 보유하고 있는지, 혹은 여분인지 표시합니다.
- `pacwiz repos check --push`는 푸시하기 위험한 복사본에서는 1을 반환하고, `pacwiz repos guard`은 해당 검사를 pre‑push 훅으로 설치합니다; `pacwiz repos check hook`는 Claude Code 훅에 대해 동일하게 동작하므로, 에이전트가 오래된 복사본에서 푸시하기 전에 중단됩니다.
- `pacwiz repos sync --apply`은 메인 복사본을 fast‑forward하고; `pacwiz repos tidy --apply`은 여분 복사본을 다락방으로 이동시키며 절대 삭제하지 않습니다.
- `pacwiz repos --on laptop,server`은 ssh를 통해 여러 머신에 걸쳐 동일하게 수행합니다.
- 모델은 이를 `repos` 도구로 가지고 있으며, 어느 폴더가 실제 저장소인지 확신이 서지 않을 때 커밋하거나 푸시하기 전에 호출합니다.

## 사용법

- **한 번에 여러 언어로 프로젝트를 설정합니다.** `pacwiz add fixest pypi:polars npm:typescript`은 각 언어가 기대하는 위치에 각 패키지를 설치하고, 의존성을 함께 설치합니다.
- **전체 머신을 최신 상태로 유지합니다.** `pacwiz up`은 자신이 알고 있는 24개의 패키지 관리자에게 어떤 것이 오래됐는지 물어봅니다 (Homebrew, apt, apk, npm, uv, cargo, R, winget 및 Scoop 등). 또한 어떤 관리자가 추적하지 않는 git 클론과 GitHub 설치도 확인합니다. `pacwiz up --apply`는 이를 업데이트합니다.
- **잘못된 저장소 복사본에서 작업하는 것을 방지합니다.** 동일한 프로젝트가 여러 곳에 복제된 경우, `pacwiz repos`은 어떤 복사본이 최신이고 어떤 것이 뒤처져 있거나 푸시되지 않은 작업을 가지고 있는지 알려줍니다. `pacwiz repos guard`는 오래된 복사본에서 푸시를 차단하는 검사를 추가합니다. `pacwiz repos --on laptop,server`는 ssh를 통해 여러 머신의 복사본을 비교하고 어느 머신이 가장 최신인지 알려줍니다.
- **실제 코드를 사용해 통계적 주장을 검증합니다.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"`은 모델이 두 가지를 실행하고 숫자와 이를 만든 코드를 답변으로 제공합니다. 모든 단계가 보존되며, `pacwiz replay`은 패키지 업데이트 후 다시 실행해 무엇이 바뀌었는지 보여줍니다.
- **검토자에게 답변뿐 아니라 환경을 제공합니다.** `pacwiz export LAB`은 질문의 모든 단계가 로드된 내용을 정확한 버전(`renv.lock`, `requirements.txt`, `package.json`), 단계 자체, `run.sh` 및 Dockerfile을 기록하여 pacwiz 없이도 결과를 재구축하고 재실행할 수 있게 합니다.
- **머신을 모델에 넘기지 않고 데이터 파일을 분석합니다.** `pacwiz aye --data survey.csv "..."`은 모델의 코드를 샌드박스에서 실행합니다: 자신의 랩에만 쓰고, 사용자의 자격 증명을 읽을 수 없으며, 허용하지 않은 웹사이트에 접근하지 않습니다.
- **출시 전에 이름을 확인합니다.** `pacwiz name mylib`는 33개의 레지스트리와 배포처에 한 번에 문의합니다 (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub 등) 그리고 이름이 이미 사용 중인지, 자유로운지 알려줍니다. 응답하지 않는 레지스트리는 그렇게 보고되며, 절대로 자유하다고 표시되지 않습니다.
- **모든 데이터베이스를 읽습니다.** `pacwiz db TARGET`는 SQLite, PostgreSQL, MySQL 및 MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON 파일 및 ArcticDB를 각각 자체 드라이버를 통해 목록화, 설명 및 쿼리합니다. 모두 읽기 전용이며 샌드박스 내에서 수행됩니다; 모델은 DB 도구와 동일한 결과를 얻습니다. DuckDB는 해당 드라이버를 설치할 수 없는 경우 PostgreSQL 및 MySQL를 대신합니다.
- **편집기에서 사용합니다.** `pacwiz editor install nvim`은 Neovim에 :Pacwiz(선택과 함께 질문), :PacwizRun(샌드박스된 랩의 버퍼) 및 보고서를 추가합니다; `pacwiz editor install obsidian VAULT`은 Obsidian 노트가 pacwiz에 질문하고 코드 블록을 실행하도록 하며, 답변은 노트에 보관됩니다.
- **배포 전에 알려진 취약점을 수정합니다.** `pacwiz vulns`은 모든 의존성(Rust, npm, R, Python, Go)을 OSV.dev와 비교합니다. OSV.dev는 GitHub 권고, NVD의 CVE 및 각 생태계의 데이터베이스를 수집하며, 각 취약점에 대해 CVE, 심각도, CWE, 공격자가 코드를 실행할 수 있는지(RCE), 그리고 이를 해결하는 버전을 보고합니다. `pacwiz vulns --fix`는 프로젝트 자체 도구를 사용해 해당 버전을 설치합니다(프로젝트 환경에, 시스템에는 절대 설치되지 않음) 그리고 더 이상 남지 않을 때까지 다시 확인합니다. 하나라도 남아 있으면 비-제로(exit code)로 종료되어 CI에서 이를 게이트로 사용할 수 있습니다; 모델은 이를 vulns 도구로 갖습니다. Known는 공개된 것을 의미합니다: 아무도 보고하지 않은 결함은 어떤 데이터베이스에도 없습니다.
- **의존하는 라이선스를 확인합니다.** `pacwiz license`은 모든 의존성(Rust, npm, R, Python)의 라이선스를 읽고, 어떤 것이 귀하의 라이선스와 호환되는지, 어떤 것이 전체 프로그램을 GPL 아래로 끌어들이는지, 어떤 것이 충돌하는지, 그리고 어떤 라이선스를 선택할 수 있는지를 알려줍니다; `pacwiz license Apache-2.0 in GPL-2.0-only`은 하나의 질문에 답합니다. 충돌이 있으면 비-제로(exit code)로 종료되어 CI에서 이를 게이트로 사용할 수 있습니다. 라이선스 이름만 읽으며 텍스트는 읽지 않습니다: 질문을 찾아낼 뿐이며, 법적 조언이 아닙니다.
- **다른 에이전트에게도 동일한 도구를 안전하게 제공합니다.** `pacwiz serve`는 Claude Code, Codex, Cursor 및 모든 MCP 클라이언트에게 pacwiz의 도구를 동일한 샌드박스와 외부 텍스트에 대한 동일한 검사를 적용하여 제공합니다. 반대로, `pacwiz mcp add rea`은 pacwiz의 모델에 [REA](https://github.com/morluto/rea)의 리버스 엔지니어링 도구와 `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)의 3D 모델링을 제공하며, 어떤 MCP 서버도 같은 방식으로 추가할 수 있습니다.

## 요구 사항

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc 또는 musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): 바로 사용 가능한 빌드. FreeBSD, OpenBSD 및 NetBSD: 설치 프로그램이 소스에서 빌드(CI가 세 가지 모두 빌드하고 테스트). |
| **Sandbox** | macOS(Seatbelt), Windows(AppContainer) 또는 Linux 5.13 이상(Landlock 및 seccomp)에서는 설치할 것이 없습니다. Linux에서는 모델 코드가 `hosts` 설정의 사이트에 접근해야 하거나 커널이 오래된 경우 bubblewrap도 필요합니다. Windows에서는 허용된 사이트에 접근하려면 한 번만 필요한 루프백 면제가 필요하며, 이를 위해 관리자가 필요합니다. |
| **A model** (only for questions) | Ollama(당신의 머신 또는 다른 머신), 또는 Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse 또는 OpenRouter용 API 키; 혹은 Claude Code. 패키지 관리자 `repos`, `name`, `license`, `vulns` 및 `db`는 필요하지 않습니다. |
| **Languages** (only those you use) | R 4.1+; Python 3.9+ (uv가 설치를 더 빠르게 함); Node.js 22.6+ (TypeScript가 22.6부터 네이티브 실행); Go; Rust; Java (프록시 에이전트를 위한 JDK); Ruby. `git`는 `pacwiz repos`용, `ssh`는 `--on`용. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, 각각 `PATH`에 있는 pacwiz 프로그램과 함께. |
| **Building from source** | Rust 1.88+ (`cargo`), 그리고 `git` 또는 다운로드 도구. |

`pacwiz doctor`은(는) 당신의 머신에서 찾은 내용을 표시합니다.

## 설치

macOS 및 Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl이 없나요? wget(또는 busybox도 작동)으로도 동일하며, 설치 프로그램은 wget으로 다운로드합니다:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd`에서, 또는 스크립트를 파이프에서 실행할 수 없는 경우(`curl.exe`는 Windows 10 이상에 포함됨):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**다운로드 도구 없이 수동으로:** 브라우저에서 [최신 빌드](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` 등)에서 시스템에 맞는 파일을 가져와, 해당 `.sha256`와 함께 확인하고(`sha256sum pacwiz-linux-x86_64`, macOS에서는 `shasum -a 256`, Windows에서는 `Get-FileHash`), 실행 가능하게 만들고(`chmod +x`) `PATH`에 `pacwiz`로 넣으세요. 각 파일에는 `cosign verify-blob`용 Sigstore 번들(`.sigstore.json`)도 포함됩니다.

**소스에서** (Rust 1.88 이상): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux 및 Omarchy: PKGBUILD가 [packaging/community/aur](../../packaging/community/aur)]에 있습니다. CI가 이를 빌드하고 설치하며 모든 변경 시 실행합니다.

**설치 프로그램이 하는 일.** 각각은 시스템에 맞는 빌드를 다운로드하고 설치 전에 SHA-256을 확인합니다:
- macOS 및 Linux: `~/.local/bin`에;
- Windows: `%LOCALAPPDATA%\pacwiz\bin`에, 그리고 PATH에 추가합니다.

아직 릴리스가 없으므로 메인 브랜치의 최신 빌드를 사용합니다.

**샌드박스는** macOS, Windows 또는 Linux 5.13 이상에서는 아무 것도 설치할 필요가 없습니다. Linux에서는 pacwiz가 커널 자체의 Landlock 및 seccomp를 사용합니다. 모델 코드가 `hosts` 설정의 사이트에 도달해야 하거나 커널이 오래된 경우 bubblewrap도 설치하세요(`apt install bubblewrap`, `dnf install bubblewrap` 또는 `pacman -S bubblewrap`).

**pacwiz가 머신에서 사용할 수 있는 것을 확인하려면** `pacwiz doctor`을 실행하세요.

**제거하려면,** 바이너리를 삭제하고 실험실 및 설정까지 모두 제거하려면 해당 폴더도 삭제하세요:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## 첫 번째 릴리스 이후

아직 공개된 것이 없습니다. 각 릴리스는 이 저장소의 릴리스 워크플로우(`release.yml`, `publish.yml`, 릴리스 전에 모든 채널을 드라이런)에서 다음으로 진행됩니다:

| where | what | how you will install |
|---|---|---|
| GitHub Releases | 모든 시스템용 프로그램, SHA-256, Sigstore 서명, SBOM 및 SLSA provenance 포함 | 위의 설치 프로그램 |
| Homebrew | 프로그램 (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | 프로그램 및 Rust 클라이언트 | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python 클라이언트 | `pip install pacwiz` |
| npm | TypeScript 클라이언트 | `npm install pacwiz` |
| Go | Go 클라이언트 (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java 클라이언트 | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby 클라이언트 | `gem install pacwiz` |
| NuGet | .NET 클라이언트 | `dotnet add package Pacwiz` |
| r-universe, then CRAN | R 클라이언트 | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi 이미지 | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org의 저장소 |
| Scoop, winget | Windows (매니페스트는 `publish.yml`에 의해 만들어지고 릴리스 시 전송됨) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (패키지는 현재 준비 중이며, noqtis의 패키지와 마찬가지로 crimlab.dev 및 noqtis.dev의 T2 미러용) | `t2 install pacwiz` |

## 패키지 관리자 (모델 불필요)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** 은(는) 패키지 관리자의 자체 업데이트 명령을 하나씩 실행합니다. 루트 권한이 필요한 관리자는 여러분이 실행하도록 출력되며, pacwiz에 의해 실행되지 않습니다.

**`pacwiz repos`** 은(는) 각 복제본의 브랜치, 워크트리, 스태시 및 스테이징된, 변경된, 추적되지 않은 파일을 읽습니다. (`pacwiz repos sync --apply`) 요청하지 않으면 가져오지 않습니다.

### 동일하지만 모델 사용

모델도 패키지 관리자의 도구를 가지고 있습니다: `find` (레지스트리 검색), `install`, `updates` (업데이트가 필요한 항목), `update` 및 `repos`. 평범한 문장으로 물어보세요:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **설치 위치.** `--here` 없이 모델은 질문의 랩에 설치하고, 여러분의 라이브러리는 그대로 유지됩니다. `--here`을 사용하면 패키지가 일반적으로 위치하는 곳에 설치되며, `pacwiz add`와 동일합니다.
- **승인 필요 항목.** `--allow-update`와 함께일 때만 업데이트를 적용하거나, 물을 때 여러분이 예라고 답한 경우에만 적용합니다. 존재하지 않는 패키지는 거부되며, 새롭거나 거의 사용되지 않은 패키지는 여러분의 승인이 필요합니다.

## 연구 질문 (모델 필요)

`pacwiz setup`을 한 번 실행하세요. 이미 가지고 있는 것을 찾아보고 선택할 수 있게 해줍니다:

- **Ollama on your machine.** 무료 및 개인용: [Ollama](https://ollama.com)을 설치하고, 그 다음 `ollama pull qwen3.5:4b`.
- **Ollama on another machine,** SSH 또는 Tailscale을 통해 접근 가능한 서버와 같이: `OLLAMA_HOST`을 해당 서버에 설정하고 (`OLLAMA_HOST=myserver:11434`), 혹은 `ssh -N -L 11434:localhost:11434 myserver`으로 포트를 포워딩하여 로컬처럼 사용합니다.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **An API key** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) 또는 OpenRouter, 혹은 OpenAI 호환 서버. 제공자 이름을 모델명으로 지정하세요, 예를 들어 Google의 최신 모델 중 하나인 `gemini:MODEL`.
- **Claude Code**, 설치되어 있다면.

Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI 또는 Antigravity를 사용한다면, `pacwiz import`가 다음을 가져옵니다:
- 당신에 대한 그들의 노트;
- 그들의 MCP 서버, 하나의 프로젝트를 위해 보관된 서버 포함, 해당 프로젝트 내에서만 시작됩니다;
- 그들의 API 키;
- 그들의 모델.

pacwiz는 처음 열 때 이를 제공하고, 이후 새로운 내용이 있으면 알려줍니다.

그 다음 물어보세요:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** 각 질문은 랩(lab)에서 실행됩니다: 자체 패키지 라이브러리를 가진 폴더. 코드, 출력, 모든 단계 및 그에 대한 모든 결정을 보관합니다.

**Commands for labs:**
- `pacwiz labs` 목록을 표시합니다.
- `pacwiz replay LAB`가 랩을 다시 실행하고 변경된 사항을 보고합니다.

**Options:**
- `--allow-install`는 모델이 랩에 패키지를 설치하도록 허용합니다.
- `--here`는 사용자의 R 또는 Python, 현재 폴더 및 일반 라이브러리를 사용합니다.

**In the interactive screen,** 모델은 동시에 실행되는 도우미(하위 작업)를 시작할 수 있으며, `/bg`를 사용해 질문을 백그라운드로 보낼 수 있습니다. `/agents`는 실행 중인 모든 것을 나열합니다; 화살표 키와 Enter로 하나를 엽니다.

**Long questions.** 질문에 단계가 많을 경우, pacwiz는 Hermes와 Claude Code처럼 모델의 컨텍스트 창 안에 대화를 유지합니다. 창의 75%에 도달하면 오래된 도구 출력을 잘라내고, 필요하면 대화 중간을 압축합니다. 질문과 최신 단계는 항상 보존됩니다.

## 다른 에이전트에서

pacwiz는 또한 MCP 서버이므로 다른 에이전트가 그 도구들을 사용할 수 있습니다 (패키지 검색, 문서 읽기, 샌드박스된 실험실에서 코드 실행, 업데이트 찾기, 저장소 비교):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect`는 38개의 에이전트와 각 에이전트가 Linux, macOS, Windows에서 MCP 설정을 어디에 보관하는지 알고 있습니다: Claude Code와 Claude Desktop, Codex, Cursor, VS Code(및 그 안의 Copilot), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf와 Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio 등 (목록은 [REA](https://github.com/morluto/rea)의 카탈로그를 따릅니다). 에이전트마다 이 작업을 위한 자체 명령이 있는 경우(`claude mcp add`, `codex mcp add`, `code --add-mcp`) 해당 명령을 사용합니다; 그렇지 않으면 에이전트의 설정 파일에 pacwiz에 대한 하나의 항목이 해당 파일 형식으로 추가되고, 다른 모든 설정은 유지되며, 이전 파일의 복사본이 옆에 저장됩니다(`FILE.pacwiz-backup`). 주석이 포함된 설정 파일은 그대로 두고, pacwiz는 수동으로 추가할 항목을 출력합니다. `--dry-run`은 어떤 변화가 일어날지 보여줍니다.

작성된 명령은 pacwiz의 절대 경로입니다. 이는 도크나 메뉴에서 시작된 앱이 여러분의 셸 `PATH`을 보지 못하기 때문이며, `--use-path`는 대신 일반 `pacwiz`을 씁니다(예: 이동하는 pacwiz, 버전 관리자를 가정). 수동으로도 같은 방식입니다:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**추가 연결:**
- `pacwiz call TOOL JSON`는 하나의 도구를 실행하고 결과를 출력합니다.
- `pacwiz bridge`는 여러분의 머신에서 Claude Managed Agents 세션의 도구들을 실행합니다.

## From R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

remotes나 pak 없이, 기본 R이 이를 수행합니다:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/`에 Python, Go, TypeScript, Java, C++, Rust, Ruby 및 .NET용 클라이언트가 있습니다. 각각은 매뉴얼을 가지고 있으며, 시작 가이드와 모든 호출에 대한 페이지가 있습니다: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## 안전

모델은 틀릴 수 있고, 읽는 텍스트에 속을 수도 있습니다. pacwiz는 어느 경우든 코드가 할 수 있는 일을 제한합니다.

- **샌드박스.** 모델이 작성하는 코드는 운영 체제의 샌드박스에서 실행됩니다:
  - macOS에서는 Seatbelt, Windows에서는 AppContainer, Linux에서는 seccomp이 적용된 Landlock(코드가 허용된 사이트에 도달할 수 있거나 커널이 5.13보다 오래된 경우 bubblewrap 사용);
  - 그 랩에만 쓸 수 있습니다;
  - `~/.ssh`, 클라우드 로그인, 브라우저 프로필 또는 `keys.env`을 읽을 수 없습니다;
  - 그 환경에는 키, 토큰 또는 비밀번호가 포함되어 있지 않습니다.
- **네트워크.** `hosts` 설정에 사이트를 나열하지 않는 한 비활성화됩니다.
- **API 키.** 사이트에 허용한 키는 해당 사이트로 가는 경로에만 교체되며, 읽기 요청에만 삽입됩니다. 코드는 대체 키만을 봅니다.
- **승인.** 파일을 삭제하거나, 자격 증명을 읽거나, 새롭거나 거의 사용되지 않는 패키지를 설치하거나, 다른 MCP 서버의 도구를 사용할 때는 사용자의 승인을 기다립니다. 존재하지 않는 패키지는 거부됩니다.
- **외부 텍스트.** 파일, 페이지 및 도구 출력은 숨겨진 문자를 제거하고 삽입된 명령을 검사합니다. 발견된 모든 내용은 사용자에게 표시되고 모델에 표시됩니다.
- **기록.** 각 랩의 `decisions.jsonl`은 허용된 것과 거부된 것을 기록합니다.
- **자신의 설정 확인.** `pacwiz audit`는 취약점을 남기는 설정과 지금까지 방어가 차단한 내용을 나열합니다.

[THREATS.md](../../THREATS.md)는 AI 도구가 해를 끼칠 수 있는 알려진 모든 방법과 pacwiz가 이를 어떻게 처리하는지 설명합니다. [SECURITY.md](../../SECURITY.md)는 문제를 보고하는 방법을 알려줍니다.

## 설정

`pacwiz config`은 모든 설정을 환경 변수와 기본값과 함께 나열합니다. `pacwiz config set KEY VALUE`은 하나를 저장합니다.

| Setting | What it does |
|---|---|
| `model` | 어떤 모델을 사용할지 |
| `approvals` | `ask` (모든 단계), `auto` (위험한 단계만), `off` |
| `hosts` | 모델 코드가 도달할 수 있는 사이트, 예: `pypi.org,cran.r-project.org` |
| `keyhosts` | 어떤 키가 어떤 사이트에 갈 수 있는지 (`NAME=host`; `NAME:write=host`은 쓰기를 허용합니다) |
| `ctx` | 모델의 컨텍스트 윈도우, 토큰 단위 |
| `steps` | 질문이 가질 수 있는 최대 턴 수 (기본값 25) |
| `max_tokens` | 질문당 토큰 제한; 기본적으로 비활성화 |

키는 pacwiz 폴더의 `keys.env`에 저장되며, 오직 당신만 읽을 수 있습니다.

## Benchmarks and tests

- [BENCH.md](../../BENCH.md): 속도, 크기 및 설치 시간, `bench/`의 스크립트로 측정되며 매 푸시마다 main에 업데이트됩니다.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex 및 Hermes가 동일한 모델에서 동일한 질문에 답변합니다.
- [bench/redteam](../../bench/redteam): 데이터 파일에 숨겨진 12개의 인젝션 공격을 실제 모델을 통해 실행합니다.
- `core/tests/breach.sh`는 매 푸시마다 Linux, macOS 및 Windows에서 실행됩니다. 모델이 속았을 때 코드가 접근할 수 있는 파일, 자격 증명, 키, 네트워크 등을 확인합니다.

## 저장소

| 폴더 | 내용 |
|---|---|
| `core/` | pacwiz 프로그램 (Rust) |
| `r/`, `clients/` | R 클라이언트와 다른 언어용 클라이언트 |
| `bench/` | 벤치마크 |
| `.github/workflows/` | CI: Linux, macOS 및 Windows (x86 및 ARM), FreeBSD, OpenBSD 및 NetBSD, 9개의 Linux 배포판(그 중 Wolfi 포함), 퍼징, CodeQL, sanitizers |

문서: https://pacwiz.crimlab.dev

## pacwiz 인용하기

GitHub의 "Cite this repository" 버튼을 사용하세요. 이 버튼은 [CITATION.cff](../../CITATION.cff)를 읽습니다. pacwiz에 대한 인용 정보를 제공하며, 결과를 사용할 경우 해당 참고문헌에 벤치마크가 나열됩니다.

## 라이선스

- **소프트웨어**는 (c) 2026 Vansh Singh Ruhela (rootcoder007) 저작권이며, [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), at your option (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). 기여는 세 가지 모두에 따라 이루어집니다.
- **벤치마크 결과 및 데이터** (`BENCH.md`와 `bench/accuracy/` 및 `bench/redteam/`에 있는 질문, 데이터 및 결과)는 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)에 따라 라이선스됩니다. "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)"를 명시하고 동일한 방식으로 만든 것을 공유한다면 재사용이 가능합니다. 자세한 내용은 [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml`를 참고하십시오.
