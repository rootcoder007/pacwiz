exe <- function(name, windows = .Platform$OS.type == "windows") {
  if (windows) paste0(name, ".exe") else name
}

bin_dir <- function() file.path(tools::R_user_dir("pacwiz", "data"), "bin")

# name in an absolute PATH entry, never the current folder: Sys.which() on
# Windows looks there first, so a pacwiz.exe left in the working directory
# would run (CWE-427)
on_path <- function(name, windows = .Platform$OS.type == "windows") {
  # on Windows only .exe and .com: a .cmd or .bat earlier on PATH would run
  # through cmd.exe, which reads the arguments as commands of its own
  exts <- if (windows) c(".exe", ".com") else ""
  abs <- if (windows) "^([A-Za-z]:[/\\\\]|[/\\\\]{2})" else "^/"
  dirs <- strsplit(Sys.getenv("PATH"), .Platform$path.sep, fixed = TRUE)[[1]]
  for (d in dirs[grepl(abs, dirs)]) {
    for (e in exts) {
      f <- file.path(d, paste0(name, e))
      if (file.exists(f) && !dir.exists(f) &&
            (windows || file.access(f, 1L) == 0L)) {
        return(f)
      }
    }
  }
  ""
}

core <- function() {
  p <- getOption("pacwiz.core", Sys.getenv("PACWIZ_CORE"))
  if (nzchar(p) && file.exists(p)) return(normalizePath(p))
  p <- on_path("pacwiz")
  if (nzchar(p)) return(p)
  p <- file.path(bin_dir(), exe("pacwiz"))
  if (file.exists(p)) return(p)
  ""
}

core_path <- function() {
  p <- core()
  if (!nzchar(p)) {
    stop("the pacwiz program was not found. Run pacwiz::install_core(), ",
         "put it on PATH, or set ",
         "options(pacwiz.core = \"/path/to/pacwiz\").", call. = FALSE)
  }
  p
}

home <- function() {
  h <- Sys.getenv("PACWIZ_HOME")
  if (nzchar(h)) h else tools::R_user_dir("pacwiz", "data")
}

read_text <- function(f) {
  paste(readLines(f, warn = FALSE, encoding = "UTF-8"), collapse = "\n")
}

call_core <- function(args, input = NULL) {
  out <- tempfile()
  err <- tempfile()
  on.exit(unlink(c(out, err)), add = TRUE)
  keep <- Sys.getenv(c("PACWIZ_HOME", "PACWIZ_RSCRIPT"), unset = NA)
  on.exit(for (k in names(keep)) {
    if (is.na(keep[[k]])) {
      Sys.unsetenv(k)
    } else {
      do.call(Sys.setenv, as.list(keep[k]))
    }
  }, add = TRUE)
  Sys.setenv(PACWIZ_HOME = home(),
             PACWIZ_RSCRIPT = file.path(R.home("bin"), "Rscript"))
  inf <- ""
  if (!is.null(input)) {
    inf <- tempfile()
    on.exit(unlink(inf), add = TRUE)
    writeLines(input, inf, useBytes = TRUE)
  }
  # system2() quotes the program itself (see ?system2); the arguments are
  # quoted here
  st <- system2(core_path(), shQuote(args), stdout = out, stderr = err,
                stdin = inf)
  list(status = st, stdout = read_text(out), stderr = read_text(err))
}

