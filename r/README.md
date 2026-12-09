# pacwiz for R

An interface to [pacwiz](https://github.com/rootcoder007/pacwiz), an AI
package manager and research agent. Ask a language model a research
question with `aye()`: it finds, installs and runs R packages in a lab of
its own, in sandboxed R processes, and keeps every step so the answer can be
checked and replayed with `replay()`. `run()` runs your own code in a lab.

The package talks to the pacwiz program; `install_core()` downloads it,
after asking, and checks its SHA-256.

```r
pacwiz::install_core()
pacwiz::aye("Do lm() and glm() give the same coefficient for wt in mpg ~ wt?")
```

Manual: <https://pacwiz.crimlab.dev/manual/r/>. Licence: Apache-2.0 OR
BSD-3-Clause OR MIT.
