\name{pacwiz}
\alias{pacwiz}
\alias{que}
\alias{run}
\alias{labs}
\alias{replay}
\alias{install_core}
\alias{print.pacwiz_que}
\alias{print.pacwiz_run}
\title{Let an AI model try R packages in a throwaway library}
\description{
\code{que()} sends a question to a language model that can search for packages,
read their help pages, install them into a throwaway library and run R code in
separate R processes. Every step is recorded in a lab folder.
\code{run()} runs R code in a new lab without a model. \code{labs()} lists labs.
\code{replay()} re-runs a lab and reports which outputs changed.
\code{install_core()} downloads the pacwiz program for this system from the
project's GitHub releases, after asking, and checks its SHA-256 checksum.
}
\usage{
que(question, model = NULL, install = FALSE, steps = 25L)
run(code)
labs()
replay(lab)
install_core(version = "latest", ask = interactive())
}
\arguments{
\item{question}{The question, in plain words.}
\item{model}{\code{"provider:model"}, for example \code{"ollama:qwen3.5:4b"},
\code{"anthropic"}, \code{"openai:gpt-5"}, \code{"openrouter"} or \code{"claude"}.
\code{NULL} picks the first available: an API key in the environment, Claude Code,
then a local Ollama model.}
\item{install}{\code{TRUE} lets the model install packages (CRAN, r-universe or GitHub)
into the lab's own library. Your own library is never changed.}
\item{steps}{Most model turns before stopping.}
\item{code}{R code as a character vector.}
\item{lab}{A lab id from \code{labs()}, or a lab folder.}
\item{version}{Release to download: \code{"latest"} (falling back to the newest build of main, the \code{"dev"} pre-release, while there is no release), \code{"dev"}, or a version such as \code{"0.1.0"}.}
\item{ask}{Ask before downloading. Without asking, a download happens only when
\code{options(pacwiz.allow_download = TRUE)} is set.}
}
\value{
\code{que()}: a list with the answer, model, lab id, steps, token counts, cost (when
known) and seconds. \code{run()}: a list with \code{ok}, \code{output} and
\code{messages}. \code{labs()}: a data frame. \code{replay()}: invisibly,
\code{TRUE} when every output was the same. \code{install_core()}: invisibly,
the path of the installed program, or \code{FALSE} when declined.
}
\details{
Labs live in \code{tools::R_user_dir("pacwiz", "data")} unless the environment
variable \code{PACWIZ_HOME} names another folder. The core program is found through
\code{options(pacwiz.core)}, the environment variable \code{PACWIZ_CORE}, the
\code{PATH}, or the \code{bin} folder inside the labs folder.

R code runs as you, in a separate process; it is not a security sandbox.
}
\examples{
\dontrun{
que("Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?")
que("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
labs()
}
}
