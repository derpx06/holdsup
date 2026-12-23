import Holdsup

contract &Discount.apply_discount/2,
  inputs: [price: int(0, 1_000_000), off: int(0, 1_000_000)],
  ensures: [
    "never negative": fn result -> result >= 0 end,
    "never above the price": fn result, %{price: price} -> result <= price end
  ]

contract &Discount.apply_discount_fixed/2,
  inputs: [price: int(0, 1_000_000), off: int(0, 1_000_000)],
  ensures: [
    "never negative": fn result -> result >= 0 end,
    "never above the price": fn result, %{price: price} -> result <= price end
  ]