#' Ask a model a research question
#'
#' Sends a question to a language model that answers by running R code. The
#' model can search CRAN, r-universe and GitHub for packages, read their help
#' pages, install them into the question's own library (with
#' `install = TRUE`) and run code, each step in a new R process. Every step is
#' kept in a lab folder, so the answer can be checked and replayed with
#' [replay()].
#'
#' Code the model writes runs in the operating system's sandbox (Seatbelt on
#' macOS, bubblewrap on Linux, an AppContainer on Windows): it can write only
#' to its lab, cannot read your credentials or keys, and reaches no network
#' unless the `hosts` setting allows a site. Your own R library is never
#' changed.
#'
#' @param question The question, in plain words: one string.
#' @param model `"provider:model"`, for example `"ollama:qwen3.5:4b"`,
#'   `"anthropic"`, `"openai:gpt-5"`, `"gemini"`, `"deepseek"`,
#'   `"openrouter"` or `"claude"` (Claude Code). `NULL` uses the `model`
#'   setting, else the first API key found in the environment, then Claude
#'   Code, then a local Ollama model.
#' @param install `TRUE` lets the model install packages into the lab's own
#'   library.
#' @param steps The most model turns before it must answer.
#' @return A list of class `pacwiz_aye`: `answer`, `model`, `lab` (its id),
#'   `steps`, `tokens_in`, `tokens_out`, `cost` (when the provider reports it)
#'   and `secs`. Printing shows the answer and one line of figures.
#' @seealso [run()] to run code without a model, [labs()] and [replay()] for
#'   what was kept.
#' @examples
#' \dontrun{
#' # needs a model: an API key, Claude Code or Ollama
#' aye("Do lm() and glm() give the same coefficient for wt in mpg ~ wt?")
#' aye("Which CRAN package fits a negative binomial mixed model?",
#'     install = TRUE)
#' aye("Median of mtcars$mpg?", model = "ollama:qwen3.5:4b", steps = 5)
#' }
#' @export
aye <- function(question, model = NULL, install = FALSE, steps = 25L) {
  stopifnot(is.character(question), length(question) == 1L,
            nzchar(question))
  args <- c("aye", "--json", "-q", "--steps", as.character(as.integer(steps)))
  if (!is.null(model)) args <- c(args, "-m", model)
  if (isTRUE(install)) args <- c(args, "--allow-install")
  # "--": a question that starts with "-" is the question, not an option
  r <- call_core(c(args, "--", question))
  if (r$status != 0L) stop(r$stderr, call. = FALSE)
  structure(jsonlite::fromJSON(r$stdout), class = "pacwiz_aye")
}

#' @export
print.pacwiz_aye <- function(x, ...) {
  cat(x$answer, "\n\n", sep = "")
  cat(sprintf("[%s | %d steps | %s tokens in, %s out | %.1f s | lab %s]\n",
              x$model, x$steps, x$tokens_in, x$tokens_out, x$secs, x$lab))
  invisible(x)
}

#' Run R code in a new lab
#'
#' Runs your code in a new R process (`Rscript --vanilla`) inside a new lab
#' folder, with no model, and keeps the code and its output there like any
#' other step. This is your own code: it runs as you, outside the sandbox
#' that holds code a model writes.
#'
#' @param code R code: a character vector, one or more lines.
#' @return A list of class `pacwiz_run`: `ok` (`TRUE` when the code finished
#'   without an error), `output` (what it printed) and `messages` (messages,
#'   warnings and errors). Printing shows the output, and the messages as a
#'   message.
#' @seealso [aye()] to let a model write the code.
#' @examplesIf nzchar(Sys.which("pacwiz"))
#' r <- run("x <- 6 * 7\nprint(x)")
#' r$ok
#' r$output
#' run("stop('boom')")$ok
#' @export
run <- function(code) {
  stopifnot(is.character(code))
  r <- call_core(c("run", "-q", "-"), input = code)
  structure(list(ok = r$status == 0L, output = r$stdout, messages = r$stderr),
            class = "pacwiz_run")
}

#' @export
print.pacwiz_run <- function(x, ...) {
  if (nzchar(x$output)) cat(x$output, "\n", sep = "")
  if (nzchar(x$messages)) message(x$messages)
  invisible(x)
}

