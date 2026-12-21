<p align="center">
  <img src=".github/assets/pacwiz.png" height="180" alt="The pacwiz mark: Hermes Trismegistus, engraved, raising a neural network" />
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/wordmark-dark.png">
    <img src=".github/assets/wordmark-light.png" alt="pacwiz" width="360">
  </picture>
</p>

<!-- languages -->
<div align="center">

<sub>**English** · [简体中文](docs/readme/README_zh.md) · [繁體中文](docs/readme/README_zh-TW.md) · [日本語](docs/readme/README_ja.md) · [한국어](docs/readme/README_ko.md) · [Türkçe](docs/readme/README_tr.md) · [Русский](docs/readme/README_ru.md) · [Tiếng Việt](docs/readme/README_vi.md) · [ไทย](docs/readme/README_th.md) · [Deutsch](docs/readme/README_de.md) · [Español](docs/readme/README_es.md) · [Français](docs/readme/README_fr.md) · [Українська](docs/readme/README_uk.md) · [Polski](docs/readme/README_pl.md) · [Português (Brasil)](docs/readme/README_pt-BR.md) · [العربية](docs/readme/README_ar.md) · [فارسی](docs/readme/README_fa.md) · [Bahasa Indonesia](docs/readme/README_id.md) · [Italiano](docs/readme/README_it.md) · [Ελληνικά](docs/readme/README_el.md) · [മലയാളം](docs/readme/README_ml.md) · [Roman Urdu](docs/readme/README_ur-Latn.md) · [Română](docs/readme/README_ro.md) · [Български](docs/readme/README_bg.md)</sub>

</div>
<!-- /languages -->

<div align="center">

