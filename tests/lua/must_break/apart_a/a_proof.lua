local h = require "holdsup"
local a = require "a"

h.contract(a.total, { inputs = { n = h.int(0, 100) }, ensures = { ["never below n"] = function(result, i) return result >= i.n end } })
