def apply_discount(price, off)
  price - off
end

def apply_discount_fixed(price, off)
  [0, price - off].max
end
