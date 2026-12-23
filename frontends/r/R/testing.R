# Checks the proof files in these files and folders, or in the whole package. With testthat, each rule becomes a test of its own:
#
#   # tests/testthat/test-contracts.R
#   for (rule in holdsup::check_contracts("contracts")) test_that(rule$id, { expect(rule$ok, rule$message) })
#
# A test that passes is no proof. holdsup can only run R code on many inputs, which it calls TESTED. `accept` says which verdicts
# besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
#
# It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the folder that has DESCRIPTION,
# although testthat runs the tests in `tests/testthat`. Without one, they start where the tests run. testthat remembers no results.
check_contracts <- function(paths = character(), accept = "TESTED") {
  bin <- Sys.getenv("HOLDSUP_BIN")
  if (bin == "") bin <- "holdsup"
  # In front of the closing quote, Windows takes a backslash for an escape.
  if (.Platform$OS.type == "windows") paths <- gsub("\\", "/", paths, fixed = TRUE)
  arguments <- c("check", "--json", "--language", "r", rbind(rep("--accept", length(accept)), accept), sub("^-", "./-", paths))

  here <- normalizePath(getwd())
  root <- here
  while (!file.exists(file.path(root, "DESCRIPTION")) && root != dirname(root)) root <- dirname(root)
  if (file.exists(file.path(root, "DESCRIPTION"))) {
    setwd(root)
    on.exit(setwd(here))
  }
  out <- tempfile()
  err <- tempfile()
  on.exit(unlink(c(out, err)), add = TRUE)
  # The code gets its packages from where these tests get theirs, also if a tool such as renv chose the place.
  libraries <- Sys.getenv("R_LIBS", NA)
  on.exit(if (is.na(libraries)) Sys.unsetenv("R_LIBS") else Sys.setenv(R_LIBS = libraries), add = TRUE)
  Sys.setenv(R_LIBS = paste(.libPaths(), collapse = .Platform$path.sep))
  # R itself can only start programs through a shell, so everything is quoted for it.
  code <- system2(bin, shQuote(arguments), stdout = out, stderr = err)
  if (code %in% c(126, 127)) stop("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.", call. = FALSE)

  text <- function(file) paste(readLines(file, encoding = "UTF-8", warn = FALSE), collapse = "\n")
  report <- tryCatch(read_json(text(out)), error = function(e) NULL)
  if (!is.list(report)) stop("holdsup stopped without a result: ", text(err), call. = FALSE)
  if (!identical(report$schema, "1")) stop("this version of holdsup prints results that this package can't read", call. = FALSE)
  if (length(report$errors)) {
    stop(paste(vapply(report$errors, function(e) paste0(e$file, ":", e$line, ": ", e$message), ""), collapse = "\n"), call. = FALSE)
  }
  if (!length(report$results)) stop("holdsup found no contracts", call. = FALSE)
  lapply(report$results, function(r) list(id = r$id, ok = isTRUE(r$ok), message = r$message))
}
