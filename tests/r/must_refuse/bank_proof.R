library(holdsup)
source("bank.R")

contract(spend,
  inputs = list(balance = int(0, 100), amount = int(0, 100)),
  requires = list(
    "enough money" = function(balance, amount) amount < balance,
    "not enough money" = function(balance, amount) amount > balance
  ),
  ensures = list("never in debt" = function(result) result >= 0))
