# Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
#
# The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.

here <- dirname(sub("^--file=", "", grep("^--file=", commandArgs(), value = TRUE)[1]))
root <- commandArgs(TRUE)[1]
files <- commandArgs(TRUE)[-1]

runner <- new.env()
sys.source(file.path(here, "R", "json.R"), runner)
# With this name, `library(holdsup)` is content, whether the package is installed or not.
holdsup <- attach(NULL, name = "package:holdsup")
sys.source(file.path(here, "R", "holdsup.R"), holdsup)

local(envir = runner, {
  contracts <- list()

  load <- function(file) {
    folder <- sub("/?$", "/", root) # `/` and `C:/` already end with one
    path <- if (startsWith(file, folder)) substring(file, nchar(folder) + 1) else file
    # Each file has its own variables, also for what it sources, so that two proofs can use the same names.
    env <- new.env(parent = globalenv())
    env$source <- function(file, local = env, ...) base::source(file, local = local, ...)
    setwd(dirname(file))
    on.exit(setwd(root))
    code <- parse(file, keep.source = TRUE)
    lines <- vapply(attr(code, "srcref"), function(r) r[[1]], 1L)
    for (i in seq_along(code)) {
      holdsup$declared$contracts <- list()
      withCallingHandlers(eval(code[[i]], env), error = function(e) at <<- sprintf("%s:%d: ", path, lines[[i]]))
      for (c in holdsup$declared$contracts) {
        base <- paste0(path, "#", c$name)
        id <- base
        n <- 1
        while (id %in% names(contracts)) id <- paste0(base, ".", n <- n + 1)
        contracts[[id]] <<- c(c, list(path = path, line = lines[[i]]))
      }
    }
  }

  # The source of a rule, to show to people.
  text <- function(rule) quoted(gsub("\\s+", " ", paste(deparse(body(rule)), collapse = " ")))

  array <- function(xs) paste0("[", paste(xs, collapse = ","), "]")

  describe <- function() {
    rules <- function(rs) array(vapply(names(rs), function(n) sprintf('{"name":%s,"text":%s}', quoted(n), text(rs[[n]])), ""))
    all <- vapply(names(contracts), function(id) {
      c <- contracts[[id]]
      inputs <- array(vapply(names(c$inputs), function(n) sprintf("[%s,%s]", quoted(n), c$inputs[[n]]$vir), ""))
      sprintf(
        '{"id":%s,"label":%s,"file":%s,"line":%d,"inputs":%s,"requires":%s,"ensures":%s,"may_fail":%s}',
        quoted(id), quoted(c$name), quoted(c$path), c$line, inputs, rules(c$requires), rules(c$ensures),
        if (is.null(c$may_fail)) "null" else text(c$may_fail)
      )
    }, "")
    sprintf('{"protocol":1,"language":"r","contracts":%s}', array(all))
  }

  call <- function(c, json) {
    # Fresh values each time, so that code which changes its inputs can't affect the rules.
    fresh <- function() sapply(names(c$inputs), function(n) c$inputs[[n]]$decode(json[[n]]), simplify = FALSE)
    holds <- function(rule, result = list()) {
      wanted <- names(formals(rule))
      if (length(result)) wanted <- wanted[-1]
      isTRUE(tryCatch(do.call(rule, c(result, fresh()[wanted]), quote = TRUE), error = function(e) FALSE))
    }
    # First of all, and not where a failure counts as one of the code: an input that can't be made is an error.
    inputs <- fresh()
    if (!all(vapply(c$requires, holds, NA))) return('{"allowed":false}')
    threw <- NULL
    result <- tryCatch(do.call(c$f, inputs, quote = TRUE), error = function(e) {
      threw <<- paste0(class(e)[1], ": ", conditionMessage(e))
      NULL
    })
    if (!is.null(threw)) {
      allowed <- !is.null(c$may_fail) && holds(c$may_fail)
      return(sprintf('{"allowed":true,"threw":%s,"may_fail":%s}', quoted(threw), write_json(allowed)))
    }
    returned <- write_json(result)
    rules <- vapply(names(c$ensures), function(n) paste0(quoted(n), ":", write_json(holds(c$ensures[[n]], list(result)))), "")
    sprintf('{"allowed":true,"returned":%s,"rules":{%s}}', returned, paste(rules, collapse = ","))
  }

  answer <- function(line) {
    request <- read_json(line)
    if (request$op == "describe") return(describe())
    if (request$op != "call") stop("unknown request ", request$op)
    if (is.null(contracts[[request$contract]])) stop("no contract ", request$contract)
    call(contracts[[request$contract]], request$inputs)
  }

  at <- ""
  broken <- tryCatch({
    for (file in files) load(file)
    NULL
  }, error = function(e) paste0(at, conditionMessage(e)))
  # `raw`: otherwise R opens it twice on Windows, first to see if it's compressed, and a pipe is over after that.
  input <- file(Sys.getenv("HOLDSUP_REQUESTS"), "r", raw = TRUE)
  output <- file(Sys.getenv("HOLDSUP_REPLIES"), "w", raw = TRUE)
  while (length(line <- readLines(input, 1, encoding = "UTF-8"))) {
    reply <- tryCatch(if (is.null(broken)) answer(line) else stop(broken), error = function(e) {
      sprintf('{"error":%s}', quoted(conditionMessage(e)))
    })
    writeLines(reply, output, useBytes = TRUE)
    flush(output)
  }
})
