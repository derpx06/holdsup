local h = require "holdsup"
local bank = require "spend"

h.contract(bank.spend, {
  inputs = { balance = h.int(0, 100), amount = h.int(0, 100) },
  requires = {
    ["enough money"] = function(i) return i.amount < i.balance end,
    ["not enough money"] = function(i) return i.amount > i.balance end,
  },
  ensures = { ["never in debt"] = function(result) return result >= 0 end },
})
