func applyDiscount(price: Int, off: Int) -> Int { price - off }

func applyDiscountFixed(price: Int, off: Int) -> Int { max(0, price - off) }
