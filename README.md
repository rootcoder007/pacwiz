# jarwiz

Ask a research question in plain words. An AI model finds packages (R, Python, Node),
reads their help, installs them into a throwaway lab, runs the code in separate processes
and answers with the numbers and the code. Every step is recorded and can be replayed.
`jarwiz up` checks and updates every package manager on the machine; `jarwiz add` installs
R packages from CRAN, r-universe or GitHub with their dependencies.

Install (Linux and macOS; Windows: `irm https://raw.githubusercontent.com/rootcoder007/jarwiz/main/install.ps1 | iex`):

```sh
curl -fsSL https://raw.githubusercontent.com/rootcoder007/jarwiz/main/install.sh | sh
```

Until the first release, the script builds from source (it needs Rust and git).

```sh
jarwiz que "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
jarwiz que --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
jarwiz labs                 # every lab, with its question
jarwiz replay <lab>         # re-run a lab, report which outputs changed
jarwiz serve                # MCP server: Claude Code, Codex, Gemini CLI use the same tools
```

From R:

```r
library(jarwiz)
que("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
```

Models: a local Ollama model, Anthropic, OpenAI, OpenRouter, any OpenAI-compatible
server, or Claude Code. With no setting, jarwiz uses the first one it finds.

Your own R library is never changed. R code runs as you, in a separate process:
that is not a security sandbox yet.

## Layout

| folder | what | licence |
|---|---|---|
| `core/` | the jarwiz program (Rust) | all rights reserved |
| `r/`, `clients/` | R, C++, Go, TypeScript, Java, Python and Rust clients | all rights reserved for now |
| `.github/workflows/bench.yml` | reruns every benchmark nightly and commits `BENCH.md` | |
| `bench/` | benchmarks and acceptance tests; results in `BENCH.md` | |

Measured numbers are in [BENCH.md](BENCH.md), produced by the scripts, never typed.
