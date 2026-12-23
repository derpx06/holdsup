import Holdsup
Code.require_file("shop.ex", __DIR__)

contract &Shop.apply_discount/2,
  inputs: [price: int(0, 1_000_000), off: int(0, 1_000_000)],
  ensures: [
    "never negative": fn result -> result >= 0 end,
    "never above the price": fn result, %{price: price} -> result <= price end
  ]

contract &Shop.half/1,
  inputs: [x: number(-1000, 1000)],
  ensures: ["twice is the whole": fn result, %{x: x} -> result * 2 == x or abs(x) < 1.0e-300 end]

contract &Shop.kind/1,
  inputs: [x: number()],
  ensures: [
    "is a float": fn _, %{x: x} -> is_float(x) end,
    "minus zero": fn result, %{x: x} -> (result == :minus_zero) == (to_string(x) == "-0.0") end
  ]

contract &Shop.following/1,
  inputs: [n: int()],
  ensures: [exact: fn result, %{n: n} -> result - 1 === n end]

contract &Shop.total/1,
  inputs: [xs: list(int(-100, 100), max: 6)],
  ensures: ["within bounds": fn result, %{xs: xs} -> abs(result) <= 100 * length(xs) end]

contract &Shop.area/1,
  inputs: [box: record(struct(Box, width: int(0, 50), height: int(0, 50)))],
  ensures: [
    "zero only without a side": fn result, %{box: box} -> (result == 0) == (0 in [box.width, box.height]) end,
    "keeps the other fields": fn _, %{box: box} -> is_struct(box, Box) and box.unit == "cm" end
  ]

contract &Shop.greeting/1,
  inputs: [name: optional(one_of(["Ann", "Bob"]))],
  ensures: ["names the person": fn result, %{name: name} -> String.ends_with?(result, name || "Hello") end]

contract &Shop.noisy/1,
  inputs: [n: int(0, 9)],
  ensures: ["still answers": fn result, %{n: n} -> result == n end]

contract &Shop.divide/2,
  inputs: [a: int(-100, 100), b: int(-5, 5)],
  may_fail: fn %{b: b} -> b == 0 end,
  ensures: ["rounds towards zero": fn result, %{a: a, b: b} -> result * b + rem(a, b) == a end]

contract &Shop.swap/1,
  inputs: [pair: tuple({int(0, 9), boolean()})],
  ensures: [swapped: fn {b, a}, %{pair: pair} -> {a, b} == pair end]

contract &Shop.spend/2,
  inputs: [balance: int(0, 1000), amount: int(0, 1000)],
  requires: ["enough money": fn i -> i.amount <= i.balance end],
  ensures: ["never in debt": fn result -> result >= 0 end]

contract &Shop.echo/1,
  inputs: [
    v:
      record(%{
        n: int(),
        x: number(),
        flag: boolean(),
        kind: one_of([:card, :cash]),
        xs: list(number(), max: 3),
        pair: tuple({int(), boolean()}),
        note: optional(int())
      })
  ],
  ensures: [
    "has the right types": fn v ->
      is_integer(v.n) and is_float(v.x) and is_boolean(v.flag) and is_atom(v.kind) and Enum.all?(v.xs, &is_float/1) and
        is_integer(elem(v.pair, 0)) and is_boolean(elem(v.pair, 1)) and (v.note == nil or is_integer(v.note))
    end
  ]
