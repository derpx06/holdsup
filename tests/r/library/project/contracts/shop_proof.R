library(holdsup)
source("../R/shop.R")

contract(discounted,
  inputs = list(price = int(0, 1000000), off = int(0, 1000000)),
  ensures = list(
    "never negative" = function(result) result >= 0,
    "never above the price" = function(result, price) result <= price
  ))