[![CI](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml)
[![Platforms](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml)
[![CodeQL](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml)
[![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-b7410e)](core/Cargo.toml)
[![Docs](https://img.shields.io/badge/docs-pacwiz.crimlab.dev-d7261e)](https://pacwiz.crimlab.dev)
[![r-universe](https://rootcoder007.r-universe.dev/badges/pacwiz)](https://rootcoder007.r-universe.dev/pacwiz)
[![Licence: GPL-3.0-or-later](https://img.shields.io/badge/licence-GPL--3.0--or--later-brightgreen)](#licence)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](bench/LICENSE.md)

</div>

pacwiz installs and updates packages for seven languages, keeps track of the copies of your git repositories, and, if you give it a model, answers research questions by running code in a sandbox.

The package manager works on its own, with no AI. With a model, you can also ask for it in plain words: install these packages, what is out of date, update these managers.

## Repository sprawl, and what pacwiz does about it

Coding agents clone, copy and add worktrees freely, and the same project ends up in many folders and on several machines. On the machine pacwiz is developed on, `pacwiz repos` found, on 2026-12-09:

| | |
|---|---|
| projects | 49 |
| copies of them (clones, copied folders, worktrees) | 258 |
| worktrees | 151 |
| the most copies of one project | 60 |
| copies holding commits that were never pushed | 104 |
| copies behind their remote | 128 |
| spare copies, with nothing the main one lacks | 83 |

Work done in a copy that is behind can undo, on push, work already on GitHub; work left in a spare copy is easy to lose. pacwiz keeps this in hand:

- `pacwiz repos` groups every copy by its first commit, names the main one, and says for each whether it is current, behind, holds unpushed commits or changed files, or is spare.
- `pacwiz repos check --push` exits 1 in a copy it is risky to push from, and `pacwiz repos guard` installs that check as a pre-push hook; `pacwiz repos check hook` is the same for a Claude Code hook, so an agent is stopped before it pushes from a stale copy.
- `pacwiz repos sync --apply` fast-forwards main copies; `pacwiz repos tidy --apply` moves spare copies to an attic and never deletes.
- `pacwiz repos --on machine1,machine2` does the same across machines, over ssh.
- The model has it as the `repos` tool, and calls it before committing or pushing when unsure which folder is the real repository.

## Usages

- **Set up a project in several languages at once.** `pacwiz add fixest pypi:polars npm:typescript` installs each package where its own language expects it, with its dependencies. A package already there but older than its newest release (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) is brought up to it, and pacwiz says so, instead of the old copy being kept because something is installed. Their dependencies that have a newer release (R and Python) are listed and offered too; `pacwiz add --deps` updates them without asking.
- **Keep a whole machine up to date.** `pacwiz up` asks the 24 package managers it knows what is out of date (Homebrew, apt, apk, npm, uv, cargo, R, winget and Scoop among them), and checks the git clones and GitHub installs that no manager tracks. `pacwiz up --apply` updates them.
- **Stop working in the wrong copy of a repository.** With the same project cloned in several places, `pacwiz repos` says which copy is current and which are behind or hold unpushed work. `pacwiz repos guard` adds a check that stops a push from a stale copy. `pacwiz repos --on machine1,machine2` compares the copies on several machines over ssh and says which machine has the newest.
- **Check a statistical claim with real code.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` has a model run both and answer with the numbers and the code that produced them. Every step is kept, and `pacwiz replay` runs it again after a package update to show what changed.
- **Hand a reviewer the environment, not just the answer.** `pacwiz export LAB` writes what every step of a question loaded, at the exact versions (`renv.lock`, `requirements.txt`, `package.json`), the steps themselves, `run.sh` and a Dockerfile, so the result can be rebuilt and rerun without pacwiz.
- **Analyse a data file without handing your machine to a model.** `pacwiz aye --data survey.csv "..."` runs the model's code in a sandbox: it writes only to its lab, cannot read your credentials, and reaches no website you have not allowed.
- **Check a name before you publish.** `pacwiz name mylib` asks 33 registries and distributions at once (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, the AUR, Nixpkgs, Docker Hub, GitHub and more) and says where the name is taken and where it is free. A registry that does not answer is reported as such, never as free.
- **Read any database.** `pacwiz db TARGET` lists, describes and queries SQLite, PostgreSQL, MySQL and MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON files and ArcticDB, each through its own driver, read-only, in the sandbox; the model gets the same as the db tool. DuckDB stands in for PostgreSQL and MySQL where their driver will not install.
- **Use it from your editor.** `pacwiz editor install nvim` adds :Pacwiz (ask, with the selection), :PacwizRun (the buffer in a sandboxed lab) and the reports to Neovim; `pacwiz editor install obsidian VAULT` lets an Obsidian note ask pacwiz and run its code blocks, the answers kept in the note.
- **Fix known vulnerabilities before you ship.** `pacwiz vulns` checks every dependency (Rust, npm, R, Python, Ruby, .NET, Go) against OSV.dev: what the lockfiles pin, in the folder and every folder below it (Cargo.lock, package-lock.json, requirements files, Gemfile.lock, packages.lock.json, go.sum, renv.lock), never what this machine happens to have installed. OSV.dev gathers GitHub's advisories, the NVD's CVEs and each ecosystem's own database; each finding comes with its CVE, severity, CWE, whether it lets an attacker run code (RCE), and the version that fixes it. `pacwiz vulns --fix` installs those versions with the project's own tools (into the project's environment, never your system's) and checks again until nothing is left. It exits non-zero while one is left, so CI can gate on it; the model has it as the vulns tool. `pacwiz vulns --code` reads your own code instead, with Semgrep's security rules for nine languages and pacwiz's rules for R, Python and Go code that wraps a C crypto library (unchecked key and buffer lengths, the flaw found in rmorie); Semgrep reads the code and runs none of it, and pacwiz installs it into its own folder from a hash-locked list. Known means published: a flaw nobody has reported is not in any database.
- **Review an R package as rOpenSci and CRAN reviewers do.** `pacwiz review` runs goodpractice (R CMD check, test coverage line by line, complexity, lintr's linters, spelling and its advice) and, for a package under rOpenSci's statistical software standards (`@srrstats` tags), srr's check that every standard is addressed. The tools and the package's dependencies go into pacwiz's own library, current versions, never into yours. It exits non-zero while something is to be fixed, so CI can gate on it. The package's own tests and examples run, as you: it is for your own packages, so it is not a tool the model can call.
- **Check the licences you depend on.** `pacwiz license` reads what every dependency is under (Rust, npm, R, Python), says which go with your licence, which would pull the whole program under the GPL, which conflict, and which licences you could take; `pacwiz license Apache-2.0 in GPL-2.0-only` answers one question. It exits non-zero on a conflict, so CI can gate on it. It reads licence names, not texts: it finds the questions, it is not legal advice.
- **Give other agents the same tools, safely.** `pacwiz serve` offers pacwiz's tools to Claude Code, Codex, Cursor and any MCP client, with the same sandbox and the same checks on text from outside. The other way round, `pacwiz mcp add rea` gives pacwiz's model [REA](https://github.com/morluto/rea)'s reverse-engineering tools, and `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; any MCP server can be added the same way.

## Requirements

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc or musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): ready-built. FreeBSD, OpenBSD and NetBSD: built from source by the installer (CI builds and tests all three). |
| **Sandbox** | Nothing to install on macOS (Seatbelt), Windows (AppContainer) or Linux 6.2 and later (Landlock and seccomp). On Linux, pacwiz uses bubblewrap when it is installed, and needs it for model code to reach the sites in your `hosts` setting or on an older kernel. With no working sandbox, model code does not run (`PACWIZ_SANDBOX=off` runs it without one). On Windows, reaching allowed sites needs a one-time loopback exemption, which needs an administrator. `pacwiz sandbox install` chooses a stronger Windows sandbox instead, Claude Code's: it asks for administrator rights once, see [the sandbox](#the-sandbox-on-windows). |
| **A model** (only for questions) | Ollama, on your machine or another; or an API key for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Amazon's open-weight Ergo) or OpenRouter; or Claude Code. The package manager, `repos`, `name`, `license`, `vulns` and `db` need none. |
| **Languages** (only those you use) | R 4.1+; Python 3.9+ (uv makes installs faster); Node.js 22.6+ (TypeScript runs natively from 22.6); Go; Rust; Java (a JDK, for the proxy agent); Ruby. `git` for `pacwiz repos`, `ssh` for `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, each with the pacwiz program on `PATH`. |
| **Building from source** | Rust 1.89+ (`cargo`), and `git` or a download tool. |

`pacwiz doctor` says what it found on your machine.

## Install

macOS and Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

No curl? The same with wget (busybox's works too), and the installer then downloads with wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

From `cmd`, or where scripts may not run from a pipe (`curl.exe` comes with Windows 10 and later):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**By hand, with no download tool at all:** take the file for your system from the [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) in a browser (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` and so on), with its `.sha256`, check it (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` on macOS, `Get-FileHash` on Windows), make it executable (`chmod +x`) and put it on your `PATH` as `pacwiz`. Each file also has a Sigstore bundle (`.sigstore.json`) for `cosign verify-blob`.

**From source** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux and Omarchy: a PKGBUILD is in [packaging/community/aur](packaging/community/aur). CI builds it, installs it and runs it on every change.

**What the installers do.** Each one downloads the build for your system and checks its SHA-256 before installing it, and its Sigstore signature too when [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) is installed (`PACWIZ_REQUIRE_SIGNATURE=1` makes the signature required):
- macOS and Linux: into `~/.local/bin`;
- Windows: into `%LOCALAPPDATA%\pacwiz\bin`, which it adds to your PATH.

They take the newest published build for your platform: a release when there is one,
and the build of `main` before the first release.

**The sandbox needs nothing installed** on macOS, Windows or Linux 6.2 and later, where pacwiz uses the kernel's own Landlock and seccomp. Install bubblewrap too (`apt install bubblewrap`, `dnf install bubblewrap` or `pacman -S bubblewrap`): pacwiz prefers it on Linux, it lets model code reach the sites in your `hosts` setting, and it is needed on an older kernel. Without a working sandbox, model code does not run.

**To check what pacwiz can use on your machine,** run `pacwiz doctor`.

**To uninstall,** delete the binary, and its folder if you want your labs and settings gone too:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Where a release goes

Each release goes to these, from the release workflows in this repository: `release.yml`
drafts it, and `publish.yml` sends it to every channel once it is published. Both dry-run
every channel first.

| where | what | how you will install |
|---|---|---|
| GitHub Releases | the program for every system, with SHA-256, Sigstore signatures, SBOM and SLSA provenance | the installers above |
| Homebrew | the program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | the program and the Rust client | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | the Python client | `pip install pacwiz` |
| npm | the TypeScript client | `npm install pacwiz` |
| Go | the Go client (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | the Java client | `io.github.rootcoder007:pacwiz` |
| RubyGems | the Ruby client | `gem install pacwiz` |
| NuGet | the .NET client | `dotnet add package Pacwiz` |
| r-universe, then CRAN | the R client | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | a Wolfi image | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | the repository on build.opensuse.org |
| Scoop, winget | Windows (the manifests are made by `publish.yml` and sent at release) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (the package is being prepared, as noqtis's is, for the T2 mirrors on crimlab.dev and noqtis.dev) | `t2 install pacwiz` |

## The package manager (no model needed)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** runs the package managers' own update commands, one at a time. Managers that need root are printed for you to run, never run by pacwiz.

**`pacwiz repos`** reads each copy's branches, worktrees, stashes and staged, changed and untracked files. It never fetches unless you ask (`pacwiz repos sync --apply`).

### The same, with a model

The model has the package manager's tools too: `find` (search the registries), `install`, `updates` (what is out of date), `update` and `repos`. Ask in plain words:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Where installs go.** Without `--here`, the model installs into the question's lab, and your own libraries stay as they are. With `--here`, it installs where packages usually live, as `pacwiz add` does.
- **What needs your yes.** It applies updates only with `--allow-update`, or after you say yes when it asks. A package that does not exist is refused, and a new or little-used one needs your yes.

## Research questions (needs a model)

The installer starts `pacwiz setup` for you when you run it in a terminal (`PACWIZ_NO_SETUP=1` skips it; run `pacwiz setup` any time). It looks for what you already have and lets you choose with the arrow keys:

- **Ollama on your machine.** Free and private. If [Ollama](https://ollama.com) is missing or not running, setup offers to install or start it, then to download a model. It finds model folders, on other drives too, lets you pick one or type a path. Then choose whether the model runs on your machine or in Ollama's cloud, and pick it from the list or type its name.
- **Ollama on another machine,** such as a server you reach by SSH or Tailscale: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), or forward the port with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **Ollama cloud models** (`ollama-cloud:NAME`).
- **An API key** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, by default Amazon's open-weight Ergo 1.0 as `global.amazon.ergo-1.0`, with `AWS_BEARER_TOKEN_BEDROCK` and `AWS_REGION`) or OpenRouter, or any OpenAI-compatible server. Ergo's open weights (`Amazon-FMR/Ergo` on Hugging Face) served by vLLM or SGLang work through the OpenAI-compatible route. Name a model after the provider, such as `gemini:MODEL` for one of Google's newer models.
- **Claude Code**, if it is installed.

If you use Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI or Antigravity, `pacwiz import` brings over:
- their notes about you;
- their MCP servers, including servers kept for one project, which then start only inside that project;
- their API keys;
- their model.

pacwiz offers this during setup, showing the list before anything changes, and mentions anything new later.

Then ask:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** Each question runs in a lab: a folder with its own package library. It keeps the code, the output, every step and every decision made about it.

**Commands for labs:**
- `pacwiz labs` lists them.
- `pacwiz replay LAB` runs a lab again and reports what changed.

**Options:**
- `--allow-install` lets the model install packages into the lab.
- `--here` uses your own R or Python, the current folder, and your usual libraries.

**In the interactive screen,** the model can start helpers (subtasks) that run at the same time, and you can send a question to the background with `/bg`. `/agents` lists everything running; arrow keys and Enter open one.

**Long questions.** When a question has many steps, pacwiz keeps the conversation inside the model's context window, as Hermes and Claude Code do. At 75% of the window it trims old tool output, then condenses the middle of the conversation if it has to. Your question and the latest steps are always kept.

## From other agents

pacwiz is also an MCP server, so other agents can use its tools (search packages, read documentation, run code in a sandboxed lab, find updates, compare repositories). Each agent's own way of adding it:

| Agent | Add pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Each of these runs `pacwiz serve`, so the pacwiz program must be installed first.


```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` knows 38 agents and where each keeps its MCP settings, on Linux, macOS and Windows: Claude Code and Claude Desktop, Codex, Cursor, VS Code (and Copilot in it), the Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf and Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio and more (the list follows [REA](https://github.com/morluto/rea)'s catalogue). Where an agent has its own command for this (`claude mcp add`, `codex mcp add`, `code --add-mcp`), it is used; otherwise the agent's settings file gets the one entry for pacwiz in that file's own form, with every other setting kept and a copy of the old file saved beside it (`FILE.pacwiz-backup`). A settings file with comments in it is left alone, and pacwiz prints the entry to add by hand. `--dry-run` shows what would change.

The command written is pacwiz's absolute path, because an app started from a dock or menu does not see your shell's `PATH`; `--use-path` writes plain `pacwiz` instead, for a pacwiz that moves (a version manager, say). By hand it is the same thing:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**More connections:**
- `pacwiz call TOOL JSON` runs one tool and prints the result.
- `pacwiz bridge` runs the tools of a Claude Managed Agents session on your machine.

## From R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Without remotes or pak, base R does it:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

There are clients for Python, Go, TypeScript, Java, C++, Rust, Ruby and .NET in `clients/`. Each has a manual, with a getting-started guide and a page for every call: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Safety

A model can be wrong, and it can be fooled by text it reads. pacwiz limits what its code can do either way.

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

[THREATS.md](THREATS.md) goes through each known way an AI tool can do harm and what pacwiz does about it. [SECURITY.md](SECURITY.md) says how to report a problem.

## Settings

`pacwiz config` lists every setting with its environment variable and default. `pacwiz config set KEY VALUE` saves one.

| Setting | What it does |
|---|---|
| `model` | which model to use |
| `approvals` | `ask` (every step), `auto` (only risky steps), `off` |
| `hosts` | sites model code may reach, such as `pypi.org,cran.r-project.org` |
| `keyhosts` | which key may go to which site (`NAME=host`; `NAME:write=host` lets it write) |
| `ctx` | the model's context window, in tokens |
| `steps` | the most turns a question may take (25 by default) |
| `max_tokens` | a token limit per question; off by default |

Keys live in `keys.env` in pacwiz's folder, readable by you only.

## Benchmarks and tests

- [BENCH.md](bench/BENCH.md): speed, size and install times, measured by the scripts in `bench/`. The nightly `bench` workflow regenerates it: each run shows the new tables on its summary page and keeps them as its `bench` artifact.
- [bench/accuracy](bench/accuracy): pacwiz, Claude Code, Codex and Hermes answering the same questions on the same model.
- [bench/redteam](bench/redteam): twelve injection attacks hidden in a data file, run through a real model.
- `core/tests/breach.sh` runs on every push, on Linux, macOS and Windows. It checks what code can reach if a model is fooled: files, credentials, keys, the network.

## Repository

| Folder | Contents |
|---|---|
| `core/` | the pacwiz program (Rust) |
| `r/`, `clients/` | the R client and the clients for other languages |
| `bench/` | benchmarks |
| `.github/workflows/` | CI: Linux, macOS and Windows on x86 and ARM, FreeBSD, OpenBSD and NetBSD, nine Linux distributions (Wolfi among them), fuzzing, CodeQL, sanitizers |

Documentation: https://pacwiz.crimlab.dev

## Citing pacwiz

Use GitHub's "Cite this repository" button, which reads [CITATION.cff](CITATION.cff). It gives the citation for pacwiz, and lists the benchmarks under its references if you use their results.

## Licence

- **The software** is copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) and licensed under the [GNU General Public License, version 3 or later](LICENSE) (SPDX: `GPL-3.0-or-later`). Contributions are taken under the same licence. The vendored Windows sandbox in `core/vendor/srt-win` keeps its Apache-2.0 licence.
- **The benchmark results and data** (`bench/BENCH.md` and the questions, data and results in `bench/accuracy/` and `bench/redteam/`) are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). You may reuse them if you credit "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" and share what you make from them alike. See [bench/LICENSE.md](bench/LICENSE.md); `REUSE.toml` lists the files exactly.
