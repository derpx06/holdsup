fun applyDiscount(price: Int, off: Int): Int = price - off

fun applyDiscountFixed(price: Int, off: Int): Int = maxOf(0, price - off)
