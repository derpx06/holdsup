require "holdsup"
require_relative "spend"

contract method(:spend),
  inputs: { balance: int(0, 100), amount: int(0, 100) },
  requires: {
    "enough money" => ->(balance:, amount:) { amount < balance },
    "not enough money" => ->(balance:, amount:) { amount > balance },
  },
  ensures: { "never in debt" => ->(result) { result >= 0 } }
