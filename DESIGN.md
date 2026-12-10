# pacwiz (working name): design v2, 2026-12-08

Licence: GPL-3.0-or-later (VSR, 2026-12-10; Apache-2.0 OR BSD-3-Clause OR MIT on 2026-12-09, and MPL-2.0, MIT, BSD-3-Clause OR Apache-2.0, GPL-2.0-or-later and MIT OR Apache-2.0 earlier that day); the benchmark results and data are CC BY-SA 4.0.
Earlier drafts: v1 (this file, R-only) and the "peira" artifact. Both critiqued in section 9.

## 1. Problem (must be real, or we stop)
Checking a result across packages is slow manual work: find candidate packages, install them
without breaking your own library, learn each API, run the same analysis in each, compare,
write down versions. VSR does this by hand today: crimlab tests read stored dev/ref values
computed from related packages; bricklayer was checked against other implementations.
pacwiz does that loop for anyone, in any language, and keeps a replayable record:
  1. "Do fixest, plm and lm agree on this model?"         (cross-check)
  2. "Which package fits this fastest / most accurately?"  (choose)
  3. "Try package X on my data without touching my setup"  (explore safely)
  4. "Did version N+1 of X change my numbers?"            (regression check)
  5. "Rebuild the reference values for my test suite"     (crimlab dev/ref, automated)
Success = (5) works for crimlab with zero hand edits. That is the first acceptance test.

## 2. Shape: protocol first, one core, thin clients
    pacwiz core  (Rust, one static binary, no unsafe in our code)
      - agent loop, provider clients, memory, lab (sandboxed runs), records
      - speaks MCP (JSON-RPC 2.0) on stdio and HTTP: this IS the cross-language API
    clients      each 100-300 lines, spawn the core and speak MCP; no FFI, no shared memory
      - R (CRAN, pure R), Python, TypeScript/Node, Go, Java, C# , Ruby, ...
      - C: one header, C99 (builds as C11/C17/C23); C++: header-only, C++17 (works in 20/23)
      - any MCP client (Claude Code, Codex, Gemini CLI, Cursor) uses the core directly
Why: FFI bindings (noqtis style) mean per-language builds and per-language memory bugs at the
boundary. A process + protocol boundary has none, and every language that can spawn a process
and read JSON gets support for free. MCP already won as the protocol, so clients mostly exist.

Memory safety: Rust removes memory-corruption bugs, not logic bugs. Ubuntu 25.10 shipped
Rust coreutils and sudo-rs: the date -r bug broke unattended upgrades and sudo-rs needed two
security fixes, none of them memory bugs. So: Rust core + the test and benchmark gates below.

## 3. OS support (not "kernels")
An agent needs TLS, processes and files: user space, not kernel. Targets, each tested in CI:
linux x86_64/aarch64 (glibc + musl), macOS arm64/x86_64, Windows x86_64/arm64, FreeBSD.
Single static binary per target; distributed via GitHub releases, Homebrew, winget, cargo,
npm/PyPI wheels carrying the binary.

## 4. CRAN problem and fix
CRAN cannot download binaries at install, and Rust from source compiles for minutes (vendored
crates), which breaks "fast install". So the R package is pure R and works alone:
  - pure-R lab (child Rscript + temp library) and providers (curl + jsonlite), always works
  - if the core binary is on PATH, or the user runs pacwiz::get_core() (explicit consent,
    into tools::R_user_dir), the R client hands work to it for other languages + sandboxing
  - same memory format and record format either way
CRAN also needs a licence from the R licence list that lets CRAN redistribute forever:
"all rights reserved" could not go on CRAN, conda-forge, Debian or Homebrew core; Apache-2.0 OR BSD-3-Clause OR MIT
(chosen 2026-12-09; for R, Apache License (== 2.0) | BSD_3_clause + file LICENSE | MIT + file LICENSE) is on the R licence list and accepted by all of them.

## 5. Lab (the core feature)
  - each run: new temp env per ecosystem (R lib, uv venv, npm prefix, cargo target), shared
    download cache, binaries first (P3M / r-universe / wheels)
  - isolation ladder, best available, always reported in the record:
    container (podman/docker) > bubblewrap (Linux) > sandbox-exec (macOS) > AppContainer (Win)
    > plain child process (warns: runs with your permissions)
  - network on for install, off for run, when the isolation level allows
  - record = question, code, outputs, package versions + sources, model, cost, isolation level;
    replay(id) re-runs it; seal(id) signs with noqtis when present

## 6. Memory (verified sources; measured, not assumed)
ACE playbook deltas (arXiv:2510.04618) + ReasoningBank lessons from failures too
(arXiv:2509.25140) + GEPA offline tuning, opt-in (arXiv:2507.19457).
EvoMemBench (per peira draft) found no-memory beat memory on easy tasks, so memory is
retrieved only when relevant and the benchmark always reports with vs without memory.
Stored as SKILL.md folders, readable and editable by hand and by Claude Code.

## 7. Related packages (peers) to benchmark (all, same model, same tasks)
R:       ellmer+btw, mcptools, corteza+saber, gptr, hal, rairai, aisdk, LLMRagent, mini007,
         tidyllm, agenticr, rtemis.llm
general: Claude Code alone, Codex CLI, Gemini CLI, aider, OpenHands, smolagents, Goose
Metrics: task success (tasks with known numeric answers, section 1 types), tokens, cost,
wall time, install time, dependency count, load time, peak RSS, binary/tarball size,
tool-call overhead, crash/hang count, isolation escapes in a hostile-code suite.

