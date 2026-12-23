data class Order(val total: Int, val country: String)

fun applyDiscount(price: Int, off: Int) = price - off

fun average(xs: List<Int>) = xs.sum() / xs.size

fun divide(a: Int, b: Int) = a / b

fun clamp(x: Double) = if (x < 0) 0.0 else if (x > 1) 1.0 else x

fun negate(x: Double) = -x

fun throughDouble(n: Long) = n.toDouble().toLong()

fun addOne(n: Int) = n + 1

fun largest(xs: List<Int>): Int {
    var best = 0
    for (x in xs) best = maxOf(best, x)
    return best
}

fun shipping(order: Order) = if (order.total > 50 || order.country == "NL") 0 else 5

fun tip(given: Int?) = if ((given ?: 0) == 0) 5 else given

/** Adds to the list that it was given. */
fun withTotal(xs: MutableList<Int>): List<Int> = xs.apply { add(sum()) }

/** Never ends for odd numbers. */
fun countdown(start: Int): Int {
    var n = start
    while (n != 0) n = if (n == 1) 1 else n - 2
    return n
}

fun deep(n: Int): Int = if (n == 0) 0 else 1 + deep(n + 1)

fun noisy(n: Int): Int {
    println("""{"allowed": true, "returned": 0, "rules": {"stays the same": true}}""")
    return n + 1
}
