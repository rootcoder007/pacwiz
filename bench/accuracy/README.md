# Answer accuracy: pacwiz, Claude Code, Codex and Hermes on one model

Each agent gets the same questions and runs on the same model (`deepseek-v4.1-flash:cloud` through Ollama), so the scores compare the agents, not the models. The right answers come from R (`truth.R`, `truth2.R`), never from memory.

| agent | round 1 (24 questions) | round 2 (11 harder) |
|---|---|---|
| pacwiz | 24 | 11 |
| Claude Code | 24 | 11 |
| Hermes | 24 | 11 |
| Codex | 22 | 8 |

Run on 2026-12-08, one try per question.

- **Round 1:** R's built-in datasets, a 600-row CSV (`data.csv`), and some maths and statistics.
- **Round 2 (`files2/`):**
  - a dirty file: duplicates, three ways of writing a missing value, thousands separators, stray spaces;
  - joining two files;
  - Cox and Kaplan-Meier models;
  - a seasonal ARIMA;
  - changing a regression's reference group;
  - dates written three ways;
  - a Benford's-law test.
- **Codex's misses:**
  - It read R's `NA` text as a value.
  - Four times it ended without a final answer. In three of them the model's tool calls came out as plain text, which Codex didn't run.

## Limits

- **Ceiling:** the three leaders got everything right, so these questions can't tell them apart.
- **Sample size:** one model and one try per question.
- **Setups differ:**
  - Claude Code could only run `Rscript`, `python3` and read and write files.
  - Hermes ran with its own home folder and memories.
  - In round 2, pacwiz worked in the question's folder (`--here`).

## Running it again

`truth.R` and `truth2.R` write the data files and `qs.json` / `qs2.json`.

`run.py` sends every question to every agent, four agents at a time. Each question runs in a fresh folder holding the data, and a final `ANSWER:` line is checked against the R answer:

```
python3 run.py --out results1.jsonl
python3 run.py --qs qs2.json --files files2 --out results2.jsonl
```

`run.py` is set up for the machines it first ran on; change these before using it elsewhere:

- **The model and its address:** the `M` and `URL` constants, an Ollama server reached on `127.0.0.1:11435`.
- **Where pacwiz runs:** a host named `zeus`, with the data under `/tmp/evq` and the binary in `core/target/release`.
- **Hermes:** it runs under `sandbox-exec`, which exists only on macOS.

## Licence

The questions, data and results here are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Credit them as "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007), https://github.com/rootcoder007/pacwiz", and share what you make from them under the same licence. The scripts are not covered; see [bench/LICENSE.md](../LICENSE.md).
