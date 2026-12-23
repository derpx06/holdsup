require "holdsup"
require_relative "shop"

contract method(:discounted),
  inputs: { price: int(0, 1_000_000), off: int(0, 1_000_000) },
  ensures: {
    "never negative" => ->(result) { result >= 0 },
    "never above the price" => ->(result, price:) { result <= price },
  }
