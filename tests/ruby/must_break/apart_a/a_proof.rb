require "holdsup"
require_relative "a"

contract method(:apart_total), inputs: { n: int(0, 100) }, ensures: { "never below n" => ->(result, n:) { result >= n } }
