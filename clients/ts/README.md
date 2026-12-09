# pacwiz for TypeScript

pacwiz is an AI package manager and research agent. This is its TypeScript client: it starts
the pacwiz program and talks to it, so you can run R code in a lab and ask a model research
questions from Node. No dependencies; Node 22.6+ runs `pacwiz.ts` directly.

The client needs the pacwiz program: install it with the script in the project's README, or
set `PACWIZ_CORE` to its path.

## Run R code

```ts
import { Pacwiz } from "pacwiz";

const p = await Pacwiz.start();
const r = await p.run("fit <- lm(mpg ~ wt, data = mtcars)\nprint(round(coef(fit), 3))");
console.log(r.text);
console.log((await p.run("stop('no')")).isError);   // true: an R error is reported, not thrown
await p.close();
```

## Find, read and install packages

```ts
const p = await Pacwiz.start(true);                  // allow installs into the lab
console.log((await p.find("negative binomial mixed model")).text);
console.log((await p.help("glmmTMB", "glmmTMB")).text);
await p.install("glmmTMB");
await p.close();
```

Packages go into the lab's own library; yours are never changed.

## Ask a model

```ts
import { aye } from "pacwiz";

const a = await aye("Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?");
console.log(a.answer, a.model, a.steps, a.lab);
```

The model runs its code in the operating system's sandbox. Choose it with the second argument:
Ollama on this or another machine, Ollama Cloud, Anthropic, OpenAI, Google Gemini, DeepSeek,
OpenRouter, any OpenAI-compatible server, or Claude Code. `pacwiz setup` in a terminal sets a
model and keys once.

## Environment

- `PACWIZ_CORE`: the pacwiz program; else `pacwiz` on `PATH`.
- `PACWIZ_HOME`: where labs and settings are kept.
- `PACWIZ_MODEL`: the model, as in `aye`.
