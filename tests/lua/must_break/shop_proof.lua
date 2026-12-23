local h = require "holdsup"
local shop = require "shop"

h.contract(shop.apply_discount, {
  inputs = { price = h.int(0, 1000000), off = h.int(0, 1000000) },
  ensures = {
    ["never negative"] = function(result) return result >= 0 end,
    ["ok: never above the price"] = function(result, i) return result <= i.price end,
  },
})

h.contract(shop.first_doubled, { inputs = { xs = h.list(h.int(0, 9), { max = 4 }) } })

h.contract(shop.divide, {
  inputs = { a = h.int(-100, 100), b = h.int(-5, 5) },
  may_fail = function(i) return i.b == 1 end,
})

h.contract(shop.clamp, {
  inputs = { x = h.number() },
  ensures = {
    ["from 0 to 1"] = function(result) return result >= 0 and result <= 1 end,
    ["ok: from 0 to 1 for numbers"] = function(result, i) return i.x ~= i.x or (result >= 0 and result <= 1) end,
  },
})

h.contract(shop.negate, {
  inputs = { x = h.number(-1, 1) },
  ensures = { ["no minus zero"] = function(result) return ("%g"):format(result) ~= "-0" end },
})

h.contract(shop.through_float, {
  inputs = { n = h.int() },
  ensures = {
    exact = function(result, i) return result == i.n end,
    ["ok: exact for small numbers"] = function(result, i) return math.abs(i.n) > 2 ^ 51 or result == i.n end,
  },
})

h.contract(shop.largest, {
  inputs = { xs = h.list(h.int(-9, 9), { min = 1, max = 4 }) },
  ensures = {
    ["is in the list"] = function(result, i)
      for _, x in ipairs(i.xs) do
        if x == result then return true end
      end
      return false
    end,
  },
})

h.contract(shop.shipping, {
  inputs = { order = h.record { total = h.int(0, 100), country = h.one_of("NL", "DE") } },
  ensures = { ["free from 50"] = function(result, i) return i.order.total < 50 or result == 0 end },
})

h.contract(shop.tip, {
  inputs = { given = h.optional(h.int(0, 20)) },
  ensures = {
    ["keeps what was given"] = function(result, i) return i.given == nil or result == i.given end,
    ["ok: 5 if nothing was given"] = function(result, i) return i.given ~= nil or result == 5 end,
  },
})

h.contract(shop.with_total, {
  inputs = { xs = h.list(h.int(0, 9), { max = 3 }) },
  ensures = {
    ["same length"] = function(result, i) return #result == #i.xs end,
    ["ok: one longer"] = function(result, i) return #result == #i.xs + 1 end,
  },
})

h.contract(shop.countdown, { inputs = { n = h.int(0, 9) } })

h.contract(shop.noisy, {
  inputs = { n = h.int(0, 9) },
  ensures = { ["stays the same"] = function(result, i) return result == i.n end },
})

h.contract(shop.following, {
  inputs = { n = h.int(0, 9) },
  ensures = { ["only true is true"] = function(result) return result end },
})
