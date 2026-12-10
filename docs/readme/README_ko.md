<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · **한국어** · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> 한국어: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz는 일곱 가지 언어의 패키지를 설치하고 업데이트하며, Git 저장소 복사본을 추적하고, 모델을 제공하면 샌드박스에서 코드를 실행하여 연구 질문에 답합니다.

패키지 관리자는 AI 없이 독립적으로 작동합니다. 모델을 사용하면 평범한 말로도 요청할 수 있습니다: 이 패키지들을 설치하고, 어떤 것이 오래됐는지 확인하고, 이 관리자를 업데이트하세요.

## 저장소 확산 및 pacwiz가 이를 어떻게 처리하는가

코딩 에이전트는 자유롭게 복제하고 복사하며 워크트리를 추가하기 때문에 동일한 프로젝트가 여러 폴더와 여러 머신에 걸쳐 존재하게 됩니다. pacwiz가 개발된 머신에서 `pacwiz repos`가 2026-12-09에 발견되었습니다:

| | |
|---|---|
| 프로젝트 수 | 49 |
| 복제본(클론, 복사된 폴더, 워크트리) 수 | 258 |
| 워크트리 수 | 151 |
| 가장 많은 복제본을 가진 프로젝트 | 60 |
| 푸시되지 않은 커밋을 보유한 복제본 | 104 |
| 원격보다 뒤처진 복제본 | 128 |
| 메인 복제본에 없는 것만 가진 여분 복제본 | 83 |

뒤처진 복제본에서 작업하면 푸시 시 GitHub에 이미 있는 작업을 되돌릴 수 있고, 여분 복제본에 남겨진 작업은 쉽게 사라질 수 있습니다. pacwiz는 이를 관리합니다:

- `pacwiz repos`은 모든 복제본을 첫 커밋으로 그룹화하고, 메인 복제본에 이름을 붙이며, 각 복제본이 현재인지, 뒤처졌는지, 푸시되지 않은 커밋이나 변경된 파일을 보유하고 있는지, 혹은 여분인지 표시합니다.
- `pacwiz repos check --push`는 푸시하기 위험한 복제본에서 1을 반환하고, `pacwiz repos guard`은 해당 검사를 pre‑push 훅으로 설치합니다; `pacwiz repos check hook`는 Claude Code 훅에 대해 동일하게 동작하여 에이전트가 오래된 복제본에서 푸시하기 전에 중단됩니다.
- `pacwiz repos sync --apply`는 메인 복제본을 fast‑forward하고, `pacwiz repos tidy --apply`은 여분 복제본을 보관함으로 이동시키며 절대 삭제하지 않습니다.
- `pacwiz repos --on machine1,machine2`은 SSH를 통해 머신 간에도 동일한 작업을 수행합니다.
- 모델은 이를 `repos` 도구로 가지고 있으며, 어느 폴더가 실제 저장소인지 확신이 서지 않을 때 커밋이나 푸시 전에 호출합니다.

## 사용 사례

