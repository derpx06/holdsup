function apart_fee() return 3 end

return { postage = function(n) return n + apart_fee() end }
