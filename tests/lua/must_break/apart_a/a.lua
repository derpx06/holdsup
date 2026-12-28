-- The other folder has a function of the same name. It must not stand in for this one.
function apart_fee() return -5 end

return { total = function(n) return n + apart_fee() end }
