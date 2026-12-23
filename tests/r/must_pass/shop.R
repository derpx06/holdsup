apply_discount <- function(price, off) max(0, price - off)

half <- function(x) x / 2

kind <- function(x) {
  if (is.nan(x)) "nan"
  else if (is.infinite(x)) "infinite"
  else if (x == 0 && 1 / x < 0) "minus zero"
  else "finite"
}

following <- function(n) n + 1

total <- function(xs) sum(xs)

area <- function(box) box$width * box$height

greeting <- function(name) if (is.null(name)) "Hello" else paste0("Hello, ", name)

# Empties the basket that it was given. Only environments can be changed.
drain <- function(basket) {
  n <- length(basket$items)
  basket$items <- NULL
  n
}

noisy <- function(n) {
  print("to standard output")
  cat("{}\n")
  system("echo from a child process")
  if (length(readLines(file("stdin"))) == 0) n else -1
}

divide <- function(a, b) {
  if (b == 0) stop("can't divide by zero")
  a %/% b
}

swap <- function(pair) list(pair[[2]], pair[[1]])

spend <- function(balance, amount) balance - amount

# A list, because a vector with one item would be written as the item.
echo <- function(v) {
  v["xs"] <- list(as.list(v$xs))
  v
}
