# Lua

**holdsup can only test Lua, not prove it.** It runs each function on many inputs, and the answer is `TESTED`. Say that in reports.
The names of proof files end with `_proof.lua`.

```lua
-- price_proof.lua
local h = require "holdsup"
local price = require "price"

h.contract(price.apply_discount, {
  inputs = { price = h.int(0, 1000000), off = h.int(0, 100) }, -- the names of the parameters
  requires = { ["it fits"] = function(i) return i.off <= i.price end }, -- what callers promise
  ensures = {
    ["never negative"] = function(result) return result >= 0 end,
    ["never above the price"] = function(result, i) return result <= i.price end, -- the result, then all inputs
  },
})
```

Ranges: `int`, `number`, `boolean`, `one_of`, `list(h.int(0, 9), { max = 8 })`, `record { width = h.int(0, 5) }`, `optional`.

```lua
-- spec/contracts_spec.lua, for busted. Plain `lua spec/contracts_spec.lua` works too
require("holdsup.testing").check_contracts({ "src" })
```
