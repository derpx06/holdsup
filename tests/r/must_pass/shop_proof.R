library(holdsup)
source("shop.R")

contract(apply_discount,
  inputs = list(price = int(0, 1000000), off = int(0, 1000000)),
  ensures = list(
    "never negative" = function(result) result >= 0,
    "never above the price" = function(result, price) result <= price
  ))

contract(half,
  inputs = list(x = number(-1000, 1000)),
  ensures = list("twice is the whole" = function(result, x) result * 2 == x || abs(x) < 1e-300))

contract(kind,
  inputs = list(x = number()),
  ensures = list(
    "NaN" = function(result, x) (result == "nan") == is.na(x),
    "infinities" = function(result, x) (result == "infinite") == (abs(x) %in% Inf),
    "minus zero" = function(result, x) (result == "minus zero") == (sprintf("%g", x) == "-0")
  ))

contract(following,
  inputs = list(n = int(-2^53, 2^53 - 1)),
  ensures = list("exact" = function(result, n) result - 1 == n && is.double(n)))

contract(total,
  inputs = list(xs = list_of(int(-100L, 100L), max = 6)),
  ensures = list(
    "within bounds" = function(result, xs) abs(result) <= 100 * length(xs),
    "gets integers" = function(result, xs) is.integer(xs) && is.integer(result)
  ))

contract(area,
  inputs = list(box = record(width = int(0, 50), height = int(0, 50))),
  ensures = list("zero only without a side" = function(result, box) (result == 0) == (box$width == 0 || box$height == 0)))

contract(greeting,
  inputs = list(name = optional(one_of("Ann", "Bob"))),
  ensures = list("names the person" = function(result, name) endsWith(result, if (is.null(name)) "Hello" else name)))

contract(drain,
  inputs = list(basket = record(items = list_of(int(0, 9), max = 5), .make = function(items) list2env(list(items = items)))),
  ensures = list("counts what it was given" = function(result, basket) result == length(basket$items)))

contract(noisy,
  inputs = list(n = int(0, 9)),
  ensures = list("still answers" = function(result, n) result == n))

contract(divide,
  inputs = list(a = int(-100, 100), b = int(-5, 5)),
  may_fail = function(b) b == 0,
  ensures = list("rounds down" = function(result, a, b) result * b + a %% b == a))

contract(swap,
  inputs = list(pair = tuple(int(0, 9), bool())),
  ensures = list("swapped" = function(result, pair) identical(result, list(pair[[2]], pair[[1]]))))

contract(spend,
  inputs = list(balance = int(0, 1000), amount = int(0, 1000)),
  requires = list("enough money" = function(balance, amount) amount <= balance),
  ensures = list("never in debt" = function(result) result >= 0))

contract(echo,
  inputs = list(v = record(
    n = int(), big = int(-2^53, 2^53), small = int(0L, 255L), x = number(), flag = bool(), kind = one_of("card", "cash"),
    xs = list_of(number(), max = 3), pair = tuple(int(), bool()), note = optional(int())
  )),
  ensures = list("has the right types" = function(v) is.integer(v$small) && is.double(v$x) && is.logical(v$flag) && "note" %in% names(v)))
