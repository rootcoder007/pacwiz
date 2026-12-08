core <- function() {
  p <- getOption("pacwiz.core", Sys.getenv("PACWIZ_CORE"))
  if (nzchar(p) && file.exists(p)) return(normalizePath(p))
  p <- Sys.which("pacwiz")
  if (nzchar(p)) return(unname(p))
  p <- file.path(tools::R_user_dir("pacwiz", "data"), "bin",
                 if (.Platform$OS.type == "windows") "pacwiz.exe" else "pacwiz")
  if (file.exists(p)) return(p)
  ""
}

core_path <- function() {
  p <- core()
  if (!nzchar(p)) {
    stop("the pacwiz program was not found. Run pacwiz::install_core(), put it on PATH, ",
         "or set options(pacwiz.core = \"/path/to/pacwiz\").", call. = FALSE)
  }
  p
}

home <- function() {
  h <- Sys.getenv("PACWIZ_HOME")
  if (nzchar(h)) h else tools::R_user_dir("pacwiz", "data")
}

call_core <- function(args, input = NULL) {
  out <- tempfile()
  err <- tempfile()
  on.exit(unlink(c(out, err)))
  keep <- Sys.getenv(c("PACWIZ_HOME", "PACWIZ_RSCRIPT"), unset = NA)
  on.exit(for (k in names(keep)) {
    if (is.na(keep[[k]])) Sys.unsetenv(k) else do.call(Sys.setenv, as.list(keep[k]))
  }, add = TRUE)
  Sys.setenv(PACWIZ_HOME = home(),
             PACWIZ_RSCRIPT = file.path(R.home("bin"), "Rscript"))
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
  structure(res, class = "pacwiz_que")
}

print.pacwiz_que <- function(x, ...) {
  cat(x$answer, "\n\n", sep = "")
  cat(sprintf("[%s | %d steps | %s tokens in, %s out | %.1f s | lab %s]\n",
              x$model, x$steps, x$tokens_in, x$tokens_out, x$secs, x$lab))
  invisible(x)
}

run <- function(code) {
  stopifnot(is.character(code))
  r <- call_core(c("run", "-q", "-"), input = code)
  structure(list(ok = r$status == 0L, output = r$stdout, messages = r$stderr),
            class = "pacwiz_run")
}

print.pacwiz_run <- function(x, ...) {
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

asset <- function() {
  s <- Sys.info()[["sysname"]]
  m <- tolower(Sys.info()[["machine"]])
  arch <- if (m %in% c("arm64", "aarch64")) "aarch64" else if (m %in% c("x86_64", "amd64", "x86-64")) "x86_64" else m
  os <- switch(s, Linux = "linux", Darwin = "macos", Windows = "windows", tolower(s))
  paste0("pacwiz-", os, "-", arch, if (os == "windows") ".exe" else "")
}

url_ok <- function(u) {
  r <- try(suppressWarnings(curlGetHeaders(u)), silent = TRUE)
  !inherits(r, "try-error") && any(attr(r, "status") %in% c(200L, 302L))
}

install_core <- function(version = "latest", ask = interactive()) {
  a <- asset()
  base <- "https://github.com/rootcoder007/pacwiz/releases"
  url <- if (identical(version, "latest")) paste0(base, "/latest/download/", a) else
    if (identical(version, "dev")) paste0(base, "/download/dev/", a) else
    paste0(base, "/download/v", sub("^v", "", version), "/", a)
  # no real release yet: the newest build of main (the dev pre-release)
  if (identical(version, "latest") && !url_ok(url)) url <- paste0(base, "/download/dev/", a)
  dir <- file.path(tools::R_user_dir("pacwiz", "data"), "bin")
  dest <- file.path(dir, if (grepl("windows", a)) "pacwiz.exe" else "pacwiz")
  if (ask && !isTRUE(utils::askYesNo(sprintf("Download the pacwiz program from\n  %s\nto\n  %s ?", url, dest)))) {
    return(invisible(FALSE))
  }
  if (!ask && !interactive() && !isTRUE(getOption("pacwiz.allow_download"))) {
    stop("not downloading without asking: call install_core(ask = TRUE), or set options(pacwiz.allow_download = TRUE)", call. = FALSE)
  }
  dir.create(dir, recursive = TRUE, showWarnings = FALSE)
  tmp <- tempfile()
  on.exit(unlink(c(tmp, paste0(tmp, ".sha256"))))
  utils::download.file(url, tmp, mode = "wb", quiet = TRUE)
  utils::download.file(paste0(url, ".sha256"), paste0(tmp, ".sha256"), quiet = TRUE)
  want <- strsplit(readLines(paste0(tmp, ".sha256"), warn = FALSE)[1], "[[:space:]]+")[[1]][1]
  if (exists("sha256sum", asNamespace("tools"))) {
    got <- unname(tools::sha256sum(tmp))
    if (!identical(tolower(got), tolower(want))) stop("checksum mismatch: download refused", call. = FALSE)
  }
  file.copy(tmp, dest, overwrite = TRUE)
  Sys.chmod(dest, "755")
  message("pacwiz program installed: ", dest)
  invisible(dest)
}
