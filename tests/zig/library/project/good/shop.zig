pub fn discounted(price: i64, off: i64) i64 {
    return @max(0, price - off);
}
