# pacwiz clients

Thin clients for the pacwiz program. Licensed under Apache-2.0 OR BSD-3-Clause OR MIT (see `LICENSE-APACHE`, `LICENSE-BSD`, `LICENSE-MIT`); not published anywhere yet. Each starts
`pacwiz serve` and talks MCP (JSON-RPC lines on stdin/stdout). No client links to the program,
so there is no shared memory between languages. The program is found through `PACWIZ_CORE`,
else `pacwiz` on `PATH`.

| language | file | needs | build and test |
|---|---|---|---|
| C++ | `cpp/pacwiz.hpp` (one header) | C++17, 20 or 23; g++, clang++ or MSVC | `g++ -std=c++17 test.cpp -o t && ./t` |
| Go | `go/` | Go 1.26.12+, standard library only | `go test ./...` |
| TypeScript | `ts/pacwiz.ts` | Node 22.6+ (or any TS build) | `npm install && npm run check && npm test` |
| Java | `java/src/...` | Java 11+, standard library only | see `.github/workflows/ci.yml` |
| R | `../r/` | R 4.1+, jsonlite | `R CMD check` |

Each client has a manual in its language's own format, built by `.github/workflows/docs.yml`
with warnings as errors and published at https://pacwiz.crimlab.dev/manual/: R (roxygen help
pages, a vignette, pkgdown), Python (Sphinx, `python/docs`), TypeScript (TypeDoc,
`npm run docs`), Go (doc comments and examples, `go doc`), Java (Javadoc), C++ (Doxygen,
`cpp/Doxyfile`) and Rust (rustdoc).

Every client exposes the same calls: start (with or without installs allowed), `tools`, `call`,
`run`, `find`, `help`, `install`, close, and a one-shot `aye` that runs `pacwiz aye --json`.

Every client runs the same conformance checks in CI: the tool list, `run` returning `42`,
an R error reported as an error, `install` refused unless allowed, Unicode and escapes passed
through unchanged, and `aye` with the scripted model.