- **한 번에 여러 언어로 프로젝트를 설정합니다.** `pacwiz add fixest pypi:polars npm:typescript` 은 각 언어가 기대하는 위치에 패키지를 설치하고, 해당 의존성을 함께 설치합니다. 이미 존재하지만 최신 릴리스보다 오래된 패키지(CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems)는 최신 버전으로 업데이트되며, pacwiz 가 이를 알립니다. 기존 복사본이 설치되어 있다는 이유로 유지되지 않습니다. 최신 릴리스가 있는 의존성(R 및 Python)도 목록에 표시되고 제공됩니다; `pacwiz add --deps` 은 묻지 않고 이를 업데이트합니다.
- **전체 머신을 최신 상태로 유지합니다.** `pacwiz up` 은 알고 있는 24개의 패키지 매니저에게 (Homebrew, apt, apk, npm, uv, cargo, R, winget 및 Scoop 등) 무엇이 오래됐는지 물어보고, 매니저가 추적하지 않는 git 클론과 GitHub 설치도 확인합니다. `pacwiz up --apply` 은 이를 업데이트합니다.
- **잘못된 복사본에서 작업하는 것을 방지합니다.** 여러 위치에 같은 프로젝트가 복제된 경우, `pacwiz repos` 가 현재 복사본과 뒤처진 복사본 또는 푸시되지 않은 작업이 있는 복사본을 알려줍니다. `pacwiz repos guard` 는 오래된 복사본에서 푸시를 차단하는 검사를 추가합니다. `pacwiz repos --on machine1,machine2` 은 ssh를 통해 여러 머신의 복사본을 비교하고 어느 머신이 가장 최신인지 알려줍니다.
- **실제 코드를 사용해 통계적 주장을 검증합니다.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` 은 모델을 실행해 숫자와 이를 만든 코드를 함께 제공합니다. 모든 단계가 보존되며, `pacwiz replay` 은 패키지 업데이트 후 다시 실행해 무엇이 바뀌었는지 보여줍니다.
- **답변뿐 아니라 환경 전체를 리뷰어에게 제공합니다.** `pacwiz export LAB` 은 질문의 모든 단계가 로드된 정확한 버전(`renv.lock`, `requirements.txt`, `package.json`), 단계 자체, `run.sh` 및 Dockerfile을 기록해 pacwiz 없이도 결과를 재구축하고 재실행할 수 있게 합니다.
- **머신을 모델에 넘겨주지 않고 데이터 파일을 분석합니다.** `pacwiz aye --data survey.csv "..."` 은 모델 코드를 샌드박스에서 실행합니다: 자신의 랩에만 쓰고, 사용자의 자격 증명을 읽을 수 없으며, 허가되지 않은 웹사이트에 접근하지 못합니다.
- **출판 전에 이름을 확인합니다.** `pacwiz name mylib` 은 33개의 레지스트리와 배포처를 한 번에 조회합니다(crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub 등) 그리고 이름이 이미 사용 중인지, 사용 가능한지를 알려줍니다. 응답하지 않는 레지스트리는 “응답 없음”으로 표시되며, 절대로 사용 가능하다고 표시되지 않습니다.
- **모든 데이터베이스를 읽을 수 있습니다.** `pacwiz db TARGET` 은 SQLite, PostgreSQL, MySQL, MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON 파일 및 ArcticDB를 각각 전용 드라이버로, 읽기 전용, 샌드박스 환경에서 목록화·설명·쿼리합니다; 모델은 DB 도구와 동일한 결과를 얻습니다. DuckDB 는 PostgreSQL 및 MySQL 드라이버가 설치되지 않을 때 대신 사용됩니다.
- **편집기에서 사용합니다.** `pacwiz editor install nvim` 은 Neovim에 :Pacwiz (선택과 함께 질문), :PacwizRun (샌드박스 랩의 버퍼) 및 보고서를 추가합니다; `pacwiz editor install obsidian VAULT` 은 Obsidian 노트가 pacwiz에 질문하고 코드 블록을 실행하도록 하며, 답변은 노트에 보관됩니다.
- **배포 전에 알려진 취약점을 수정합니다.** `pacwiz vulns` 은 모든 의존성(Rust, npm, R, Python, Ruby, .NET, Go)을 OSV.dev와 비교합니다: 폴더와 그 하위 폴더에 있는 lockfile(Cargo.lock, package-lock.json, requirements 파일, Gemfile.lock, packages.lock.json, go.sum, renv.lock)만 검사하고, 현재 머신에 설치된 것과는 무관합니다. OSV.dev 는 GitHub advisory, NVD CVE, 각 생태계 자체 데이터베이스를 수집합니다; 각 발견 항목은 CVE, 심각도, CWE, RCE 여부, 그리고 수정 버전을 제공합니다. `pacwiz vulns --fix` 은 프로젝트 자체 도구(프로젝트 환경에, 시스템이 아닌)로 해당 버전을 설치하고 다시 검사하여 남은 것이 없을 때까지 반복합니다. 하나라도 남으면 비정상 종료 코드로 종료해 CI에서 차단할 수 있습니다. 모델은 이를 vulns 도구로 사용합니다. `pacwiz vulns --code` 은 대신 사용자의 코드를 읽고, 9개 언어에 대한 Semgrep 보안 규칙과 R, Python, Go 코드에 대한 pacwiz 규칙(예: C 암호화 라이브러리 래핑 시 체크되지 않은 키·버퍼 길이, rmorie에서 발견된 결함)을 적용합니다. Semgrep 은 코드를 읽지만 실행하지 않으며, pacwiz 는 해시 잠금 리스트에서 해당 코드를 자체 폴더에 설치합니다. “알려진”은 공개된 것을 의미하며, 아직 보고되지 않은 결함은 어떤 데이터베이스에도 포함되지 않습니다.
- **R 패키지를 rOpenSci 및 CRAN 리뷰어가 하는 방식대로 검토합니다.** `pacwiz review` 은 goodpractice (R CMD check, 라인별 테스트 커버리지, 복잡도, lintr 린터, 맞춤법 및 권고사항)를 실행하고, rOpenSci 통계 소프트웨어 표준(`@srrstats` 태그) 하에 패키지라면 srr 이 모든 표준이 충족되는지 확인합니다. 도구와 패키지 의존성은 pacwiz 전용 라이브러리(최신 버전)로 설치되며, 사용자의 라이브러리에는 영향을 주지 않습니다. 무언가 고쳐야 할 것이 있으면 비정상 종료 코드로 종료해 CI에서 차단할 수 있습니다. 패키지 자체 테스트와 예제는 사용자가 직접 실행하는 것처럼 실행됩니다; 이는 사용자의 패키지를 위한 것이므로 모델이 호출할 수 있는 도구가 아닙니다.
- **의존하는 라이선스를 확인합니다.** `pacwiz license` 은 모든 의존성이 어떤 라이선스(Rust, npm, R, Python) 아래 있는지 읽고, 사용자의 라이선스와 호환되는지, 전체 프로그램이 GPL 아래로 전환되는지, 충돌 여부, 선택 가능한 라이선스를 알려줍니다. `pacwiz license Apache-2.0 in GPL-2.0-only` 은 하나의 질문에 답합니다. 충돌이 있으면 비정상 종료 코드로 종료해 CI에서 차단할 수 있습니다. 라이선스 이름만 읽으며 텍스트 전체를 읽지는 않으며, 이는 법률 자문이 아닙니다.
- **다른 에이전트에게 동일한 도구를 안전하게 제공합니다.** `pacwiz serve` 은 pacwiz 도구를 Claude Code, Codex, Cursor 및 모든 MCP 클라이언트에 동일한 샌드박스와 외부 텍스트에 대한 동일한 검사를 적용해 제공합니다. 반대로 `pacwiz mcp add rea` 은 pacwiz 모델에 [REA](https://github.com/morluto/rea) 의 역공학 도구와 `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) 의 3D 모델링 도구를 제공하며, 어떤 MCP 서버든 동일한 방식으로 추가할 수 있습니다.

