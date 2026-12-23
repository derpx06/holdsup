local h = require "holdsup"
local shop = require "shop"

h.contract(shop.apply_discount, {
  inputs = { price = h.int(0, 1000000), off = h.int(0, 1000000) },
  ensures = {
    ["never negative"] = function(result) return result >= 0 end,
    ["never above the price"] = function(result, i) return result <= i.price end,
  },
})

h.contract(shop.half, {
  inputs = { x = h.number(-1000, 1000) },
  ensures = { ["twice is the whole"] = function(result, i) return result * 2 == i.x or math.abs(i.x) < 1e-300 end },
})

h.contract(shop.kind, {
  inputs = { x = h.number() },
  ensures = {
    ["is a float"] = function(_, i) return not math.type or math.type(i.x) == "float" end,
    ["NaN"] = function(result, i) return (result == "nan") == (i.x ~= i.x) end,
    ["infinities"] = function(result, i) return (result == "infinite") == (math.abs(i.x) == math.huge) end,
    ["minus zero"] = function(result, i) return (result == "minus zero") == (("%g"):format(i.x) == "-0") end,
  },
})

h.contract(shop.following, {
  inputs = { n = h.int(nil, 2 ^ 53 - 1) },
  ensures = { exact = function(result, i) return result - 1 == i.n end },
})

h.contract(shop.total, {
  inputs = { xs = h.list(h.int(-100, 100), { max = 6 }) },
  ensures = { ["within bounds"] = function(result, i) return math.abs(result) <= 100 * #i.xs end },
})

h.contract(shop.area, {
  inputs = { box = h.record { width = h.int(0, 50), height = h.int(0, 50) } },
  ensures = {
    ["zero only without a side"] = function(result, i) return (result == 0) == (i.box.width == 0 or i.box.height == 0) end,
  },
})

h.contract(shop.greeting, {
  inputs = { name = h.optional(h.one_of("Ann", "Bob")) },
  ensures = { ["names the person"] = function(result, i) return result:sub(-#(i.name or "Hello")) == (i.name or "Hello") end },
})

h.contract(shop.drain, {
  inputs = { xs = h.list(h.int(0, 9), { max = 5 }) },
  ensures = { ["counts what it was given"] = function(result, i) return result == #i.xs end },
})

h.contract(shop.noisy, {
  inputs = { n = h.int(0, 9) },
  ensures = { ["still answers"] = function(result, i) return result == i.n end },
})

h.contract(shop.divide, {
  inputs = { a = h.int(-100, 100), b = h.int(-5, 5) },
  may_fail = function(i) return i.b == 0 end,
  ensures = { ["rounds down"] = function(result, i) return math.abs(i.a - result * i.b) < math.abs(i.b) end },
})

h.contract(shop.swap, {
  inputs = { pair = h.tuple(h.int(0, 9), h.boolean()) },
  ensures = { swapped = function(result, i) return result[1] == i.pair[2] and result[2] == i.pair[1] end },
})

h.contract(shop.spend, {
  inputs = { balance = h.int(0, 1000), amount = h.int(0, 1000) },
  requires = { ["enough money"] = function(i) return i.amount <= i.balance end },
  ensures = { ["never in debt"] = function(result) return result >= 0 end },
})

local function is(kind, x)
  if math.type then return math.type(x) == kind end
  return type(x) == "number"
end

h.contract(shop.echo, {
  inputs = {
    v = h.record {
      n = h.int(), x = h.number(), flag = h.boolean(), kind = h.one_of("card", "cash"),
      xs = h.list(h.number(), { max = 3 }), pair = h.tuple(h.int(), h.boolean()), note = h.optional(h.int()),
    },
  },
  ensures = {
    ["has the right types"] = function(v)
      for _, x in ipairs(v.xs) do
        if not is("float", x) then return false end
      end
      return is("integer", v.n) and is("float", v.x) and type(v.flag) == "boolean" and is("integer", v.pair[1])
        and type(v.pair[2]) == "boolean" and (v.note == nil or is("integer", v.note))
    end,
  },
})
