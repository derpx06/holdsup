require "holdsup"
require_relative "shop"

contract method(:apply_discount),
  inputs: { price: int(0, 1_000_000), off: int(0, 1_000_000) },
  ensures: {
    "never negative" => ->(result) { result >= 0 },
    "ok: never above the price" => ->(result, price:) { result <= price },
  }

contract method(:average), inputs: { xs: array(int(0, 9), max: 4) }

contract method(:divide),
  inputs: { a: int(-100, 100), b: int(-5, 5) },
  may_fail: ->(b:) { b == 1 }

contract method(:clamp),
  inputs: { x: number },
  ensures: {
    "from 0 to 1" => ->(result) { result >= 0 && result <= 1 },
    "ok: from 0 to 1 for numbers" => ->(result, x:) { x.nan? || result.between?(0, 1) },
  }

contract method(:negate),
  inputs: { x: number(-1, 1) },
  ensures: { "no minus zero" => ->(result) { result.to_s != "-0.0" } }

contract method(:through_float),
  inputs: { n: int },
  ensures: {
    "exact" => ->(result, n:) { result == n },
    "ok: exact for small numbers" => ->(result, n:) { n.abs > 2**53 || result == n },
  }

contract method(:largest),
  inputs: { xs: array(int(-9, 9), min: 1, max: 4) },
  ensures: { "is in the list" => ->(result, xs:) { xs.include?(result) } }

contract method(:shipping),
  inputs: { order: record(total: int(0, 100), country: one_of("NL", "DE")) },
  ensures: { "free from 50" => ->(result, order:) { order[:total] < 50 || result.zero? } }

contract method(:tip),
  inputs: { given: optional(int(0, 20)) },
  ensures: {
    "keeps what was given" => ->(result, given:) { given.nil? || result == given },
    "ok: 5 if nothing was given" => ->(result, given:) { !given.nil? || result == 5 },
  }

contract method(:with_total),
  inputs: { xs: array(int(0, 9), max: 3) },
  ensures: {
    "same length" => ->(result, xs:) { result.length == xs.length },
    "ok: one longer" => ->(result, xs:) { result.length == xs.length + 1 },
  }

contract method(:countdown), inputs: { n: int(0, 9) }

contract method(:noisy),
  inputs: { n: int(0, 9) },
  ensures: { "stays the same" => ->(result, n:) { result == n } }

contract method(:following),
  inputs: { n: int(0, 9) },
  ensures: { "only true is true" => ->(result) { result } }
