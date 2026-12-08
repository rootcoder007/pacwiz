# jarviz clients

Thin clients for the jarviz program. All rights reserved for now (see `LICENSE`); not published anywhere. Each starts
`jarviz serve` and talks MCP (JSON-RPC lines on stdin/stdout). No client links to the program,
so there is no shared memory between languages. The program is found through `JARVIZ_CORE`,
else `jarviz` on `PATH`.

| language | file | needs | build and test |
|---|---|---|---|
| C++ | `cpp/jarviz.hpp` (one header) | C++17, 20 or 23; g++, clang++ or MSVC | `g++ -std=c++17 test.cpp -o t && ./t` |
| Go | `go/` | Go 1.21+, standard library only | `go test ./...` |
| TypeScript | `ts/jarviz.ts` | Node 22.6+ (or any TS build) | `npm install && npm run check && npm test` |
| Java | `java/src/...` | Java 11+, standard library only | see `.github/workflows/ci.yml` |
| R | `../r/` | R 4.1+, jsonlite | `R CMD check` |

Every client exposes the same calls: start (with or without installs allowed), `tools`, `call`,
`run`, `find`, `help`, `install`, close, and a one-shot `que` that runs `jarviz que --json`.

Every client runs the same conformance checks in CI: the tool list, `run` returning `42`,
an R error reported as an error, `install` refused unless allowed, Unicode and escapes passed
through unchanged, and `que` with the scripted model.
