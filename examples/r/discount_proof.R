library(holdsup)
source("discount.R")

contract(apply_discount,
  inputs = list(price = int(0, 1000000), off = int(0, 1000000)),
  ensures = list(
    "never negative" = function(result) result >= 0,
    "never above the price" = function(result, price) result <= price
  ))

contract(apply_discount_fixed,
  inputs = list(price = int(0, 1000000), off = int(0, 1000000)),
  ensures = list(
    "never negative" = function(result) result >= 0,
    "never above the price" = function(result, price) result <= price
  ))
