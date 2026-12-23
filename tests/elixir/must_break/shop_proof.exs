import Holdsup
Code.require_file("shop.ex", __DIR__)

contract &Shop.apply_discount/2,
  inputs: [price: int(0, 1_000_000), off: int(0, 1_000_000)],
  ensures: [
    "never negative": fn result -> result >= 0 end,
    "ok: never above the price": fn result, %{price: price} -> result <= price end
  ]

contract &Shop.average/1, inputs: [xs: list(int(0, 9), max: 4)]

contract &Shop.divide/2,
  inputs: [a: int(-100, 100), b: int(-5, 5)],
  may_fail: fn %{b: b} -> b == 1 end

# Where other languages give an infinity, Elixir raises an error.
contract &Shop.square/1, inputs: [x: number()]

contract &Shop.negate/1,
  inputs: [x: number(-1, 1)],
  ensures: ["no minus zero": fn result -> to_string(result) != "-0.0" end]

contract &Shop.through_float/1,
  inputs: [n: int()],
  ensures: [
    exact: fn result, %{n: n} -> result == n end,
    "ok: exact for small numbers": fn result, %{n: n} -> abs(n) > 2 ** 53 or result == n end
  ]

contract &Shop.largest/1,
  inputs: [xs: list(int(-9, 9), min: 1, max: 4)],
  ensures: ["is in the list": fn result, %{xs: xs} -> result in xs end]

contract &Shop.shipping/1,
  inputs: [order: record(%{total: int(0, 100), country: one_of([:nl, :de])})],
  ensures: ["free from 50": fn result, %{order: order} -> order.total < 50 or result == 0 end]

contract &Shop.tip/1,
  inputs: [given: optional(int(0, 20))],
  ensures: [
    "keeps what was given": fn result, %{given: given} -> given in [nil, result] end,
    "ok: 5 if nothing was given": fn result, %{given: given} -> given != nil or result == 5 end
  ]

contract &Shop.countdown/1, inputs: [n: int(0, 9)]

contract &Shop.noisy/1,
  inputs: [n: int(0, 9)],
  ensures: ["stays the same": fn result, %{n: n} -> result == n end]

contract &Shop.give_up/1, inputs: [n: int(0, 9)]

contract &Shop.following/1,
  inputs: [n: int(0, 9)],
  ensures: ["only true is true": fn result -> result end]
