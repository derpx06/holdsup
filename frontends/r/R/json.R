# Just enough JSON for the protocol.

# Numbers stay text, so that every range can read them exactly.
read_json <- function(line) {
  tokens <- regmatches(line, gregexpr('"(?:[^"\\\\]|\\\\.)*"|[\\[\\]{},:]|[^\\s\\[\\]{},:"]+', line, perl = TRUE))[[1]]
  at <- 0
  take <- function() tokens[at <<- at + 1]
  items <- function(end, item) {
    out <- list()
    while (tokens[at + 1] != end) {
      if (tokens[at + 1] == ",") take()
      out <- c(out, item())
    }
    take()
    out
  }
  value <- function() {
    t <- take()
    switch(substr(t, 1, 1),
      "{" = items("}", function() {
        name <- value()
        take()
        structure(list(value()), names = name)
      }),
      "[" = items("]", function() list(value())),
      '"' = unescape(substr(t, 2, nchar(t) - 1)),
      n = NULL, t = TRUE, f = FALSE, t
    )
  }
  value()
}

unescape <- function(s) {
  found <- gregexpr("\\\\(u[0-9a-fA-F]{4}|.)", s, perl = TRUE)
  regmatches(s, found) <- lapply(regmatches(s, found), function(all) vapply(all, function(e) {
    c <- substr(e, 2, 2)
    switch(c, u = intToUtf8(strtoi(substr(e, 3, 6), 16)), n = "\n", t = "\t", r = "\r", b = "\b", f = "\f", c)
  }, ""))
  s
}

# Any value. In R, a vector with one item is the item. What JSON can't hold is written as R shows it.
write_json <- function(v) {
  if (is.null(v)) return("null")
  if (is.environment(v)) v <- as.list(v, sorted = TRUE)
  if (is.factor(v)) v <- as.character(v)
  if (!is.list(v) && !is.atomic(v)) return(quoted(paste(deparse(v), collapse = " ")))
  if (length(v) == 1 && is.atomic(v) && is.null(names(v))) return(write_one(v[[1]]))
  each <- vapply(seq_along(v), function(i) write_json(v[[i]]), "")
  if (is.null(names(v))) return(paste0("[", paste(each, collapse = ","), "]"))
  paste0("{", paste(vapply(names(v), quoted, ""), each, sep = ":", collapse = ","), "}")
}

write_one <- function(v) {
  if (is.character(v) && !is.na(v)) return(quoted(v))
  if (is.logical(v) && !is.na(v)) return(if (v) "true" else "false")
  if (!is.numeric(v) || is.na(v) && !is.nan(v)) return(quoted(as.character(if (is.na(v)) "NA" else v)))
  if (is.nan(v)) return('"NaN"')
  if (is.infinite(v)) return(if (v > 0) '"Infinity"' else '"-Infinity"')
  if (v == 0 && 1 / v < 0) return('"-0"')
  for (digits in 15:17) {
    text <- sprintf("%.*g", digits, v)
    if (read_double(text) == v) break
  }
  text
}
