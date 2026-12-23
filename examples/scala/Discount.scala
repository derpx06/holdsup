def applyDiscount(price: Int, off: Int): Int = price - off

def applyDiscountFixed(price: Int, off: Int): Int = math.max(0, price - off)
