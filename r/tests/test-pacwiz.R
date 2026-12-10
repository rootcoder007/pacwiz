library(pacwiz)

ns <- asNamespace("pacwiz")

# Parts that need neither the program nor a network.
stopifnot(
  ns$asset("Linux", "x86_64") == "pacwiz-linux-x86_64",
  ns$asset("Darwin", "arm64") == "pacwiz-macos-aarch64",
  ns$asset("Windows", "AMD64") == "pacwiz-windows-x86_64.exe",
  ns$asset("FreeBSD", "riscv64") == "pacwiz-freebsd-riscv64",
  grepl("/download/v0.1.0/pacwiz-linux-x86_64$",
        ns$core_url("v0.1.0", "pacwiz-linux-x86_64")),
  grepl("/download/dev/a$", ns$core_url("dev", "a")),
  grepl("/latest/download/a$",
        ns$core_url("latest", "a", found = function(u) TRUE)),
  grepl("/download/dev/a$",
        ns$core_url("latest", "a", found = function(u) FALSE)),
  !ns$url_ok("file:///nonexistent/pacwiz")
)

old <- Sys.getenv("PACWIZ_HOME", unset = NA)
Sys.unsetenv("PACWIZ_HOME")
stopifnot(identical(ns$home(), tools::R_user_dir("pacwiz", "data")))
Sys.setenv(PACWIZ_HOME = file.path(tempdir(), "jz"))
stopifnot(identical(ns$home(), file.path(tempdir(), "jz")))

# checksums: computed one way or another, compared case-blind, a mismatch
# refused, and nothing to compute with refused
f <- tempfile()
writeLines("abc", f)
sum1 <- ns$sha256_of(f)
sums <- tempfile()
writeLines(paste(toupper(sum1), " pacwiz"), sums)
stopifnot(
  identical(nchar(sum1), 64L),
  isTRUE(ns$check_sha256(f, sums))
)
writeLines(strrep("0", 64), sums)
# a mismatch is refused, and so is a file nothing here can sum; the system
# tools R before 4.5 falls back on give the same sum
stopifnot(
  inherits(try(ns$check_sha256(f, sums), silent = TRUE), "try-error"),
  inherits(try(ns$check_sha256(f, sums, got = NA), silent = TRUE),
           "try-error"),
  is.na(ns$sha256_of(f, which = function(x) "", native = FALSE)),
  ns$exe("pacwiz", windows = TRUE) == "pacwiz.exe"
)
# a system tool gives the same sum, or none when it is broken, never a wrong one
same_or_none <- function(x) is.na(x) || identical(x, sum1)
if (nzchar(Sys.which("sha256sum"))) {
  stopifnot(same_or_none(ns$sha256_of(f, native = FALSE)))
}
if (.Platform$OS.type == "unix") {
  certutil <- file.path(tempdir(), "certutil")
  writeLines(c("#!/bin/sh", "echo SHA256 hash of x:", "echo 'ab 01 cd'",
               "echo CertUtil: done"), certutil)
  Sys.chmod(certutil, "755")
  only <- function(x) if (x == "certutil") certutil else ""
  stopifnot(identical(ns$sha256_of(f, only, native = FALSE), "ab01cd"))
  # GNU sha256sum on a Windows path: a backslash before the sum
  gnu <- file.path(tempdir(), "sha256sum")
  # printf: dash's echo would read \\a as a bell
  writeLines(c("#!/bin/sh", "printf '%s\\n' '\\ab01  C:\\x'"), gnu)
  Sys.chmod(gnu, "755")
  only <- function(x) if (x == "sha256sum") gnu else ""
  stopifnot(identical(ns$sha256_of(f, only, native = FALSE), "ab01"))
  # a tool that prints an error, not a sum, gives no sum, and the next is
  # tried (Strawberry Perl's shasum.bat without perl)
  bad <- file.path(tempdir(), "shasum")
  writeLines(c("#!/bin/sh", "echo \"Can't find perl on PATH\""), bad)
  Sys.chmod(bad, "755")
  two <- function(x) switch(x, shasum = bad, certutil = certutil, "")
  stopifnot(identical(ns$sha256_of(f, two, native = FALSE), "ab01cd"))
  # and a tool that prints nothing gives no sum
  writeLines("#!/bin/sh", gnu)
  stopifnot(is.na(ns$sha256_of(f, only, native = FALSE)))
}
if (nzchar(Sys.which("shasum"))) {
  only <- function(x) if (x == "shasum") Sys.which(x) else ""
  stopifnot(same_or_none(ns$sha256_of(f, only, native = FALSE)))
}

