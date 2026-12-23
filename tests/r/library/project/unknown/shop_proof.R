library(holdsup)

# No input is allowed, so nothing can be tried.
contract(abs,
  inputs = list(x = int(0, 100)),
  requires = list(small = function(x) x < 50, large = function(x) x > 50),
  ensures = list("never negative" = function(result) result >= 0))
