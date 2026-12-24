# What `*_proof.R` files use after `library(holdsup)`: `contract`, and the ranges for its inputs.
#
# A range is a list of `vir`, its form in docs/VIR.md written as JSON, `decode`, which makes a value from its JSON (where
# numbers are text), and `vector`, an empty vector of the type that many values are kept in.
domain <- function(vir, decode, vector = list()) list(vir = vir, decode = decode, vector = vector)

# The contracts that were declared, in order.
declared <- new.env()
declared$contracts <- list()

# Whole numbers from `min` to `max`. They are integers if both ends are (`int(0L, 9L)`), and doubles otherwise.
int <- function(min = -.Machine$integer.max, max = .Machine$integer.max) {
  ends <- c(min, max)
  if (!is.numeric(ends) || length(ends) != 2 || anyNA(ends) || any(ends != trunc(ends) | abs(ends) > 2^53)) {
    stop("`int` needs whole numbers from -2^53 to 2^53, which R can hold exactly")
  }
  as <- if (is.integer(min) && is.integer(max)) as.integer else as.numeric
  domain(sprintf('{"int_range":["%.0f","%.0f"]}', min, max), as, as(NULL))
}

# Every finite double from `min` to `max`. Without ends: every double, including NaN and infinities.
number <- function(min = NULL, max = NULL) {
  if (is.null(min) && is.null(max)) return(domain('{"f64_any":true}', read_double, numeric()))
  bits <- function(x) paste(format(writeBin(as.numeric(x), raw(), endian = "big")), collapse = "")
  domain(sprintf('{"f64_range":["0x%s","0x%s"]}', bits(min), bits(max)), read_double, numeric())
}

# The double that is nearest to the text. `as.numeric` can be off by hundreds of steps where R has no long doubles, as on Macs with Apple's
# processors, and no other function of R says more digits than it knows on every system. So this calculates with whole numbers of any size, as
# vectors with 24 bits in each item, the lowest first.
read_double <- function(text) {
  s <- strsplit(sub("^-", "", text), "e", fixed = TRUE)[[1]]
  digits <- sub("^0+", "", sub(".", "", s[1], fixed = TRUE))
  if (digits == "" || !grepl("^[0-9.]+$", s[1])) return(as.numeric(text))
  carry <- function(v) {
    while (any(v >= 2^24)) v <- c(v %% 2^24, 0) + c(0, v %/% 2^24)
    v
  }
  twos <- function(v, n) c(numeric(n %/% 24), carry(v * 2^(n %% 24)))
  fives <- function(v, n) {
    for (i in seq_len(n %/% 10)) v <- carry(v * 5^10)
    carry(v * 5^(n %% 10))
  }
  # The text is top / bottom * 2^power.
  power <- (if (length(s) > 1) as.integer(s[2]) else 0) - nchar(sub("^[^.]*[.]?", "", s[1]))
  top <- 0
  for (d in strsplit(digits, "")[[1]]) top <- carry(top * 10 + c(as.numeric(d), numeric(length(top) - 1)))
  top <- fives(top, max(power, 0))
  bottom <- fives(1, max(-power, 0))
  # Whether the text is more (1) or less (-1) than (n + half / 2) * 2^k, or the same (0).
  against <- function(n, half = 0) {
    a <- twos(top, max(power - k + 1, 0))
    b <- c(bottom * (n %% 2^24 * 2 + half), 0, 0) + c(0, bottom * (n %/% 2^24 %% 2^24 * 2), 0) + c(0, 0, bottom * (n %/% 2^48 * 2))
    b <- twos(carry(b), max(k - 1 - power, 0))
    size <- max(length(a), length(b))
    differ <- c(a, numeric(size - length(a))) - c(b, numeric(size - length(b)))
    c(0, sign(differ[differ != 0]))[1 + sum(differ != 0)]
  }
  # Good enough to begin with: the highest items, as a double and a power of two.
  highest <- function(v) {
    n <- max(which(v > 0))
    c(sum(v[n - 0:min(3, n - 1)] * 2^(-24 * 0:min(3, n - 1))), 24 * (n - 1) + 0)
  }
  a <- highest(top)
  b <- highest(bottom)
  about <- a[1] / b[1]
  power2 <- a[2] - b[2] + power
  k <- max(floor(log2(about)) + power2 - 52, -1074)
  if (k > -1074 && against(2^52) < 0) k <- k - 1 else if (against(2^53) >= 0) k <- k + 1
  n <- round(about * 2^(power2 - k))
  # At the middle between two, the even one counts.
  while ((far <- against(n, 1)) > 0 || far == 0 && n %% 2 == 1) n <- n + 1
  while (n > 0 && ((far <- against(n - 1, 1)) < 0 || far == 0 && n %% 2 == 1)) n <- n - 1
  (if (startsWith(text, "-")) -n else n) * 2^k
}