# never downloads without asking, unless allowed
op <- options(pacwiz.allow_download = NULL, askYesNo = NULL,
             pacwiz.releases = NULL)
stopifnot(
  inherits(try(ns$may_download("u", "d", ask = FALSE), silent = TRUE),
           "try-error"),
  inherits(try(install_core("0.0.0", ask = FALSE), silent = TRUE),
           "try-error")
)
options(pacwiz.allow_download = TRUE)
stopifnot(isTRUE(ns$may_download("u", "d", ask = FALSE)))
options(askYesNo = function(...) FALSE)
stopifnot(isFALSE(ns$may_download("u", "d", ask = TRUE)),
          isFALSE(install_core("1.2.3", ask = TRUE)))

# a whole install, from a mirror on disk into a data folder of the test's own
mirror <- file.path(tempdir(), "mirror")
got <- file.path(mirror, "download", "v1.2.3", ns$asset())
dir.create(dirname(got), recursive = TRUE)
writeLines("#!/bin/sh", got)
writeLines(paste(ns$sha256_of(got), ns$asset()), paste0(got, ".sha256"))
olddata <- Sys.getenv("R_USER_DATA_DIR", unset = NA)
Sys.setenv(R_USER_DATA_DIR = file.path(tempdir(), "data"))
options(pacwiz.releases = paste0("file://", normalizePath(mirror, "/")))
# no "latest" release on the mirror: the dev build is taken
stopifnot(grepl("/download/dev/x$", ns$core_url("latest", "x")))
dest <- suppressMessages(install_core("1.2.3", ask = FALSE))
stopifnot(startsWith(dest, file.path(tempdir(), "data")),
          identical(readLines(dest), "#!/bin/sh"))
opc <- options(pacwiz.core = "")
if (!nzchar(Sys.which("pacwiz"))) stopifnot(identical(ns$core(), dest))
options(opc)
writeLines(strrep("0", 64), paste0(got, ".sha256"))
stopifnot(inherits(try(install_core("1.2.3", ask = FALSE), silent = TRUE),
                   "try-error"))
if (is.na(olddata)) {
  Sys.unsetenv("R_USER_DATA_DIR")
} else {
  Sys.setenv(R_USER_DATA_DIR = olddata)
}
options(op)

opc <- options(pacwiz.core = file.path(tempdir(), "no-such-pacwiz"))
nocore <- !nzchar(Sys.which("pacwiz")) &&
  !file.exists(file.path(ns$bin_dir(), ns$exe("pacwiz")))
if (nocore) {
  stopifnot(inherits(try(ns$core_path(), silent = TRUE), "try-error"))
}
options(opc)

# a program found on PATH
fake <- file.path(tempdir(), "fakebin")
dir.create(fake)
file.create(file.path(fake, ns$exe("pacwiz")))
Sys.chmod(file.path(fake, ns$exe("pacwiz")), "755")
opc <- options(pacwiz.core = "")
path <- Sys.getenv("PATH")
Sys.setenv(PATH = paste(fake, path, sep = .Platform$path.sep))
stopifnot(identical(normalizePath(ns$core()),
                    normalizePath(file.path(fake, ns$exe("pacwiz")))))
Sys.setenv(PATH = path)
options(opc)

# never one in the current folder or a relative PATH entry (relative to the
# folder the tests run in, where one is put)
rel <- "rel-bin"
dir.create(rel)
file.create(file.path(c(".", rel), ns$exe("pacwiz")))
Sys.chmod(file.path(c(".", rel), ns$exe("pacwiz")), "755")
Sys.setenv(PATH = paste("", ".", rel, sep = .Platform$path.sep))
stopifnot(identical(ns$on_path("pacwiz"), ""))
Sys.setenv(PATH = paste(".", rel, fake, sep = .Platform$path.sep))
stopifnot(identical(normalizePath(ns$on_path("pacwiz")),
                    normalizePath(file.path(fake, ns$exe("pacwiz")))))
