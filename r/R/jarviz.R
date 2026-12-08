core <- function() {
  p <- getOption("jarviz.core", Sys.getenv("JARVIZ_CORE"))
  if (nzchar(p) && file.exists(p)) return(normalizePath(p))
  p <- Sys.which("jarviz")
  if (nzchar(p)) return(unname(p))
  p <- file.path(tools::R_user_dir("jarviz", "data"), "bin",
                 if (.Platform$OS.type == "windows") "jarviz.exe" else "jarviz")
  if (file.exists(p)) return(p)
  ""
}

core_path <- function() {
  p <- core()
  if (!nzchar(p)) {
    stop("the jarviz core program was not found. Put it on PATH, or set ",
         "options(jarviz.core = \"/path/to/jarviz\").", call. = FALSE)
  }
  p
}

home <- function() {
  h <- Sys.getenv("JARVIZ_HOME")
  if (nzchar(h)) h else tools::R_user_dir("jarviz", "data")
}

call_core <- function(args, input = NULL) {
  out <- tempfile()
  err <- tempfile()
  on.exit(unlink(c(out, err)))
  keep <- Sys.getenv(c("JARVIZ_HOME", "JARVIZ_RSCRIPT"), unset = NA)
  on.exit(for (k in names(keep)) {
    if (is.na(keep[[k]])) Sys.unsetenv(k) else do.call(Sys.setenv, as.list(keep[k]))
  }, add = TRUE)
  Sys.setenv(JARVIZ_HOME = home(),
             JARVIZ_RSCRIPT = file.path(R.home("bin"), "Rscript"))
  inf <- NULL
  if (!is.null(input)) {
    inf <- tempfile()
    on.exit(unlink(inf), add = TRUE)
    writeLines(input, inf, useBytes = TRUE)
  }
  st <- system2(core_path(), shQuote(args), stdout = out, stderr = err,
                stdin = if (is.null(inf)) "" else inf)
  list(status = st,
       stdout = paste(readLines(out, warn = FALSE, encoding = "UTF-8"), collapse = "\n"),
       stderr = paste(readLines(err, warn = FALSE, encoding = "UTF-8"), collapse = "\n"))
}

que <- function(question, model = NULL, install = FALSE, steps = 25L) {
  stopifnot(is.character(question), length(question) == 1L, nzchar(question))
  args <- c("que", "--json", "-q", "--steps", as.character(as.integer(steps)))
  if (!is.null(model)) args <- c(args, "-m", model)
  if (isTRUE(install)) args <- c(args, "--allow-install")
  r <- call_core(c(args, question))
  if (r$status != 0L) stop(r$stderr, call. = FALSE)
  res <- jsonlite::fromJSON(r$stdout)
  structure(res, class = "jarviz_que")
}

print.jarviz_que <- function(x, ...) {
  cat(x$answer, "\n\n", sep = "")
  cat(sprintf("[%s | %d steps | %s tokens in, %s out | %.1f s | lab %s]\n",
              x$model, x$steps, x$tokens_in, x$tokens_out, x$secs, x$lab))
  invisible(x)
}

run <- function(code) {
  stopifnot(is.character(code))
  r <- call_core(c("run", "-q", "-"), input = code)
  structure(list(ok = r$status == 0L, output = r$stdout, messages = r$stderr),
            class = "jarviz_run")
}

print.jarviz_run <- function(x, ...) {
  if (nzchar(x$output)) cat(x$output, "\n", sep = "")
  if (nzchar(x$messages)) message(x$messages)
  invisible(x)
}

labs <- function() {
  d <- file.path(home(), "labs")
  ids <- sort(list.files(d))
  q <- vapply(ids, function(i) {
    f <- file.path(d, i, "que.json")
    if (file.exists(f)) jsonlite::fromJSON(f)$question else NA_character_
  }, "")
  data.frame(lab = ids, question = unname(q), stringsAsFactors = FALSE)
}

replay <- function(lab) {
  stopifnot(is.character(lab), length(lab) == 1L)
  r <- call_core(c("replay", lab))
  if (r$status == 2L) stop(r$stderr, call. = FALSE)
  cat(r$stdout, "\n", sep = "")
  invisible(r$status == 0L)
}
