# Checks the proof files in these files and folders, or in the whole package. It stops, and says what is wrong with every rule that doesn't
# pass. So a test only has to call it, for example with testthat:
#
#   # tests/testthat/test-contracts.R
#   test_that("contracts", { expect_true(length(holdsup::check_contracts("contracts")) > 0) })
#
# It returns the rules, for a test of its own for each:
#
#   for (rule in holdsup::check_contracts("contracts")) test_that(rule$id, { expect(rule$ok, rule$message) })
#
# A test that passes is no proof. holdsup can only run R code on many inputs, which it calls TESTED. `accept` says which verdicts
# besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
#
# It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the folder that has DESCRIPTION,
# although testthat runs the tests in `tests/testthat`. Without one, they start where the tests run. testthat remembers no results.
check_contracts <- function(paths = character(), accept = "TESTED") {
  bin <- Sys.getenv("HOLDSUP_BIN")
  if (.Platform$OS.type == "windows") bin <- windows_engine(bin, Sys.getenv("PATH"))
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
    # A condition, since `stop` cuts long text.
    stop(simpleError(paste(vapply(report$errors, function(e) paste0(e$file, ":", e$line, ": ", e$message), ""), collapse = "\n")))
  }
  if (!is.null(report$left_out) && !identical(report$left_out, "0")) {
    stop("holdsup left out ", report$left_out, " proof files, so this would pass without them", call. = FALSE)
  }
  if (!length(report$results)) stop("holdsup found no contracts", call. = FALSE)
  rules <- lapply(report$results, function(r) list(id = r$id, ok = isTRUE(r$ok), message = r$message))
  # What holdsup says about files that it didn't check.
  if (nzchar(text(err))) warning(text(err), call. = FALSE)
  # Here and not when somebody looks at the result, because nobody has to.
  wrong <- Filter(function(r) !r$ok, rules)
  if (length(wrong)) stop(simpleError(paste(vapply(wrong, function(r) paste0(r$id, ": ", r$message), ""), collapse = "\n")))
  rules
}

# The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path.
windows_engine <- function(set, path) {
  if (grepl("\\.(cmd|bat)[. ]*$", set, ignore.case = TRUE)) stop("HOLDSUP_BIN has to be holdsup.exe itself, not a script", call. = FALSE)
  name <- if (set == "") "holdsup" else set
  folders <- strsplit(path, ";", fixed = TRUE)[[1]]
  folders <- if (grepl("[/\\\\:]", name)) "" else sprintf("%s/", folders[grepl("^([A-Za-z]:)?[/\\\\]", folders)])
  files <- as.vector(outer(c("", ".exe"), sprintf("%s%s", folders, name), function(end, file) paste0(file, end)))
  files <- files[grepl("\\.exe$", files, ignore.case = TRUE) & file.exists(files) & !dir.exists(files)]
  if (!length(files)) stop("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.", call. = FALSE)
  normalizePath(files[1])
}
