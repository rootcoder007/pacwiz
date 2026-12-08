# Related packages on CRAN (peers): install each into one benchmark library, then measure, per package,
# the time of library() in a fresh R process (median of 5) and the installed size of the
# package plus its recursive hard dependencies. Writes bench/out/peers.json.
#   Rscript bench/peers.R LIBDIR
a <- commandArgs(TRUE)
lib <- a[1]
dir.create(lib, showWarnings = FALSE, recursive = TRUE)
.libPaths(c(lib, .libPaths()[length(.libPaths())]))   # benchmark lib + base library only
rs <- file.path(R.home("bin"), "Rscript")
peers <- c("ellmer", "btw", "mcptools", "mcplite", "corteza", "saber", "gptr", "hal",
            "rairai", "aisdk", "LLMRagent", "mini007", "tidyllm", "agenticr", "rtemis.llm")
pkgs <- c("jsonlite", peers)   # jsonlite = the pacwiz R client's only dependency
repo <- Sys.getenv("BENCH_CRAN", "https://cloud.r-project.org")
t_inst <- system.time(
  install.packages(setdiff(pkgs, rownames(installed.packages(lib))), lib = lib, repos = repo,
                   Ncpus = max(1L, parallel::detectCores() - 1L), quiet = TRUE)
)[["elapsed"]]
install.packages("r", lib = lib, repos = NULL, type = "source", quiet = TRUE)   # pacwiz R client
db <- available.packages(repos = repo)
base <- rownames(installed.packages(priority = "base"))
size_mb <- function(p) {
  d <- unique(c(p, unlist(tools::package_dependencies(p, db = db,
    which = c("Depends", "Imports", "LinkingTo"), recursive = TRUE))))
  d <- intersect(setdiff(d, base), list.files(lib))
  f <- list.files(file.path(lib, d), recursive = TRUE, full.names = TRUE, all.files = TRUE)
  round(sum(file.size(f)) / 2^20, 1)
}
load_ms <- function(p) {
  env <- paste0("R_LIBS=", lib)
  x <- vapply(1:5, function(i) system.time(
    system2(rs, c("--vanilla", "-e", shQuote(sprintf("suppressMessages(library(%s))", p))),
            env = env, stdout = FALSE, stderr = FALSE))[["elapsed"]], 0)
  ok <- system2(rs, c("--vanilla", "-e", shQuote(sprintf("library(%s)", p))), env = env,
                stdout = FALSE, stderr = FALSE) == 0
  if (ok) round(median(x) * 1000) else NA
}
bare <- median(vapply(1:5, function(i) system.time(system2(rs, c("--vanilla", "-e", "1"),
  stdout = FALSE))[["elapsed"]], 0)) * 1000
m <- c("pacwiz", peers)
size_own <- function(p) if (!p %in% list.files(lib)) NA_real_ else if (p == "pacwiz") size_mb("jsonlite") + round(sum(file.size(list.files(file.path(lib, "pacwiz"), recursive = TRUE, full.names = TRUE))) / 2^20, 1) else size_mb(p)
tab <- data.frame(package = m, installed = m %in% list.files(lib),
                  load_ms = vapply(m, load_ms, 0),
                  size_mb = vapply(m, size_own, 0), row.names = NULL)
tab$load_over_bare_ms <- tab$load_ms - round(bare)
dir.create("bench/out", showWarnings = FALSE)
jsonlite::write_json(list(date = format(Sys.time(), "%Y-%m-%d %H:%M %Z"),
                          machine = paste(Sys.info()[["sysname"]], Sys.info()[["machine"]], R.version.string),
                          bare_rscript_ms = round(bare), install_all_s = round(t_inst), peers = tab),
                     "bench/out/peers.json", auto_unbox = TRUE, pretty = TRUE)
print(tab)
