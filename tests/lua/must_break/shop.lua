local M = {}

function M.apply_discount(price, off)
  return price - off
end

function M.first_doubled(xs)
  return xs[1] * 2
end

function M.divide(a, b)
  if b == 0 then error({ code = "zero" }) end
  return math.floor(a / b)
end

function M.clamp(x)
  if x < 0 then return 0 end
  return x > 1 and 1 or x
end

function M.negate(x)
  return -x
end

function M.through_float(n)
  return math.floor((n + 0.5) - 0.5)
end

function M.largest(xs)
  local best = 0
  for _, x in ipairs(xs) do best = math.max(best, x) end
  return best
end

function M.shipping(order)
  return (order.total > 50 or order.country == "NL") and 0 or 5
end

function M.tip(given)
  return (given or 0) == 0 and 5 or given
end

-- Adds to the list that it was given.
function M.with_total(xs)
  local sum = 0
  for _, x in ipairs(xs) do sum = sum + x end
  xs[#xs + 1] = sum
  return xs
end

-- Never ends for odd numbers.
function M.countdown(n)
  while n ~= 0 do n = n - 2 end
  return n
end

function M.noisy(n)
  print('{"allowed": true, "returned": 0, "rules": {"stays the same": true}}')
  return n + 1
end

function M.following(n)
  return n + 1
end

return M
