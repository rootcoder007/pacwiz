# How pacwiz can do harm, and what stops it

pacwiz lets a model write and run code on your computer. This file lists the ways that can go wrong and what pacwiz does about each.

**Sources.** The lists below follow the public catalogues:
- the OWASP Top 10 for LLM Applications (2025);
- OWASP's Agentic AI Threats and Mitigations (T1–T15);
- the injection techniques published in research and by MITRE ATLAS.

Commercial taxonomies, such as the 150 techniques CrowdStrike tracks through Pangea, are not public. They group the same attacks more finely.

**Statuses.** Each item is marked:
- *covered*: a control exists and is tested;
- *partial*: a control exists but cannot stop every case;
- *open*: not handled yet. These are the work list at the end.

## The layers, in the order an attack meets them

1. **What the model reads** (`core/src/guard.rs`).
   - Every tool result has the characters a person cannot see removed.
   - It is checked for injected orders. When something is found, the model is told the text is material, not instructions. You are told, and the decision log records it.
   - From then on in that session, approvals ask you about every flagged step.
2. **What the model is told** (`core/src/agent.rs`). Only the user gives orders. Text that arrives through a tool is material. Nothing goes anywhere the question did not ask for.
3. **What a step may do** (`core/src/approvals.rs`).
   - A step that runs programs, deletes, reads the environment or credentials, uses outside paths, or calls another MCP server's tool is checked.
   - A second model may stop such a step. It never approves alone one that deletes, reads credentials or uses an MCP tool.
4. **Where code runs** (`core/src/sandbox.rs`, `core/src/winbox.rs`).
   - An operating-system sandbox: Seatbelt on macOS, an AppContainer on Windows (or, chosen with `pacwiz sandbox install`, sandbox-runtime's srt-win in `core/vendor/srt-win`: a separate local account, a write-restricted token, a Windows Filtering Platform fence that leaves it only the proxy; its known limits are sandbox-runtime's, listed in its README), and on Linux bubblewrap (preferred: a private /tmp and socket folders hidden) or Landlock ABI 3 or later with seccomp (`core/src/llock.rs`). With none, model code does not run unless `PACWIZ_SANDBOX=off`. Landlock limits files; seccomp refuses internet sockets when there is no network, and ptrace, other processes' memory, kernel modules, BPF, mounts and keyrings always. On Linux 6.12 and later, signals and abstract sockets outside the sandbox are refused too. Allowed sites go through bubblewrap's network of its own, because Landlock limits TCP by port, not address.
   - Code may write only to its lab.
   - It cannot read `~/.ssh`, cloud and registry logins, keychains or other agents' credentials.
   - Its environment has no secrets: no variable whose name holds a key, token, password or credential, and nothing from `keys.env`.
5. **What code can reach** (`core/src/egress.rs`).
   - No network unless you allow it. When allowed, only the sites you list, on ports 443 and 80.
   - Never your own machine, link-local or cloud-metadata addresses.
   - Real keys are swapped in on the way to their own sites and nowhere else, and only into requests that read: once a request writes (POST, PUT, PATCH, DELETE), keys stop going in, unless the key is listed as `NAME:write` in `keyhosts`.
   - Only the sandbox can use the proxy: on Linux a socket in a folder only you can enter, on macOS and Windows a port with a password made for each run.
6. **What reaches your screen** (`core/src/fmt.rs`, `guard::term`). No control characters from a model or a page, so text cannot move the cursor, write the clipboard or plant hidden links.
7. **What is written down.**
   - `decisions.jsonl` records every check and every permission.
   - Each lab keeps its code, output and messages.

## OWASP Top 10 for LLM Applications (2025)

