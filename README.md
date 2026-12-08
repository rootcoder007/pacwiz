# pacwiz

Ask a research question in plain words. An AI model finds packages (R, Python, Node),
reads their help, installs them into a throwaway lab, runs the code in separate processes
and answers with the numbers and the code. Every step is recorded and can be replayed.
`pacwiz up` checks and updates every package manager on the machine; `pacwiz add` installs
R packages from CRAN, r-universe or GitHub with their dependencies.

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

Models: a local Ollama model, Anthropic, OpenAI, OpenRouter, any OpenAI-compatible
server, or Claude Code. With no setting, pacwiz uses the first one it finds.

Code the model runs or installs is sandboxed (Seatbelt on macOS, bubblewrap on
Linux): it writes only to its lab, cannot read your credentials and gets no API keys.
Your own libraries change only when you ask (`pacwiz add`, or `--here`).

## Layout

| folder | what | licence |
|---|---|---|
| `core/` | the pacwiz program (Rust) | all rights reserved |
| `r/`, `clients/` | R, C++, Go, TypeScript, Java, Python and Rust clients | all rights reserved for now |
| `.github/workflows/bench.yml` | reruns every benchmark nightly and commits `BENCH.md` | |
| `bench/` | benchmarks and acceptance tests; results in `BENCH.md` | |

Measured numbers are in [BENCH.md](BENCH.md), produced by the scripts, never typed.
