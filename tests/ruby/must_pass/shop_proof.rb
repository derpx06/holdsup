require "holdsup"
require_relative "shop"

contract method(:apply_discount),
  inputs: { price: int(0, 1_000_000), off: int(0, 1_000_000) },
  ensures: {
    "never negative" => ->(result) { result >= 0 },
    "never above the price" => ->(result, price:) { result <= price },
  }

contract method(:half),
  inputs: { x: number(-1000, 1000) },
  ensures: { "twice is the whole" => ->(result, x:) { result * 2 == x || x.abs < 1e-300 } }

contract method(:kind),
  inputs: { x: number },
  ensures: {
    "is a Float" => ->(_result, x:) { x.is_a?(Float) },
    "NaN" => ->(result, x:) { (result == "nan") == (x != x) },
    "infinities" => ->(result, x:) { (result == "infinite") == (x.abs == Float::INFINITY) },
    "minus zero" => ->(result, x:) { (result == "minus zero") == (x.to_s == "-0.0") },
  }

contract method(:following),
  inputs: { n: int },
  ensures: { "exact" => ->(result, n:) { result - 1 == n && result.is_a?(Integer) } }

contract method(:total),
  inputs: { xs: array(int(-100, 100), max: 6) },
  ensures: { "within bounds" => ->(result, xs:) { result.abs <= 100 * xs.length } }

contract method(:area),
  inputs: { box: record(width: int(0, 50), height: int(0, 50)) },
  ensures: { "zero only without a side" => ->(result, box:) { result.zero? == box.values.include?(0) } }

contract method(:greeting),
  inputs: { name: optional(one_of("Ann", "Bob")) },
  ensures: { "names the person" => ->(result, name:) { result.end_with?(name || "Hello") } }

contract method(:drain),
  inputs: { xs: array(int(0, 9), max: 5) },
  ensures: { "counts what it was given" => ->(result, xs:) { result == xs.length } }

contract method(:noisy),
  inputs: { n: int(0, 9) },
  ensures: { "still answers" => ->(result, n:) { result == n } }

contract method(:divide),
  inputs: { a: int(-100, 100), b: int(-5, 5) },
  may_fail: ->(b:) { b.zero? },
  ensures: { "rounds down" => ->(result, a:, b:) { (a - result * b).abs < b.abs } }

contract method(:swap),
  inputs: { pair: tuple(int(0, 9), bool) },
  ensures: { "swapped" => ->(result, pair:) { result == [pair[1], pair[0]] } }

contract method(:spend),
  inputs: { balance: int(0, 1000), amount: int(0, 1000) },
  requires: { "enough money" => ->(balance:, amount:) { amount <= balance } },
  ensures: { "never in debt" => ->(result) { result >= 0 } }

contract method(:echo),
  inputs: {
    v: record(n: int, x: number, flag: bool, kind: one_of(:card, :cash), xs: array(number, max: 3), pair: tuple(int, bool), note: optional(int)),
  },
  ensures: {
    "has the right types" => lambda do |result|
      result => { n: Integer, x: Float, flag: true | false, kind: :card | :cash, xs: [*], pair: [Integer, true | false], note: Integer | nil }
      result[:xs].all?(Float)
    end,
  }
