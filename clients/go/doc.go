// Package pacwiz is the Go client for pacwiz, an AI package manager and research agent.
//
// It starts the pacwiz program (`pacwiz serve`) and talks to it over MCP, JSON-RPC lines on
// stdin and stdout, so a Go program can run R code in a lab and ask a model research
// questions. No cgo and no dependencies outside the standard library.
//
// # The program
//
// The client needs the pacwiz program: install it with the script in the project's README, or
// set PACWIZ_CORE to its path (see [Bin]).
//
// # Running code
//
// [Start] gives a [Client] with a lab of its own. [Client.Run] runs R code there,
// [Client.Find] and [Client.Help] search for packages and read their help, and
// [Client.Install] installs packages into the lab, never into your own libraries.
//
// # Asking a model
//
// [Que] asks a research question. The model writes and runs the code in the operating
// system's sandbox and every step is kept. Models: Ollama on this or another machine
// (OLLAMA_HOST), Ollama Cloud, Anthropic, OpenAI, Google Gemini, DeepSeek, OpenRouter, any
// OpenAI-compatible server, or Claude Code. `pacwiz setup` in a terminal sets a model and keys
// once.
//
// # Environment
//
//   - PACWIZ_CORE: the pacwiz program; else pacwiz on PATH.
//   - PACWIZ_HOME: where labs and settings are kept.
//   - PACWIZ_MODEL: the model, as in [Que].
package pacwiz
