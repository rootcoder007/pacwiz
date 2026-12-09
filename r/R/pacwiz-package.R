#' pacwiz: AI package manager and research agent for R
#'
#' Ask a research question with [aye()]: a model answers by finding, installing
#' and running R
#' packages in a lab of its own, in sandboxed R processes, and every step is
#' kept. [run()]
#' runs your own code in a lab, [labs()] lists the labs and [replay()] runs one
#' again to see
#' what changed. [install_core()] downloads the pacwiz program the package talks
#' to.
#'
#' Start with `vignette("pacwiz")`.
#'
#' @section Models:
#' Ollama on your machine or another one (`OLLAMA_HOST`), Ollama Cloud,
#' Anthropic, OpenAI,
#' Google Gemini, DeepSeek, OpenRouter, any OpenAI-compatible server, and Claude
#' Code. Keys are
#' read from the environment or from pacwiz's own `keys.env` (set them with
#' `pacwiz setup`).
#'
#' @section Options and environment:
#' \describe{
#'   \item{`options(pacwiz.core)`, `PACWIZ_CORE`}{the path of the pacwiz
#'     program.}
#'   \item{`PACWIZ_HOME`}{where labs and settings are kept.}
#'   \item{`PACWIZ_MODEL`}{the model, as in [aye()]'s `model`.}
#'   \item{`options(pacwiz.releases)`}{a mirror of the GitHub releases for
#'     [install_core()].}
#'   \item{`options(pacwiz.allow_download)`}{let [install_core()]
#'     download without asking.}
#' }
#' @keywords internal
"_PACKAGE"