Sys.setenv(PATH = path)
unlink(c(rel, ns$exe("pacwiz")), recursive = TRUE)
# Windows rules: .exe only, a drive or a UNC (//) entry; a relative one never
# (shown with a // entry, which is a plain folder on Unix)
if (.Platform$OS.type == "unix") {
win <- file.path(tempdir(), "win")
dir.create(win)
file.create(file.path(win, c("pacwiz.cmd", "pacwiz.exe")))
Sys.setenv(PATH = paste("win", paste0("/", win), sep = .Platform$path.sep))
stopifnot(identical(ns$on_path("pacwiz", windows = TRUE),
                    file.path(paste0("/", win), "pacwiz.exe")))
Sys.setenv(PATH = path)
}

# The client's side of each call, against a stand-in for the program (a
# shell script, so not on Windows): arguments, input, output, exit codes.
if (.Platform$OS.type == "unix") {
  stand_in <- file.path(tempdir(), "stand-in")
  writeLines(c(
    "#!/bin/sh",
    "for a; do last=$a; done",
    "case $1 in",
    "  run) cat ;;",
    "  aye) [ \"$last\" = fail ] && { echo no model >&2; exit 1; }",
    "       printf '{\"answer\":\"ok\",\"model\":\"m\",\"lab\":\"L\",' ",
    "       printf '\"steps\":1,\"tokens_in\":1,' ",
    "       printf '\"tokens_out\":1,\"secs\":0.1}' ;;",
    "  replay) [ \"$2\" = gone ] && { echo no such lab >&2; exit 2; }",
    "          echo same ;;",
    "esac"
  ), stand_in)
  Sys.chmod(stand_in, "755")
  opc <- options(pacwiz.core = stand_in)
  labdir <- file.path(ns$home(), "labs", "L")
  dir.create(labdir, recursive = TRUE)
  writeLines('{"question": "q?"}', file.path(labdir, "que.json"))
  r <- run(c("a <- 1", "a"))
  a <- aye("q?", model = "m", install = TRUE)
  stopifnot(
    r$ok, identical(r$output, "a <- 1\na"),
    a$answer == "ok", a$lab == "L",
    "q?" %in% labs()$question,
    inherits(try(aye("fail"), silent = TRUE), "try-error"),
    isTRUE(replay("L")),
    inherits(try(replay("gone"), silent = TRUE), "try-error")
  )
  print(a)
  print(r)
  suppressMessages(print(structure(list(ok = FALSE, output = "",
                                        messages = "m"),
                                   class = "pacwiz_run")))
  unlink(labdir, recursive = TRUE)
  options(opc)
}

if (nzchar(ns$core())) {
  r <- run("x <- 6 * 7\nprint(x)")
  e <- run("stop('boom')")
  stopifnot(r$ok, grepl("[1] 42", r$output, fixed = TRUE),
            !e$ok, grepl("boom", e$messages, fixed = TRUE))
  print(r)
  print(e)

  # scripted model: one run call, then the answer
  mock <- file.path(tempdir(), "mock.json")
  writeLines(paste0('[{"calls":[{"name":"run","args":{"code":',
                    '"cat(median(mtcars$mpg))"}}]},{"text":"19.2"}]'), mock)
  Sys.setenv(PACWIZ_MOCK = mock)
  a <- aye("median mpg?", model = "mock", install = TRUE)
  print(a)
  l <- labs()
  stopifnot(inherits(a, "pacwiz_aye"), a$answer == "19.2", a$steps == 2L,
            nrow(l) == 3L, "median mpg?" %in% l$question,
            isTRUE(replay(a$lab)))
} else {
  if (identical(Sys.getenv("PACWIZ_REQUIRE_CORE"), "1")) {
    stop("PACWIZ_REQUIRE_CORE=1 but the pacwiz program was not found")
  }
  message("pacwiz core not found: skipping tests that need it")
  stopifnot(inherits(try(aye("x"), silent = TRUE), "try-error"))
}

if (is.na(old)) Sys.unsetenv("PACWIZ_HOME") else Sys.setenv(PACWIZ_HOME = old)
