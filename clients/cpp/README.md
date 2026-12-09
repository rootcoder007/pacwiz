# pacwiz for C++

pacwiz is an AI package manager and research agent. `pacwiz.hpp` is its C++ client, in one
header: it starts the pacwiz program and talks to it, so a C++ program can run R code in a lab
and ask a model research questions. C++17 or later; g++, clang++ or MSVC; no dependencies.

The client needs the pacwiz program: install it with the script in the project's README, or
set `PACWIZ_CORE` to its path.

## Run R code

```cpp
#include "pacwiz.hpp"
#include <iostream>

int main() {
    pacwiz::Client c;
    std::cout << c.run("fit <- lm(mpg ~ wt, data = mtcars)\nprint(round(coef(fit), 3))").text;
    std::cout << c.run("stop('no')").is_error << "\n";   // 1: an R error is reported, not thrown
}
```

## Find, read and install packages

```cpp
pacwiz::Client c(true);                                   // installs allowed, into the lab
std::cout << c.find("negative binomial mixed model").text;
std::cout << c.help("glmmTMB", "glmmTMB").text;
c.install({"glmmTMB"});
```

Packages go into the lab's own library; yours are never changed.

## Ask a model

```cpp
pacwiz::Value a = pacwiz::que("Do lm() and glm() agree on mpg ~ wt?");
std::cout << a["answer"].str() << "\n" << a["model"].str() << "\n";
```

The model runs its code in the operating system's sandbox. Models: Ollama on this or another
machine, Ollama Cloud, Anthropic, OpenAI, Google Gemini, DeepSeek, OpenRouter, any
OpenAI-compatible server, or Claude Code. `pacwiz setup` in a terminal sets a model and keys
once.

## Environment

- `PACWIZ_CORE`: the pacwiz program; else `pacwiz` on `PATH`.
- `PACWIZ_HOME`: where labs and settings are kept.
- `PACWIZ_MODEL`: the model, as in `que`.

## Build and test

```sh
g++ -std=c++17 -Wall -Wextra test.cpp -o t && ./t
doxygen            # the manual, into docs/
```
