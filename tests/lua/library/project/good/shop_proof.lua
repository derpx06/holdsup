local h = require "holdsup"
local shop = require "shop"

h.contract(shop.discounted, {
  inputs = { price = h.int(0, 1000000), off = h.int(0, 1000000) },
  ensures = {
    ["never negative"] = function(result) return result >= 0 end,
    ["never above the price"] = function(result, i) return result <= i.price end,
  },
})
