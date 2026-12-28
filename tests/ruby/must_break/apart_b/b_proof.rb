require "holdsup"
require_relative "b"

contract method(:apart_postage), inputs: { n: int(0, 100) }, ensures: { "ok: never below n" => ->(result, n:) { result >= n }, "the same as n" => ->(result, n:) { result == n } }
