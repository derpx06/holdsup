local M = {}

function M.apply_discount(price, off)
  return price - off
end

function M.apply_discount_fixed(price, off)
  return math.max(0, price - off)
end

return M