## 요구 사항

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc 또는 musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): 바로 빌드된 버전. FreeBSD, OpenBSD 및 NetBSD: 설치 프로그램이 소스에서 빌드 (CI가 세 가지 모두 빌드 및 테스트). |
| **Sandbox** | macOS (Seatbelt), Windows (AppContainer) 또는 Linux 6.2 이상 (Landlock 및 seccomp)에서는 설치할 것이 없습니다. Linux에서는 pacwiz가 bubblewrap이 설치되어 있으면 사용하고, 모델 코드가 `hosts` 설정에 있는 사이트에 접근하거나 오래된 커널에서는 필요합니다. 작동하는 샌드박스가 없으면 모델 코드는 실행되지 않습니다 (`PACWIZ_SANDBOX=off`은 샌드박스 없이 실행합니다). Windows에서는 허용된 사이트에 접근하려면 한 번만 필요한 루프백 면제가 필요하며, 이는 관리자 권한이 필요합니다. `pacwiz sandbox install`는 대신 더 강력한 Windows 샌드박스를 선택합니다, Claude Code의: 관리자 권한을 한 번 요청합니다, see [the sandbox](../../README.md#the-sandbox-on-windows). |
| **A model** (only for questions) | Ollama, 로컬 머신이나 다른 머신에서; 또는 Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Amazon의 오픈-웨이트 Ergo) 또는 OpenRouter용 API 키; 혹은 Claude Code. 패키지 매니저, `repos`, `name`, `license`, `vulns` 및 `db`는 필요하지 않습니다. |
| **Languages** (only those you use) | R 4.1+; Python 3.9+ (uv가 설치를 빠르게 함); Node.js 22.6+ (TypeScript가 22.6부터 네이티브 실행); Go; Rust; Java (프록시 에이전트를 위한 JDK); Ruby. `git`는 `pacwiz repos`용, `ssh`는 `--on`용. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, 각각 `PATH`에 있는 pacwiz 프로그램과 함께. |
| **Building from source** | Rust 1.89+ (`cargo`), 그리고 `git` 또는 다운로드 도구. |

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

