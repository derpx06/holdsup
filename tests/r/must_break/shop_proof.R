library(holdsup)
source("shop.R")

basket <- record(items = list_of(int(0, 9), max = 3), .make = function(items) list2env(list(items = items)))

contract(apply_discount,
  inputs = list(price = int(0, 1000000), off = int(0, 1000000)),
  ensures = list(
    "never negative" = function(result) result >= 0,
    "ok: never above the price" = function(result, price) result <= price
  ))

contract(first, inputs = list(xs = list_of(int(0, 9), max = 4)))

contract(divide,
  inputs = list(a = int(-100, 100), b = int(-5, 5)),
  may_fail = function(b) b == 1)

contract(clamp,
  inputs = list(x = number()),
  ensures = list(
    "from 0 to 1" = function(result) result >= 0 && result <= 1,
    "ok: from 0 to 1 for numbers" = function(result, x) is.nan(x) || (result >= 0 && result <= 1)
  ))

contract(negate,
  inputs = list(x = number(-1, 1)),
  ensures = list("no minus zero" = function(result) sprintf("%g", result) != "-0"))

contract(add_big,
  inputs = list(n = int(0, 2^53)),
  ensures = list("exact" = function(result, n) result - 2^53 == n))

contract(add_one,
  inputs = list(n = int(0L, .Machine$integer.max)),
  ensures = list("grows" = function(result, n) result > n))

contract(largest,
  inputs = list(xs = list_of(int(-9, 9), min = 1, max = 4)),
  ensures = list("is in the list" = function(result, xs) result %in% xs))

contract(shipping,
  inputs = list(order = record(total = int(0, 100), country = one_of("NL", "DE"))),
  ensures = list("free from 50" = function(result, order) order$total < 50 || result == 0))

contract(tip,
  inputs = list(given = optional(int(0, 20))),
  ensures = list(
    "keeps what was given" = function(result, given) is.null(given) || result == given,
    "ok: 5 if nothing was given" = function(result, given) !is.null(given) || result == 5
  ))

contract(with_total,
  inputs = list(basket = basket),
  ensures = list(
    "same length" = function(result, basket) length(result) == length(basket$items),
    "ok: one longer" = function(result, basket) length(result) == length(basket$items) + 1
  ))

contract(countdown, inputs = list(n = int(0, 9)))

contract(deep, inputs = list(n = int(0, 3)))

contract(noisy,
  inputs = list(n = int(0, 9)),
  ensures = list(
    "stays the same" = function(result, n) result == n,
    "only TRUE is true" = function(result) result
  ))
