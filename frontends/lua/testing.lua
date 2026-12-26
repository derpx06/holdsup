-- Runs contracts as tests. In a spec file of busted, each rule becomes a test of its own:
--
--   require("holdsup.testing").check_contracts({ "src" })
--
-- Without busted, the same line raises an error that names every rule which does not pass.

local json = require "holdsup.json"

local M = {}

local windows = package.config:sub(1, 1) == "\\"

-- Lua can only start a program through a shell. Between single quotes, a POSIX shell takes everything as it is.
-- For Windows' shell, two characters keep their meaning even between double quotes.
local function quote(s)
  assert(not s:find("\0", 1, true), "a path can't contain a zero byte")
  if windows then
    if s:find('["%%]') then error("holdsup.testing can't pass on a double quote or a percent sign on Windows: " .. s, 0) end
    return '"' .. s:gsub("\\+$", "%0%0") .. '"'
  end
  return "'" .. s:gsub("'", "'\\''") .. "'"
end

local function run(paths, accept)
  local bin = os.getenv("HOLDSUP_BIN")
  if not bin or bin == "" then bin = "holdsup" end
  local command = { quote(bin), "check --json --language lua" }
  for _, v in ipairs(accept) do command[#command + 1] = "--accept " .. quote(v) end
  for _, p in ipairs(paths) do command[#command + 1] = quote((p:gsub("^%-", "./-"))) end
  local said = os.tmpname()
  -- Older versions leave out the folder on Windows.
  if windows and not said:find(":", 1, true) then said = os.getenv("TEMP") .. "\\" .. said:gsub("^\\", "") end
  -- Lua 5.1 doesn't tell how a program ended, so the shell prints it after the output.
  local line = "exec 2>" .. quote(said) .. "; " .. table.concat(command, " ") .. "; echo \"$?\""
  if windows then line = '"' .. table.concat(command, " ") .. " 2>" .. quote(said) .. ' & call echo %^errorlevel%"' end
  local pipe = assert(io.popen(line, "r"))
  local out, code = pipe:read("*a"):match("^(.-)(%d+)%s*$")
  pipe:close()
  local file = assert(io.open(said, "rb"))
  local err = file:read("*a"):gsub("%s+$", "")
  file:close()
  os.remove(said)
  -- Windows' shell has several codes for this, and one of them is also the engine's own for an error, which it names itself.
  local none = windows and { ["1"] = true, ["3"] = not err:find("^holdsup: "), ["9009"] = true } or { ["126"] = true, ["127"] = true }
  if out == "" and none[code] then
    error("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n" .. err, 0)
  end
  local fine, report = pcall(json.read, out or "")
  if not fine or type(report) ~= "table" then error("holdsup stopped without a result: " .. err, 0) end
  if report.schema ~= 1 then error("this version of holdsup prints results that this package can't read", 0) end
  local problems = {}
  for i, e in ipairs(report.errors) do problems[i] = ("%s:%d: %s"):format(e.file, e.line, e.message) end
  if #problems > 0 then error(table.concat(problems, "\n"), 0) end
  if #report.results == 0 then error("holdsup found no contracts", 0) end
  return report.results
end

-- Checks the proof files in these files and folders, or in the whole project.
--   paths    a list, or one path
--   options  `accept` lists the verdicts that pass besides PROVEN: BOUNDED, TESTED or UNKNOWN
--
-- A test that passes is no proof. holdsup can only run Lua code on many inputs, which it calls TESTED, and `accept` is
-- { "TESTED" } if left out.
--
-- It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. The engine runs the code with the
-- `lua` on PATH, which may be another version than the one that runs the tests.
function M.check_contracts(paths, options)
  if type(paths) == "string" then paths = { paths } end
  local results = run(paths or {}, options and options.accept or { "TESTED" })
  local busted = package.loaded.busted
  local it = type(busted) == "table" and busted.it
  local wrong = {}
  for _, r in ipairs(results) do
    if it then
      it(r.id, function() if r.ok ~= true then error(r.message, 0) end end)
    elseif r.ok ~= true then
      wrong[#wrong + 1] = r.id .. "\n" .. r.message
    end
  end
  if #wrong > 0 then error(table.concat(wrong, "\n\n"), 0) end
end

return M
