pub fn applyDiscount(price: i64, off: i64) i64 {
    return price - off;
}

pub fn applyDiscountFixed(price: i64, off: i64) i64 {
    return @max(0, price - off);
}
