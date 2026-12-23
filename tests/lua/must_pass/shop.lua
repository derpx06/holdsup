local M = {}

function M.apply_discount(price, off)
  return math.max(0, price - off)
end

function M.half(x)
  return x / 2
end

function M.kind(x)
  if x ~= x then return "nan" end
  if x == math.huge or x == -math.huge then return "infinite" end
  if x == 0 and 1 / x < 0 then return "minus zero" end
  return "finite"
end

function M.following(n)
  return n + 1
end

function M.total(xs)
  local sum = 0
  for _, x in ipairs(xs) do sum = sum + x end
  return sum
end

function M.area(box)
  return box.width * box.height
end

function M.greeting(name)
  return name and "Hello, " .. name or "Hello"
end

-- Empties the list that it was given.
function M.drain(xs)
  local n = 0
  while table.remove(xs) do n = n + 1 end
  return n
end

function M.noisy(n)
  print("to standard output")
  io.write("{}\n")
  io.stdout:write("null\n")
  os.execute("echo from a child process")
  return io.read("*l") == nil and n or -1
end

function M.divide(a, b)
  if b == 0 then error("can't divide by zero") end
  return math.floor(a / b)
end

function M.swap(pair)
  return { pair[2], pair[1] }
end

function M.spend(balance, amount)
  return balance - amount
end

function M.echo(v)
  return v
end

return M