## 8. Verification (every claim measured, in CI and in BENCH.md)
  - unit + property tests for every function; parsers fuzzed (JSON, SSE stream, MCP framing)
  - conformance suite: one set of MCP transcripts every client must pass, run per language
  - deterministic perf on every push: install, load, overhead, size, RSS -> bench/*.json
  - model benchmarks (cost tokens): nightly on zeus with a local Ollama model, weekly with
    paid models on VSR approval; results committed; BENCH.md generated, never typed by hand
  - a number not produced by CI does not go in README or BENCH.md

## 9. Critique of v1 and of the peira draft
  1. R-only: conflicts with "every language"; fixed by core + thin clients.
  2. No stated problem: fixed by section 1 and the crimlab acceptance test.
  3. "Better than every other package" was asserted; now it is a benchmark that can fail.
  4. Model code runs in an OS sandbox (Seatbelt, Landlock with seccomp, bubblewrap, AppContainer, or by choice on Windows sandbox-runtime's srt-win): writes to the lab only, credentials hidden, no API keys; with no working sandbox it refuses (PACWIZ_SANDBOX=off runs without one).
  5. peira: "two tools (find, run)" is right; keep it. Thousands of tools hurt retrieval.
  6. peira: Jev typed decisions: gptr already ships typed decision models with probabilities;
     not novel, keep only as risk gate, benchmark against gptr.
  7. Both: "all-in-one for everyone" is how projects die. 0.1 = section 1 items 1, 3, 5 in R
     + core, nothing else.
  8. Both: memory may make things worse; must be measured per task type.

## 10. Plan
0.1  core: providers (OpenAI-compatible, Anthropic, claude -p), find/run, R lab, records,
     MCP server; R client; bench harness + 3 peers; crimlab acceptance test
0.2  Python + Node labs, isolation ladder, memory, all R peers benchmarked
0.3  clients: Python, TS, Go, Java, C, C++; conformance suite; general peers benchmarked
0.4  GEPA tuning, Rust/Go labs, release licence decision, CRAN + registries

## 11. Licence and distribution (VSR 2026-12-08)
Decided 2026-12-09: Apache-2.0 OR BSD-3-Clause OR MIT for the software (MPL-2.0, MIT, BSD-3-Clause OR Apache-2.0, GPL-2.0-or-later and MIT OR Apache-2.0 for a few hours each first; Apache-2.0 brings a patent grant, BSD-3-Clause and MIT keep GPL-2.0 compatibility), CC BY-SA 4.0 for the benchmark results. Before that
it was all rights reserved. Still nothing published, until the product is finished,
tested, fuzzed and documented. Repo public only so CI is free.
Later, the Esri pattern. Esri ships two kinds of R package:
  - arcgislayers, arcgisutils, ... (Apache-2.0, ON CRAN): clients of ArcGIS web services
    (REST API calls). The proprietary part runs on Esri's servers, so CRAN only sees an
    open client of a web API, like any other API wrapper.
  - arcgisbinding (NOT on CRAN): needs a locally installed, licensed ArcGIS Pro; Esri
    distributes it from its own repository.
pacwiz can follow both:
  - CRAN route = web API: a hosted pacwiz service (Cloudflare Workers on rootcoder007.dev)
    runs the closed parts (agent loop, memory, model routing); the CRAN package runs the lab
    locally (fresh R processes, throwaway library) and calls the service over HTTPS. Tests
    run offline against recorded replies, so CRAN checks need no key or network.
  - arcgisbinding route = local program: r-universe client + install_core() binary.
Distribution channels that refuse closed-source content (checked 2026-12-08): CRAN (for a
package depending on closed software), Fedora/COPR (Fedora-approved licences only), openSUSE
OBS (OSI only), Debian main, conda-forge, Homebrew core. Allowed for binaries: GitHub
releases, own apt/dnf repos on Cloudflare R2, own Homebrew tap, Scoop, winget, Chocolatey,
AUR -bin, Snap, Flathub, ghcr.io, npm, PyPI.
Name: pacwiz (first jarviz, then jarwiz, renamed to pacwiz on 2026-12-08). Checked free that day on
PyPI, npm, crates.io, Go, Maven Central, JSR, RubyGems, NuGet, Hackage, Homebrew (formula and cask),
conda-forge, pub.dev, Chocolatey, AUR, Debian, Fedora, COPR, Snap, Repology, CRAN (and its archive),
Bioconductor, r-universe, Docker Hub, the GitHub user and organisation, the Apple App Store, the Mac App
Store and Google Play. No GitHub repo is named pacwiz. Domains: pacwiz.dev, .app, .io, .ai and .sh free;
pacwiz.com taken. Nearest name: packwiz, a Minecraft modpack manager (github.com/packwiz/packwiz),
different users. The site lives at pacwiz.crimlab.dev.

## 12. CLI-Anything (HKUDS, Apache-2.0 upstream)
Its CLI-Hub registry lists agent-ready CLIs for desktop software (QGIS, Blender, Zotero,
LibreOffice, ...). Plan: find also searches CLI-Hub; install can add a CLI-Hub CLI to the lab
(Python venv); run gains a shell mode. That extends "any package" to "any software".
Also list pacwiz itself in CLI-Hub once there is a public release.

## 13. Open
  - name: settled as pacwiz (see section 11)
  - release licence (later)
  - Rust core OK? (alternative Go: easier cross-compile, larger binary, GC)
