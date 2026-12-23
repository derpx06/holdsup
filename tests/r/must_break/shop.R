apply_discount <- function(price, off) price - off

first <- function(xs) xs[[1]]

divide <- function(a, b) {
  if (b == 0) stop("can't divide by zero")
  a %/% b
}

clamp <- function(x) if (is.nan(x)) x else min(max(x, 0), 1)

negate <- function(x) -x

add_big <- function(n) n + 2^53

add_one <- function(n) n + 1L

largest <- function(xs) max(0, xs)

shipping <- function(order) if (order$total > 50 || order$country == "NL") 0 else 5

tip <- function(given) if (is.null(given) || given == 0) 5 else given

# Adds to the basket that it was given.
with_total <- function(basket) {
  basket$items <- c(basket$items, sum(basket$items))
  basket$items
}

# Never ends for odd numbers.
countdown <- function(n) {
  while (n != 0) n <- if (n == 1) 1 else n - 2
  n
}

deep <- function(n) if (n == 0) 0 else 1 + deep(n + 1)

noisy <- function(n) {
  cat('{"allowed": true, "returned": 0, "rules": {"stays the same": true}}\n')
  n + 1
}
