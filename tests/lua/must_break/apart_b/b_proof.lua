local h = require "holdsup"
local b = require "b"

h.contract(b.postage, { inputs = { n = h.int(0, 100) }, ensures = { ["ok: never below n"] = function(result, i) return result >= i.n end, ["the same as n"] = function(result, i) return result == i.n end } })