**다운로드 도구 없이 수동으로:** 시스템에 맞는 파일을 브라우저에서 [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` 등)에서 가져오고, `.sha256`와 함께, (`sha256sum pacwiz-linux-x86_64`, macOS에서는 `shasum -a 256`, Windows에서는 `Get-FileHash`) 확인한 뒤, 실행 가능하게 만들고(`chmod +x`) `PATH`에 `pacwiz`로 넣습니다. 각 파일에는 `cosign verify-blob`용 Sigstore 번들(`.sigstore.json`)도 포함됩니다.

**소스에서** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux 및 Omarchy: PKGBUILD은 [packaging/community/aur](../../packaging/community/aur)에 있습니다. CI가 빌드하고 설치하며 매 변경 시 실행합니다.

**설치 프로그램이 하는 일.** 각 프로그램은 시스템에 맞는 빌드를 다운로드하고 설치 전에 SHA-256을 확인하며, [cosign](https://docs.sigstore.dev/cosign/system_config/installation/)이 설치된 경우(`PACWIZ_REQUIRE_SIGNATURE=1`가 서명을 필수로 함) Sigstore 서명도 확인합니다:
- macOS 및 Linux: `~/.local/bin`에;
- Windows: `%LOCALAPPDATA%\pacwiz\bin`에, 그리고 PATH에 추가합니다.

아직 릴리스가 없으므로 메인 브랜치의 최신 빌드를 사용합니다.

**샌드박스는 macOS, Windows 또는 Linux 6.2 이상에서 별도의 설치가 필요 없습니다**, pacwiz는 커널 자체 Landlock 및 seccomp를 사용합니다. bubblewrap도 설치하세요(`apt install bubblewrap`, `dnf install bubblewrap` 또는 `pacman -S bubblewrap`): pacwiz는 Linux에서 이를 선호하며, 모델 코드가 `hosts` 설정의 사이트에 접근하도록 하고, 오래된 커널에서는 필요합니다. 작동하는 샌드박스가 없으면 모델 코드가 실행되지 않습니다.

**pacwiz가 머신에서 사용할 수 있는 것을 확인하려면,** `pacwiz doctor`를 실행하세요.

**제거하려면,** 바이너리를 삭제하고, 실험실 및 설정까지 모두 제거하려면 해당 폴더도 삭제하세요:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## 첫 번째 릴리스 이후

아직 아무 것도 공개되지 않았습니다. 각 릴리스는 이 저장소의 릴리스 워크플로우(`release.yml`, `publish.yml`, 각 채널을 사전 실행하는 dry‑run 포함)를 통해 다음 위치에 배포됩니다:

| 위치 | 내용 | 설치 방법 |
|---|---|---|
| GitHub Releases | 모든 시스템용 프로그램, SHA‑256, Sigstore 서명, SBOM 및 SLSA 증명 포함 | 위의 설치 프로그램 |
| Homebrew | 프로그램 (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | 프로그램 및 Rust 클라이언트 | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python 클라이언트 | `pip install pacwiz` |
| npm | TypeScript 클라이언트 | `npm install pacwiz` |
| Go | Go 클라이언트 (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java 클라이언트 | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby 클라이언트 | `gem install pacwiz` |
| NuGet | .NET 클라이언트 | `dotnet add package Pacwiz` |
| r‑universe, then CRAN | R 클라이언트 | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi 이미지 | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org의 저장소 |
| Scoop, winget | Windows (매니페스트는 `publish.yml`가 만들고 릴리스 시 전송) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (패키지는 현재 준비 중이며, noqtis의 패키지와 마찬가지로 crimlab.dev 및 noqtis.dev의 T2 미러용) | `t2 install pacwiz` |

## 패키지 관리자 (모델 불필요)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** 은(는) 패키지 관리자의 자체 업데이트 명령을 하나씩 실행합니다. 루트 권한이 필요한 관리자는 여러분이 실행하도록 출력되며, pacwiz가 직접 실행하지는 않습니다.

**`pacwiz repos`** 은(는) 각 복제본의 브랜치, 워크트리, 스태시 및 스테이징된 파일, 변경된 파일, 추적되지 않은 파일을 읽습니다. 요청하지 않으면 (`pacwiz repos sync --apply`) 절대로 가져오지 않습니다.

### 모델을 사용한 경우 동일

모델에도 패키지 관리자의 도구가 있습니다: `find` (레지스트리 검색), `install`, `updates` (업데이트가 필요한 항목), `update` 및 `repos`. 평범한 문장으로 물어보세요:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **설치 위치.** `--here` 없이 모델은 질문의 실험실에 설치하고, 여러분의 라이브러리는 그대로 유지됩니다. `--here` 를 사용하면 패키지가 일반적으로 위치하는 곳에 설치되며, 이는 `pacwiz add` 와 동일합니다.
- **승인이 필요한 경우.** 업데이트는 `--allow-update` 와 함께일 때만 적용되거나, 요청 시 여러분이 예라고 답할 때만 적용됩니다. 존재하지 않는 패키지는 거부되며, 새롭거나 사용 빈도가 낮은 패키지는 여러분의 승인이 필요합니다.

## 연구 질문 (모델 필요)

`pacwiz setup`을 한 번 실행합니다. 이미 가지고 있는 것을 찾아보고 선택할 수 있게 해줍니다:

- **Ollama on your machine.** 무료이며 개인적입니다: [Ollama](https://ollama.com)을 설치하고, 그 다음 `ollama pull qwen3.5:4b`.
- **Ollama on another machine,** SSH 또는 Tailscale로 접근할 수 있는 서버와 같이: `OLLAMA_HOST`을 해당 서버에 설정하고 (`OLLAMA_HOST=myserver:11434`), 또는 `ssh -N -L 11434:localhost:11434 myserver`로 포트를 포워딩하여 로컬처럼 사용합니다.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **An API key** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, 기본적으로 Amazon의 오픈-웨이트 Ergo 1.0을 `global.amazon.ergo-1.0`로, `AWS_BEARER_TOKEN_BEDROCK`와 `AWS_REGION`와 함께) 또는 OpenRouter, 혹은 모든 OpenAI 호환 서버. vLLM 또는 SGLang으로 제공되는 Ergo의 오픈 웨이트 (`Amazon-FMR/Ergo` on Hugging Face)는 OpenAI 호환 경로를 통해 작동합니다. 제공자 이름을 모델명으로 사용하세요, 예를 들어 Google의 최신 모델 중 하나는 `gemini:MODEL`.
- **Claude Code**, 설치되어 있다면.

Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI 또는 Antigravity를 사용한다면, `pacwiz import`가 다음을 가져옵니다:
- 당신에 대한 그들의 노트;
- 그들의 MCP 서버, 하나의 프로젝트를 위해 보관된 서버를 포함하며, 해당 프로젝트 내부에서만 시작됩니다;
- 그들의 API 키;
- 그들의 모델.

pacwiz는 처음 열 때 이를 제공하고, 이후에 새로운 사항을 언급합니다.

그 다음 물어보세요:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** 각 질문은 랩에서 실행됩니다: 자체 패키지 라이브러리를 가진 폴더. 코드, 출력, 모든 단계 및 그에 대한 모든 결정을 보관합니다.

**Commands for labs:**
- `pacwiz labs`가 목록을 표시합니다.
- `pacwiz replay LAB`가 랩을 다시 실행하고 변경된 사항을 보고합니다.

**Options:**
- `--allow-install`가 모델이 랩에 패키지를 설치하도록 허용합니다.
- `--here`가 사용자의 R 또는 Python, 현재 폴더 및 일반 라이브러리를 사용합니다.

**In the interactive screen,** 모델은 동시에 실행되는 헬퍼(하위 작업)를 시작할 수 있으며, `/bg`로 질문을 백그라운드에 보낼 수 있습니다. `/agents`가 실행 중인 모든 것을 나열합니다; 화살표 키와 Enter로 하나를 엽니다.

**Long questions.** 질문에 단계가 많을 경우, pacwiz는 Hermes와 Claude Code처럼 모델의 컨텍스트 창 안에 대화를 유지합니다. 창의 75%에 도달하면 오래된 도구 출력을 잘라내고, 필요하면 대화 중간을 압축합니다. 질문과 최신 단계는 항상 보관됩니다.

## 다른 에이전트에서

pacwiz는 또한 MCP 서버이므로 다른 에이전트들이 그 도구들(패키지 검색, 문서 읽기, 샌드박스된 실험실에서 코드 실행, 업데이트 찾기, 저장소 비교)을 사용할 수 있습니다. 각 에이전트마다 pacwiz를 추가하는 자체적인 방법이 있습니다:

| 에이전트 | pacwiz 추가 |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

각각은 `pacwiz serve`을 실행하므로 pacwiz 프로그램을 먼저 설치해야 합니다.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect`는 38개의 에이전트와 각 에이전트가 Linux, macOS, Windows에서 MCP 설정을 저장하는 위치를 알고 있습니다: Claude Code와 Claude Desktop, Codex, Cursor, VS Code(및 그 안의 Copilot), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf와 Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio 등(목록은 [REA](https://github.com/morluto/rea)'s catalogue]를 따릅니다). 에이전트마다 자체 명령이 있는 경우(`claude mcp add`, `codex mcp add`, `code --add-mcp`) 이를 사용하고, 그렇지 않으면 에이전트의 설정 파일에 pacwiz 항목을 해당 파일 형식에 맞게 하나 추가하며, 다른 모든 설정은 그대로 유지하고 기존 파일은 옆에 복사본으로 저장합니다(`FILE.pacwiz-backup`). 주석이 포함된 설정 파일은 그대로 두고, pacwiz는 수동으로 추가할 항목을 출력합니다. `--dry-run`는 변경될 내용을 보여줍니다.

작성된 명령은 pacwiz의 절대 경로이며, 도크나 메뉴에서 시작된 앱은 쉘의 `PATH`을 보지 못하기 때문입니다; `--use-path`은 대신 순수 `pacwiz`를 씁니다(예: 이동하는 pacwiz, 버전 관리자의 경우). 수동으로도 동일합니다:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**더 많은 연결:**
- `pacwiz call TOOL JSON`는 하나의 도구를 실행하고 결과를 출력합니다.
- `pacwiz bridge`는 머신에서 Claude Managed Agents 세션의 도구들을 실행합니다.

## R에서

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

remotes나 pak 없이도, 기본 R이 이를 수행합니다:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/`에 Python, Go, TypeScript, Java, C++, Rust, Ruby 및 .NET용 클라이언트가 있습니다. 각각은 매뉴얼을 가지고 있으며, 시작 가이드와 각 호출에 대한 페이지가 있습니다: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## 안전

모델은 틀릴 수 있고, 읽는 텍스트에 속을 수도 있습니다. pacwiz는 어떤 경우든 모델 코드가 할 수 있는 일을 제한합니다.

- **샌드박스.** 모델이 작성하는 코드는 운영 체제의 샌드박스에서 실행됩니다:
  - macOS에서는 Seatbelt, Windows에서는 AppContainer(또는 선택에 따라 아래 샌드박스), Linux에서는 bubblewrap 또는 seccomp이 없는 Landlock(Linux 6.2 이상); 아무 것도 없으면 모델 코드는 실행되지 않습니다;
  - 모델은 자신의 랩에만 쓸 수 있습니다;
  - `~/.ssh`, 클라우드 로그인, 브라우저 프로필 또는 `keys.env`을 읽을 수 없습니다;
  - 환경에 키, 토큰 또는 비밀번호가 포함되지 않습니다.

  <a id="the-sandbox-on-windows"></a>Windows에서는 `pacwiz sandbox install`가 [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime)]의 샌드박스를 선택합니다(Claude Code가 사용하는, pacwiz에 내장된). 모델 코드는 자체 로컬 계정으로, 쓰기 제한 토큰 아래에서 실행되며, Windows Filtering Platform이 해당 계정이 pacwiz의 프록시만 접근하도록 합니다. 따라서 네트워크는 `hosts`에 있는 사이트들만이며 그 외는 없습니다. 프로필은 닫힌 상태를 유지합니다. 설치는 전체 머신에 적용되며 관리자 권한을 한 번 요청하고, sandbox-runtime이 설치된 경우에도 공유됩니다; sandbox-runtime은 Windows 지원을 알파라고 부릅니다. `pacwiz sandbox off`은 AppContainer로 돌아가고, `pacwiz sandbox uninstall`은 설치를 제거하며, `pacwiz sandbox status`은 이를 보여줍니다.
- **네트워크.** `hosts` 설정에 사이트를 나열하지 않으면 꺼져 있습니다.
- **API 키.** 사이트에 허용한 키는 해당 사이트로 가는 경로에서만 교체되며, 읽기 요청에만 삽입됩니다. 코드는 대체 키를 봅니다.
- **승인.** 파일 삭제, 자격 증명 읽기, 새 패키지 또는 사용 빈도가 낮은 패키지 설치, 다른 MCP 서버 도구 사용과 같은 단계는 사용자의 승인을 기다립니다. 존재하지 않는 패키지는 거부됩니다.
- **외부 텍스트.** 파일, 페이지 및 도구 출력은 숨겨진 문자를 제거하고 삽입된 명령을 검사합니다. 발견된 내용은 사용자에게 표시되고 모델에 표시됩니다.
- **기록.** 각 랩의 `decisions.jsonl`은 허용 및 거부된 내용을 기록합니다.
- **자신의 설정 확인.** `pacwiz audit`는 취약점을 남기는 설정과 지금까지 방어가 차단한 내용을 나열합니다.

[THREATS.md](../../THREATS.md)는 AI 도구가 해를 끼칠 수 있는 알려진 모든 방법을 살펴보고 pacwiz가 어떻게 대응하는지 설명합니다. [SECURITY.md](../../SECURITY.md)는 문제를 보고하는 방법을 안내합니다.

## 설정

`pacwiz config` 은(는) 모든 설정을 환경 변수와 기본값과 함께 나열합니다. `pacwiz config set KEY VALUE` 은(는) 하나를 저장합니다.

| 설정 | 무엇을 수행합니까 |
|---|---|
| `model` | 사용할 모델 |
| `approvals` | `ask` (모든 단계), `auto` (위험한 단계만), `off` |
| `hosts` | 모델 코드가 도달할 수 있는 사이트, 예: `pypi.org,cran.r-project.org` |
| `keyhosts` | 어떤 키가 어떤 사이트에 갈 수 있는지 (`NAME=host`; `NAME:write=host` 은(는) 쓰기를 허용합니다) |
| `ctx` | 모델의 컨텍스트 윈도우, 토큰 단위 |
| `steps` | 질문이 가질 수 있는 최대 턴 수 (기본값 25) |
| `max_tokens` | 질문당 토큰 제한; 기본적으로 비활성화 |

키는 pacwiz 폴더의 `keys.env`에 저장되며, 오직 당신만 읽을 수 있습니다.

## 벤치마크 및 테스트

- [BENCH.md](../../BENCH.md): 속도, 크기 및 설치 시간, `bench/`의 스크립트로 측정. 매일 밤 `bench` 워크플로가 이를 재생성: 각 실행은 요약 페이지에 새로운 표를 표시하고 `bench` 아티팩트로 보관합니다.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex 및 Hermes가 동일 모델에서 같은 질문에 답변.
- [bench/redteam](../../bench/redteam): 데이터 파일에 숨겨진 12개의 인젝션 공격을 실제 모델에 실행.
- `core/tests/breach.sh`은 모든 푸시마다 Linux, macOS 및 Windows에서 실행됩니다. 모델을 속였을 때 도달할 수 있는 코드(파일, 자격 증명, 키, 네트워크)를 확인합니다.

## 저장소

| 폴더 | 내용 |
|---|---|
| `core/` | pacwiz 프로그램 (Rust) |
| `r/`, `clients/` | R 클라이언트와 다른 언어용 클라이언트 |
| `bench/` | 벤치마크 |
| `.github/workflows/` | CI: Linux, macOS 및 Windows on x86 및 ARM, FreeBSD, OpenBSD 및 NetBSD, 9개의 Linux 배포판 (Wolfi 포함), 퍼징, CodeQL, sanitizers |

문서: https://pacwiz.crimlab.dev

## pacwiz 인용

GitHub의 "Cite this repository" 버튼을 사용하세요. 이 버튼은 [CITATION.cff](../../CITATION.cff). pacwiz에 대한 인용 정보를 제공하고, 그들의 결과를 사용할 경우 참고 문헌에 벤치마크를 나열합니다.

## 라이선스

- **The software**는 (c) 2026 Vansh Singh Ruhela (rootcoder007) 저작권이며, [Apache License 2.0](../../LICENSE-APACHE), [BSD 3-Clause License](../../LICENSE-BSD) 또는 [MIT License](../../LICENSE-MIT) 중 선택하여 사용할 수 있습니다 (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). 기여는 세 가지 모두에 따라 허용됩니다.
- **The benchmark results and data** (`BENCH.md` 및 `bench/accuracy/`와 `bench/redteam/`에 있는 질문, 데이터 및 결과)는 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)에 따라 라이선스됩니다. "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)"라고 명시하고 동일한 조건으로 공유한다면 재사용이 가능합니다. 자세한 내용은 [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml`에서 파일 목록을 확인하십시오.
