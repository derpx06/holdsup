require "holdsup"
require_relative "discount"

contract method(:apply_discount),
  inputs: { price: int(0, 1_000_000), off: int(0, 1_000_000) },
  ensures: {
    "never negative" => ->(result) { result >= 0 },
    "never above the price" => ->(result, price:) { result <= price },
  }

contract method(:apply_discount_fixed),
  inputs: { price: int(0, 1_000_000), off: int(0, 1_000_000) },
  ensures: {
    "never negative" => ->(result) { result >= 0 },
    "never above the price" => ->(result, price:) { result <= price },
  }
