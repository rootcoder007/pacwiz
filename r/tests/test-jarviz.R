library(jarviz)

if (!nzchar(jarviz:::core())) {
  if (identical(Sys.getenv("JARVIZ_REQUIRE_CORE"), "1")) stop("JARVIZ_REQUIRE_CORE=1 but the jarviz program was not found")
  message("jarviz core not found: skipping tests that need it")
  stopifnot(inherits(try(que("x"), silent = TRUE), "try-error"))
} else {
  Sys.setenv(JARVIZ_HOME = file.path(tempdir(), "jz"))

  r <- run("x <- 6 * 7\nprint(x)")
  stopifnot(r$ok, grepl("[1] 42", r$output, fixed = TRUE))

  e <- run("stop('boom')")
  stopifnot(!e$ok, grepl("boom", e$messages))

  # scripted model: one run call, then the answer
  mock <- file.path(tempdir(), "mock.json")
  writeLines('[{"calls":[{"name":"run","args":{"code":"cat(median(mtcars$mpg))"}}]},{"text":"19.2"}]', mock)
  Sys.setenv(JARVIZ_MOCK = mock)
  a <- que("median mpg?", model = "mock")
  stopifnot(inherits(a, "jarviz_que"), a$answer == "19.2", a$steps == 2L)

  l <- labs()
  stopifnot(nrow(l) == 3L, "median mpg?" %in% l$question)
  stopifnot(isTRUE(replay(a$lab)))
}
