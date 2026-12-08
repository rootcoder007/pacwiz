# pacwiz

An AI package manager and research agent. The package manager needs no AI: `pacwiz add`
installs packages for R, Python, Node, Rust, Go, Ruby and Java where each language keeps them,
`pacwiz up` finds updates for every package manager on the machine (and the git clones and
GitHub installs no manager tracks), and `pacwiz repos` says which copy of a repository is the
real one. Add a model and it answers research questions by running code in a sandbox, with the
numbers and the code that produced them; every step is recorded and can be replayed.

Install (Linux and macOS; Windows: `irm https://pacwiz.crimlab.dev/install.ps1 | iex`):

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Until the first release, the script builds from source (it needs Rust and git).

```sh
pacwiz que "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz que --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz labs                 # every lab, with its question
pacwiz replay <lab>         # re-run a lab, report which outputs changed
pacwiz serve                # MCP server: Claude Code, Codex, Gemini CLI use the same tools
```

From R:

```r
library(pacwiz)
que("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
```

Models: a local Ollama model, Ollama cloud, Anthropic, OpenAI, OpenRouter, any
OpenAI-compatible server, or Claude Code. `pacwiz setup` finds what you have, and `pacwiz
import` brings over memories, MCP servers and keys from Claude Code, Codex and Hermes.

Code the model runs or installs is sandboxed (Seatbelt on macOS, bubblewrap on Linux, an
AppContainer on Windows): it writes only to its lab, cannot read your credentials, gets no API
keys, and reaches no network except the sites you name. Keys it needs reach their own site
only, swapped in on the way out. Risky steps wait for you, and every decision is logged.

The interactive screen (`pacwiz`) runs several agents at once: subtasks the model starts,
questions sent to the background with `/bg`, each one listed by `/agents` and opened with
`/open N`. Other MCP servers' tools can be added with `pacwiz mcp add`.

Documentation: https://pacwiz.crimlab.dev

## Layout

| folder | what | licence |
|---|---|---|
| `core/` | the pacwiz program (Rust) | all rights reserved |
| `r/`, `clients/` | R, C++, Go, TypeScript, Java, Python and Rust clients | all rights reserved for now |
| `.github/workflows/bench.yml` | reruns every benchmark nightly and commits `BENCH.md` | |
| `bench/` | benchmarks and acceptance tests; results in `BENCH.md` | |

Measured numbers are in [BENCH.md](BENCH.md), produced by the scripts, never typed.
