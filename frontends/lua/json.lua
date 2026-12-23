-- Just enough JSON for the protocol.

local M = {}

local ESCAPES = { b = "\b", f = "\f", n = "\n", r = "\r", t = "\t", ['"'] = '"', ["\\"] = "\\", ["/"] = "/" }

-- `null` becomes nil.
function M.read(text)
  local at = 1
  local function take(pattern)
    local found, stop = text:match("^%s*(" .. pattern .. ")()", at)
    if found then at = stop end
    return found
  end
  local value
  local function need(what)
    return take(what) or error("bad JSON at " .. at .. ": " .. text:sub(at, at + 20))
  end
  local function str()
    need('"')
    local out = {}
    while true do
      local plain, stop = text:match('^([^"\\]*)()', at)
      out[#out + 1] = plain
      at = stop + 1
      if text:sub(stop, stop) == '"' then return table.concat(out) end
      local c = text:sub(at, at)
      at = at + 1
      if c == "u" then
        -- ponytail: holdsup only writes control characters this way.
        local code = tonumber(text:sub(at, at + 3), 16)
        if not code or code > 127 then error("unexpected escape in JSON") end
        c, at = string.char(code), at + 4
      else
        c = ESCAPES[c] or error("bad escape in JSON")
      end
      out[#out + 1] = c
    end
  end
  function value()
    if text:match('^%s*"', at) then return str() end
    if take("{") then
      local out = {}
      if take("}") then return out end
      repeat
        local k = str()
        need(":")
        out[k] = value()
      until not take(",")
      need("}")
      return out
    end
    if take("%[") then
      local out, n = {}, 0
      if take("%]") then return out end
      repeat
        n = n + 1
        out[n] = value()
      until not take(",")
      need("%]")
      return out
    end
    if take("true") then return true end
    if take("false") then return false end
    if take("null") then return nil end
    return tonumber(need("-?%d[%d.eE+-]*"))
  end
  return value()
end

local function is_utf8(s)
  if utf8 then return utf8.len(s) end
  local tail = "[\128-\191]"
  s = s:gsub("[\240-\244]" .. tail .. tail .. tail, ""):gsub("[\224-\239]" .. tail .. tail, ""):gsub("[\194-\223]" .. tail, "")
  return not s:find("[\128-\255]")
end

local function quote(s)
  local special = is_utf8(s) and '[%c"\\]' or '[%c"\\\128-\255]'
  return '"' .. s:gsub(special, function(c) return ("\\u%04x"):format(c:byte()) end) .. '"'
end

local function number(x)
  if math.type and math.type(x) == "integer" then
    local s = ("%d"):format(x)
    return (x >= -2 ^ 53 and x <= 2 ^ 53) and s or quote(s)
  end
  if x ~= x then return '"NaN"' end
  if x == math.huge then return '"Infinity"' end
  if x == -math.huge then return '"-Infinity"' end
  if x == 0 and 1 / x < 0 then return '"-0"' end
  for digits = 15, 17 do
    local s = ("%." .. digits .. "g"):format(x)
    if tonumber(s) == x then
      return (math.type and not s:find("[.e]")) and s .. ".0" or s
    end
  end
end

-- Any Lua value. What JSON can't hold is written as `tostring` shows it.
function M.write(v)
  local kind = type(v)
  if kind == "nil" or kind == "boolean" then return tostring(v) end
  if kind == "number" then return number(v) end
  if kind ~= "table" then return quote(tostring(v)) end
  local parts, count = {}, 0
  for _ in pairs(v) do count = count + 1 end
  if count == #v then
    for i = 1, count do parts[i] = M.write(v[i]) end
    return "[" .. table.concat(parts, ",") .. "]"
  end
  for k, x in pairs(v) do parts[#parts + 1] = quote(tostring(k)) .. ":" .. M.write(x) end
  table.sort(parts)
  return "{" .. table.concat(parts, ",") .. "}"
end

return M
