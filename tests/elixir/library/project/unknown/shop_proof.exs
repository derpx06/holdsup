import Holdsup

# No input is allowed, so nothing can be tried.
contract &abs/1,
  inputs: [price: int(0, 100)],
  requires: [small: fn %{price: p} -> p < 50 end, large: fn %{price: p} -> p > 50 end],
  ensures: ["never negative": fn result -> result >= 0 end]
