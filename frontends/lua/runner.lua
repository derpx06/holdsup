-- Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
--
-- The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.

local here = arg[0]:match("^(.*)/") or "."
package.path = package.path .. ";./?.lua;./?/init.lua"
local holdsup = dofile(here .. "/holdsup.lua")
local json = dofile(here .. "/json.lua")
package.loaded.holdsup = holdsup

local unpack = table.unpack or unpack
local input, output = assert(io.open(os.getenv("HOLDSUP_REQUESTS"), "rb")), assert(io.open(os.getenv("HOLDSUP_REPLIES"), "wb"))
local root = arg[1] .. "/"
local by_id = {}

-- A proof can load the modules beside it. `package.path` can't hold every folder, because `;` and `?` have a meaning there.
-- Two folders can have a module with the same name, so `own` keeps the ones that came from each folder.
local beside, own = nil, {}
local function enter(folder)
  for name in pairs(own[beside] or {}) do
    own[beside][name], package.loaded[name] = package.loaded[name], nil
  end
  beside = folder
  own[beside] = own[beside] or {}
  for name, module in pairs(own[beside]) do package.loaded[name] = module end
end
table.insert(package.searchers or package.loaders, function(name)
  local file = beside .. "/" .. name:gsub("%.", "/") .. ".lua"
  local found = io.open(file)
  if not found then return "\n\tno file '" .. file .. "'" end
  found:close()
  own[beside][name] = false
  return assert(loadfile(file)), file
end)

local function load_all()
  for i = 2, #arg do
    enter(arg[i]:match("^(.*)/"))
    dofile(arg[i])
  end
  for _, c in ipairs(holdsup.contracts) do
    c.file = c.source:sub(1, #root) == root and c.source:sub(#root + 1) or c.source
    local id, n = c.file .. "#" .. c.label, 1
    c.id = id
    while by_id[c.id] do
      n = n + 1
      c.id = id .. "." .. n
    end
    by_id[c.id] = c
  end
end

-- Rules by name, in the order of the file, each with its source to show to people.
local function describe_rules(rules)
  local out = {}
  for name, rule in pairs(rules) do
    local source = holdsup.source(rule):gsub("%s+", " ")
    local _, after = source:find(name, 1, true)
    local text = source:sub((after or 0) + 1):match("function ?%b() ?return (.-) end") or name
    out[#out + 1] = { name = name, text = text, line = debug.getinfo(rule, "S").linedefined }
  end
  table.sort(out, function(a, b)
    if a.line ~= b.line then return a.line < b.line end
    return a.name < b.name
  end)
  return out
end

local function describe()
  local out = {}
  for i, c in ipairs(holdsup.contracts) do
    local inputs = {}
    for k, n in ipairs(c.args) do inputs[k] = { n, c.inputs[n].vir } end
    out[i] = {
      id = c.id, label = c.label, file = c.file, line = c.line, inputs = inputs,
      requires = describe_rules(c.requires), ensures = describe_rules(c.ensures),
      may_fail = c.may_fail and describe_rules({ may_fail = c.may_fail })[1].text,
    }
  end
  return json.write({ protocol = 1, language = "lua", contracts = out })
end

local function call(c, given)
  enter(c.source:match("^(.*)/"))
  -- Fresh values each time, so that code which changes its inputs can't affect the rules.
  local function fresh()
    local out = {}
    for n, d in pairs(c.inputs) do out[n] = d.decode(given[n]) end
    return out
  end
  local function holds(rule, ...)
    local ok, value = pcall(rule, ...)
    return ok and value == true
  end
  for _, rule in pairs(c.requires) do
    if not holds(rule, fresh()) then return '{"allowed":false}' end
  end
  local values, args = fresh(), {}
  for i, n in ipairs(c.args) do args[i] = values[n] end
  local ok, result = pcall(c.fn, unpack(args, 1, #c.args))
  if not ok then
    local may_fail = c.may_fail ~= nil and holds(c.may_fail, fresh())
    return json.write({ allowed = true, threw = tostring(result), may_fail = may_fail })
  end
  local returned, rules = json.write(result), {}
  for name, rule in pairs(c.ensures) do
    rules[name] = holds(rule, result, fresh())
    if json.write(result) ~= returned then return json.write({ error = "a rule changes the result, which the other rules would then see. Copy it inside that rule" }) end
  end
  return '{"allowed":true,"returned":' .. returned .. ',"rules":' .. json.write(rules) .. "}"
end

local loaded, problem = pcall(load_all)
for line in input:lines() do
  local ok, reply = pcall(function()
    if not loaded then error(problem, 0) end
    local request = json.read(line)
    if request.op == "describe" then return describe() end
    if request.op == "call" then return call(by_id[request.contract], request.inputs) end
    error("unknown request " .. tostring(request.op), 0)
  end)
  output:write(ok and reply or json.write({ error = tostring(reply) }), "\n")
  output:flush()
end