#' List the labs
#'
#' Each question asked and each [run()] gets a lab folder: the code of every
#' step, its output, the package versions it loaded and the model's
#' decisions.
#'
#' @return A data frame with one row per lab: `lab` (its id, which [replay()]
#'   takes) and `question` (`NA` for a lab made by [run()]).
#' @details Labs are kept in `tools::R_user_dir("pacwiz", "data")`, or in the
#'   folder the environment variable `PACWIZ_HOME` names.
#' @examples
#' labs()
#' @export
labs <- function() {
  d <- file.path(home(), "labs")
  ids <- sort(list.files(d))
  q <- vapply(ids, function(i) {
    f <- file.path(d, i, "que.json")
    if (file.exists(f)) jsonlite::fromJSON(f)$question else NA_character_
  }, "")
  data.frame(lab = ids, question = unname(q), stringsAsFactors = FALSE)
}

#' Replay a lab and compare
#'
#' Runs every step of a lab again, in order, with the same code, and reports
#' each output that changed: a check that the answer still holds, for example
#' after a package update.
#'
#' @param lab A lab id from [labs()] (or the `lab` of a [aye()] result), or a
#'   lab folder.
#' @return Invisibly, `TRUE` when every output was the same. The report is
#'   printed.
#' @examples
#' \dontrun{
#' a <- aye("Median of mtcars$mpg?")
#' replay(a$lab)
#' }
#' @export
replay <- function(lab) {
  stopifnot(is.character(lab), length(lab) == 1L)
  r <- call_core(c("replay", lab))
  if (r$status == 2L) stop(r$stderr, call. = FALSE)
  cat(r$stdout, "\n", sep = "")
  invisible(r$status == 0L)
}

asset <- function(sys = Sys.info()[["sysname"]],
                  machine = Sys.info()[["machine"]]) {
  m <- tolower(machine)
  arch <- switch(m, arm64 = , aarch64 = "aarch64",
                 x86_64 = , amd64 = , `x86-64` = "x86_64", m)
  os <- switch(sys, Linux = "linux", Darwin = "macos", Windows = "windows",
               tolower(sys))
  paste0("pacwiz-", os, "-", arch, if (os == "windows") ".exe" else "")
}

url_ok <- function(u) {
  r <- try(suppressWarnings(curlGetHeaders(u)), silent = TRUE)
  !inherits(r, "try-error") && any(attr(r, "status") %in% c(200L, 302L))
}

# Where a version's build for this system is downloaded from.
core_url <- function(version, a = asset(), found = NULL) {
  base <- getOption("pacwiz.releases",
                    "https://github.com/rootcoder007/pacwiz/releases")
  dev <- file.path(base, "download", "dev", a)
  if (identical(version, "dev")) return(dev)
  if (!identical(version, "latest")) {
    return(file.path(base, "download", sub("^v?", "v", version), a))
  }
  url <- file.path(base, "latest", "download", a)
  ok <- if (is.null(found)) url_ok(url) else found(url)
  # no real release yet: the newest build of main (the dev pre-release)
  if (ok) url else dev
}

# TRUE to go ahead with the download; stops when not allowed to ask.
may_download <- function(url, dest, ask) {
  if (ask) {
    q <- sprintf("Download the pacwiz program from\n  %s\nto\n  %s ?",
                 url, dest)
    return(isTRUE(utils::askYesNo(q)))
  }
  if (!interactive() && !isTRUE(getOption("pacwiz.allow_download"))) {
    stop("not downloading without asking: call install_core(ask = TRUE), ",
         "or set options(pacwiz.allow_download = TRUE)", call. = FALSE)
  }
  TRUE
}

# Stops unless file f has the SHA-256 written first in file sums.
check_sha256 <- function(f, sums, got = sha256_of(f)) {
  want <- strsplit(readLines(sums, warn = FALSE)[1], "[[:space:]]+")[[1]][1]
  if (is.na(got)) {
    stop("cannot check the download's SHA-256 here (no tools::sha256sum ",
         "before R 4.5, and no sha256sum, shasum or certutil): not ",
         "installing an unchecked program", call. = FALSE)
  }
  if (!identical(tolower(got), tolower(want))) {
    stop("checksum mismatch: download refused", call. = FALSE)
  }
  invisible(TRUE)
}

