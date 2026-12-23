local M = {}

function M.discounted(price, off)
  return math.max(0, price - off)
end

return M
