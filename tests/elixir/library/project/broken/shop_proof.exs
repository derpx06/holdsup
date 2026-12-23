import Holdsup

contract &Broken.Shop.discounted/2,
  inputs: [price: int(0, 1_000_000), off: int(0, 1_000_000)],
  ensures: [
    "never negative": fn result -> result >= 0 end,
    "never above the price": fn result, %{price: price} -> result <= price end
  ]