bool <- function() domain('{"bool_any":true}', identity, logical())

# One of these strings.
one_of <- function(...) {
  names <- vapply(c(...), function(s) sprintf('[%s,{"unit_any":true}]', quoted(s)), "")
  domain(sprintf('{"union_of":[%s]}', paste(names, collapse = ",")), identity, character())
}

# Vectors with a length from `min` to `max`, or lists if the items are not single values.
list_of <- function(item, max, min = 0) {
  decode <- function(json) c(item$vector, if (is.list(item$vector)) lapply(json, item$decode) else unlist(lapply(json, item$decode)))
  domain(sprintf('{"array_of":%s,"min":%.0f,"max":%.0f}', item$vir, min, max), decode)
}

fields <- function(names, items) {
  each <- sprintf("[%s,%s]", vapply(names, quoted, ""), vapply(items, function(d) d$vir, ""))
  sprintf('{"record_of":[%s]}', paste(each, collapse = ","))
}

# A list with exactly these items.
tuple <- function(...) {
  items <- list(...)
  domain(fields(as.character(seq_along(items) - 1), items), function(json) Map(function(d, j) d$decode(j), items, json))
}

# A list with these fields. `.make` turns them into something else: `.make = function(items) new_basket(items)`.
record <- function(..., .make = NULL) {
  items <- list(...)
  domain(fields(names(items), items), function(json) {
    values <- sapply(names(items), function(n) items[[n]]$decode(json[[n]]), simplify = FALSE)
    if (is.null(.make)) values else do.call(.make, values)
  })
}

# A value or NULL.
optional <- function(item) domain(sprintf('{"option_of":%s}', item$vir), function(json) if (!is.null(json)) item$decode(json))

# States what `f` must do for every input in the ranges.
#
# - `inputs`: a range for each argument, by name: `list(price = int(0, 100), off = int(0, 100))`
# - `ensures`: rules by name: `list("never negative" = function(result) result >= 0)`. After the result, a rule can take inputs:
#   `function(result, price) result <= price`.
# - `requires`: rules about the inputs that callers promise
# - `may_fail`: a function of inputs, whether `f` may stop with an error
#
# A rule holds if it returns TRUE.
contract <- function(f, inputs, ensures = list(), requires = list(), may_fail = NULL, name = paste(deparse(substitute(f)), collapse = " ")) {
  taken <- function(rule, skip) setdiff(utils::tail(names(formals(rule)), if (skip) -1 else Inf), names(inputs))
  unknown <- c(
    setdiff(names(inputs), if ("..." %in% names(formals(args(f)))) names(inputs) else names(formals(args(f)))),
    unlist(lapply(ensures, taken, TRUE)), unlist(lapply(c(requires, may_fail), taken, FALSE))
  )
  if (length(unknown)) stop("the contract for `", name, "` uses inputs that don't exist: ", paste(unique(unknown), collapse = ", "))
  if (any(c(names(ensures), "x") == "") || length(ensures) != length(names(ensures)) || length(requires) != length(names(requires))) {
    stop("every rule of `", name, "` needs a name")
  }
  if (startsWith(name, "function")) name <- "function"
  new <- list(name = name, f = f, inputs = inputs, ensures = ensures, requires = requires, may_fail = may_fail)
  declared$contracts <- c(declared$contracts, list(new))
  invisible()
}

quoted <- function(s) {
  s <- gsub('(["\\\\])', "\\\\\\1", enc2utf8(s))
  for (c in regmatches(s, gregexpr("[\001-\037]", s))[[1]]) s <- gsub(c, sprintf("\\u%04x", utf8ToInt(c)), s, fixed = TRUE)
  paste0('"', s, '"')
}