#' Download the pacwiz program
#'
#' The R package is a thin client: the work is done by the pacwiz program.
#' This downloads the build for this system from the project's GitHub
#' releases, checks it against its published SHA-256 checksum, and puts it in
#' the `bin` folder of `tools::R_user_dir("pacwiz", "data")`.
#'
#' `options(pacwiz.releases)` names a mirror of those releases, laid out the
#' same way (`.../download/vVERSION/FILE`), for a machine that cannot reach
#' GitHub.
#'
#' The program is looked for, in order, in `getOption("pacwiz.core")`, the
#' environment variable `PACWIZ_CORE`, the `PATH`, and that `bin` folder.
#'
#' @param version `"latest"` (the newest release; while there is none, the
#'   newest build of the main branch), `"dev"` (that build), or a version such
#'   as `"0.1.0"`.
#' @param ask Ask before downloading. Without asking, a download happens only
#'   when `options(pacwiz.allow_download = TRUE)` is set.
#' @return Invisibly, the path of the installed program, or `FALSE` when
#'   declined.
#' @examples
#' \dontrun{
#' install_core()
#' install_core("0.1.0")
#' }
#' @export
install_core <- function(version = "latest", ask = interactive()) {
  url <- core_url(version)
  dest <- file.path(bin_dir(), exe("pacwiz"))
  if (!may_download(url, dest, ask)) return(invisible(FALSE))
  dir.create(bin_dir(), recursive = TRUE, showWarnings = FALSE)
  tmp <- tempfile()
  sums <- paste0(tmp, ".sha256")
  on.exit(unlink(c(tmp, sums)), add = TRUE)
  utils::download.file(url, tmp, mode = "wb", quiet = TRUE)
  utils::download.file(paste0(url, ".sha256"), sums, quiet = TRUE)
  check_sha256(tmp, sums)
  file.copy(tmp, dest, overwrite = TRUE)
  Sys.chmod(dest, "755")
  message("pacwiz program installed: ", dest)
  invisible(dest)
}

# The SHA-256 of a file: tools::sha256sum (R 4.5 and later), else the
# system's own tool; NA when nothing here can compute it.
sha256_of <- function(f, which = Sys.which,
                      native = exists("sha256sum", asNamespace("tools"))) {
  if (native) {
    return(unname(get("sha256sum", asNamespace("tools"))(f)))
  }
  # a sum is hex: anything else (a broken wrapper's error, such as Strawberry
  # Perl's shasum.bat without perl on the PATH) means the next tool is tried
  hex <- function(x) {
    if (length(x) && isTRUE(grepl("^[0-9a-fA-F]+$", x))) x else NA_character_
  }
  # GNU tools put a backslash before the sum of a file whose name has one
  # (every Windows path)
  first <- function(x) {
    if (!length(x)) return(NA_character_)
    hex(sub("^\\\\", "", sub("[[:space:]].*$", "", trimws(x[1]))))
  }
  # each tool by the path found, so a stand-in can take its place in tests
  got <- NA_character_
  s <- which("sha256sum")
  if (nzchar(s)) got <- first(system2(s, shQuote(f), stdout = TRUE))
  s <- which("shasum")
  if (is.na(got) && nzchar(s)) {
    got <- first(system2(s, c("-a", "256", shQuote(f)), stdout = TRUE))
  }
  # Windows: certutil prints a heading, then the sum in spaced pairs
  s <- which("certutil")
  if (is.na(got) && nzchar(s)) {
    out <- system2(s, c("-hashfile", shQuote(f), "SHA256"), stdout = TRUE)
    got <- hex(gsub(" ", "", out[2], fixed = TRUE))
  }
  got
}