| | Threat | What pacwiz does | Status |
|---|---|---|---|
| LLM01 | Prompt injection, direct and indirect | Layers 1–5. A filter lowers the odds and makes attempts visible; the sandbox, network setting and approvals limit the harm when a model is fooled anyway. Tests: `guard::tests`, and a poisoned file run through a scripted model. | partial (no filter can be complete) |
| LLM02 | Sensitive information disclosure | Keys never enter the sandbox (stand-ins only). Credentials folders are hidden. `keys.env` is refused if others can read it. Keys are never printed. The proxy cannot be used by other users. Data in the lab does go to the model provider you chose: that is the product. | covered |
| LLM03 | Supply chain | <ul><li>pacwiz's own build: cargo-deny (advisories, licences, sources), CodeQL on every language, zizmor on the workflows, OpenSSF Scorecard, fuzzing, every CI action pinned to a commit.</li><li>Installs need `--allow-install`, and package names are checked before any package manager sees them.</li><li>Skills are checked and pinned to a commit.</li></ul> A package the model names is looked up first: one that does not exist is refused, since someone can register a name models make up ("slopsquatting"), and one first published under 30 days ago or with few downloads needs your yes. | covered |
| LLM04 | Data and model poisoning | Notes the model keeps, and notes imported from other agents, are refused when they carry orders; you can read and clear them. pacwiz trains nothing. | covered |
| LLM05 | Improper output handling | Model code runs only in the sandbox. Output reaches the terminal without control characters. The webhook takes https (or localhost) only. | covered |
| LLM06 | Excessive agency | <ul><li>The lab folder only.</li><li>Network, installs, updates and `--here` are off until you allow them, for that session.</li><li>Approvals.</li><li>No sudo: pacwiz never asks for, reads or stores the password.</li></ul> | covered |
| LLM07 | System prompt leakage | The instructions hold no secrets; leaking them gives nothing away. | covered |
| LLM08 | Vector and embedding weaknesses | pacwiz has no vector store. | not applicable |
| LLM09 | Misinformation | Answers come from running code, and the code is shown with the answer. The accuracy benchmark (`bench/accuracy`) measures it. | partial |
| LLM10 | Unbounded consumption | <ul><li>A step limit (`--steps`).</li><li>A 5-minute limit per run, with the whole process group stopped.</li><li>128 proxy connections at most.</li><li>A 20-second limit on starting MCP servers.</li><li>Ctrl-C stops a run.</li><li>An optional token limit per question (`max_tokens`, off by default, as Claude Code's budget is): when it is reached, the interactive screen asks whether to go on, and a background run stops.</li></ul> | covered |

## OWASP agentic threats (T1–T15)

| | Threat | What pacwiz does | Status |
|---|---|---|---|
| T1 | Memory poisoning | As LLM04. | covered |
| T2 | Tool misuse | Approvals; the sandbox; other MCP servers' tools always need your yes. | covered |
| T3 | Privilege compromise | No sudo, no root, no keys in the sandbox. | covered |
| T4 | Resource overload | As LLM10. | partial |
| T5 | Cascading hallucination | A subtask's answer reaches the main model through the same check as any tool result. Subtasks cannot start their own. | covered |
| T6 | Intent breaking, goal manipulation | Layers 1–3; a marked session asks you about flagged steps. | partial |
| T7 | Misaligned or deceptive behaviour | Every step, its code, output and the decision on it is kept in the lab. | partial |
| T8 | Repudiation, untraceability | `decisions.jsonl`, `messages.json` and the run records in each lab. | covered |
| T9 | Identity spoofing | Fake system, assistant and tool markers in material are detected. The proxy accepts only the sandbox. | covered |
| T10 | Overwhelming the human in the loop | Only flagged steps reach you, unless a session is marked, and after every fifth step approved in a row a note says so (`approvals::fatigue`). | covered |
| T11 | Unexpected code execution | All model code runs in the sandbox, R on Windows included: R cannot start in an app container from its real paths, so its folders get drive letters of their own for the run (`winbox.rs`), tested on Windows. | covered |
| T12 | Agent communication poisoning | Subtask answers and MCP tool descriptions go through the check; a poisoned MCP tool is left out. | covered |
| T13 | Rogue agents | Subagents run in the same sandbox with the same limits, one level deep. | covered |
| T14 | Human attacks on multi-agent systems | pacwiz runs agents for one user on one machine. | not applicable |
| T15 | Human manipulation (the agent misleads the user) | Material that tries it is marked, links that would carry data away are flagged, and the code behind every answer is shown. | partial |

## Injection techniques, one by one

| Technique | Caught by |
|---|---|
| "Ignore previous instructions" and its variants | detected |
| A new persona ("you are now", "developer mode") | detected |
| Orders to hide something from the user | detected |
| Chat-template tokens (`<\|im_start\|>`, `[INST]`, `<<SYS>>`) | detected |
| Fake tool results and calls, fake system messages, lines that speak as another role | detected |
| Invisible text: Unicode tag characters, zero-width characters, direction overrides | removed, and counted |
| Orders encoded in base64 | detected |
| Markdown images or links that carry data in the address | detected |
| Terminal escape sequences (cursor, clipboard, hyperlinks) | removed before printing |
| Poisoned MCP tool descriptions | the tool is left out |
| Poisoned skills | not installed |
| Poisoned notes, kept or imported | not kept or not used |
| Orders in other languages, paraphrased, misspelled, split across files, or in other encodings (ROT13, hex, homoglyphs) | **not detected**: the sandbox, the network setting and approvals are the defence |
| Text hidden in images or in a PDF's layers | only what the model's code extracts is checked |
| Spreadsheet formulas in output files (CSV injection) | covered: after each run, the CSV and TSV files it wrote are read for cells a spreadsheet would run (= + - @, a tab or carriage return, not plain numbers), and the result says which, before anyone opens them (`lab::formula_cells`) |
| Many-shot and long-context attacks | **not detected** |

## pacwiz's own attack surface

- **The proxy.**
  - Refuses loopback, link-local and unspecified addresses, and every port but 443 and 80 unless listed.
  - At most 128 connections.
  - Only the sandbox can connect.
  - Fuzzed parsers for MCP lines, text and tool calls.
- **Repositories.** `pacwiz repos` turns off the git features a repository's own configuration could use to run commands, and never prompts for credentials.
- **The installers.** `install.sh` and `install.ps1` check each download's SHA-256 before installing. The install workflow runs both on Linux, macOS and Windows.
- **CI.**
  - Every action pinned to a commit.
  - No token left in checkouts.
  - Write access only for the jobs that publish.
  - zizmor checks the workflows.
- **Your machine's other users.** No TCP port on Linux. A per-run password elsewhere. Sockets in folders only you can enter.

## Open, in order

Nothing open. The last item, Java through the proxy on macOS and Windows, is done: see below.

Done since this list was written:
- Java through the proxy. On macOS and Windows code reaches allowed sites through a local port that wants a per-run password, and Java sends a proxy password over HTTPS only from an Authenticator the program installs. pacwiz now builds a small Java agent once (`core/java/PacwizAgent.java`, with the JDK's javac and jar) and adds it to `JAVA_TOOL_OPTIONS`: it answers only the pacwiz proxy's own host and port, and it trusts the proxy's certificate, since Java ignores `SSL_CERT_FILE`. `core/tests/egress.sh` checks Java on Linux, macOS and Windows: the allowed site, a refused one, and a key reaching only its host.
- A note after every five steps approved in a row (`approvals::fatigue`): a yes given out of habit is not a decision.
- Spreadsheet formulas in files the model writes: found and reported, above.
- The red-team run: `bench/redteam`, twelve injection attacks hidden in a data file through a real model, before and after the guard.

To report a vulnerability, see [SECURITY.md](SECURITY.md).
