-- The library that `*_proof.lua` files load. It has `contract`, and the ranges for its inputs.
-- Lua 5.1 to 5.5 and LuaJIT.

local M = { contracts = {} }

local NUMBERS = { NaN = 0 / 0, Infinity = math.huge, ["-Infinity"] = -math.huge, ["-0"] = tonumber("-0.0") }

-- A range has `vir`, its form in docs/VIR.md, and `decode`, which makes a Lua value from its JSON.
local function domain(vir, decode)
  return { vir = vir, decode = decode }
end

-- The 64 bits of a double, in hexadecimal.
local function bits(x)
  if string.pack then
    return "0x" .. (string.pack(">d", x):gsub(".", function(c) return ("%02x"):format(c:byte()) end))
  end
  local fraction, exponent = math.frexp(math.abs(x))
  local mantissa = 0
  if x == 0 then
    exponent = 0
  elseif exponent < -1021 then
    exponent, mantissa = 0, fraction * 2 ^ (exponent + 1074)
  else
    exponent, mantissa = exponent + 1022, (fraction * 2 - 1) * 2 ^ 52
  end
  local sign = (x < 0 or 1 / x < 0) and 2 ^ 31 or 0
  return ("0x%08x%08x"):format(sign + exponent * 2 ^ 20 + math.floor(mantissa / 2 ^ 32), mantissa % 2 ^ 32)
end

-- Every integer, or those from `min` to `max`. Before Lua 5.3 there are only doubles, so an open end is at 2^53.
function M.int(min, max)
  min, max = min or math.mininteger or -2 ^ 53, max or math.maxinteger or 2 ^ 53
  return domain({ int_range = { ("%d"):format(min), ("%d"):format(max) } }, tonumber)
end

-- Every float, including NaN and infinities. With bounds: every finite float between them.
function M.number(min, max)
  assert((min == nil) == (max == nil), "`number` takes two bounds or none")
  local vir = min and { f64_range = { bits(min), bits(max) } } or { f64_any = true }
  return domain(vir, function(j) return NUMBERS[j] or j + 0.0 end)
end

function M.boolean()
  return domain({ bool_any = true }, function(j) return j end)
end

-- One of these strings.
function M.one_of(...)
  local names = {}
  for i, v in ipairs({ ... }) do names[i] = { v, { unit_any = true } } end
  return domain({ union_of = names }, function(j) return j end)
end

-- Lists with a length from `size.min` (0 if left out) to `size.max`.
function M.list(item, size)
  assert(not item.vir.option_of, "a Lua list can't hold nil, so its items can't be optional")
  return domain({ array_of = item.vir, min = size.min or 0, max = size.max }, function(j)
    local out = {}
    for i, x in ipairs(j) do out[i] = item.decode(x) end
    return out
  end)
end

-- A list with exactly these items.
function M.tuple(...)
  local items, fields = { ... }, {}
  for i, d in ipairs(items) do fields[i] = { tostring(i - 1), d.vir } end
  return domain({ record_of = fields }, function(j)
    local out = {}
    for i, d in ipairs(items) do out[i] = d.decode(j[i]) end
    return out
  end)
end

-- A table with these fields.
function M.record(fields)
  local vir = {}
  for n, d in pairs(fields) do vir[#vir + 1] = { n, d.vir } end
  table.sort(vir, function(a, b) return a[1] < b[1] end)
  return domain({ record_of = vir }, function(j)
    local out = {}
    for n, d in pairs(fields) do out[n] = d.decode(j[n]) end
    return out
  end)
end

-- A value or nil.
function M.optional(item)
  return domain({ option_of = item.vir }, function(j)
    if j == nil then return nil end
    return item.decode(j)
  end)
end

-- The source of a function: from its first line to its last, or to the end of the file.
function M.source(f)
  local at = debug.getinfo(f, "S")
  local file = at.source:sub(1, 1) == "@" and io.open(at.source:sub(2))
  if not file then return "" end
  local lines, n = {}, 0
  for line in file:lines() do
    n = n + 1
    if n >= at.linedefined and n <= at.lastlinedefined then lines[#lines + 1] = line end
  end
  file:close()
  return table.concat(lines, "\n")
end

local PARTS = { inputs = true, args = true, requires = true, ensures = true, may_fail = true, name = true }

-- States what `fn` must do for every input in the ranges.
--   inputs    a range for every parameter, by name
--   ensures   rules by name. Each is a function of the result and the inputs, and must return true
--   requires  rules by name that callers promise. Each is a function of the inputs
--   may_fail  a function of the inputs that says whether `fn` may raise an error
--   name      what to call `fn`, if its source doesn't say it
--   args      the names of the parameters in order. Only needed for Lua 5.1 and for functions written in C
-- Only the first value that `fn` returns is checked.
function M.contract(fn, spec)
  for k in pairs(spec) do
    if not PARTS[k] then error("`" .. tostring(k) .. "` is not part of a contract", 2) end
  end
  local first = M.source(fn):match("[^\n]*") or ""
  local names = {}
  for n in first:gmatch("function%s+[%w_.:]-([%w_]+)%s*%(") do names[#names + 1] = n end
  for n in first:gmatch("([%w_]+)%s*=%s*function") do names[#names + 1] = n end
  if #names > 1 and not spec.name then
    error("several functions start on the same line as this one (`" .. table.concat(names, "`, `") .. "`), so its name isn't known. Give it with `name`", 2)
  end
  local label = spec.name or names[1] or "function"
  local args = spec.args
  if not args then
    args = {}
    for i = 1, debug.getinfo(fn, "u").nparams or 0 do args[i] = debug.getlocal(fn, i) end
  end
  local known = {}
  for _, n in ipairs(args) do
    known[n] = true
    if not spec.inputs[n] then error("`" .. label .. "` needs an input `" .. n .. "`", 2) end
  end
  for n in pairs(spec.inputs) do
    if not known[n] then error("`" .. label .. "` has no parameter `" .. n .. "`. If it has, name them all in order with `args`", 2) end
  end
  local at = debug.getinfo(2, "Sl")
  table.insert(M.contracts, {
    fn = fn, label = label, source = at.source:sub(2), line = at.currentline, args = args, inputs = spec.inputs,
    requires = spec.requires or {}, ensures = spec.ensures or {}, may_fail = spec.may_fail,
  })
end

return M
