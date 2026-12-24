import java.math.BigInteger

data class Box(val width: Int, val height: Int)

enum class Payment { CARD, CASH }

data class Order(
    val n: Long, val big: BigInteger, val x: Double, val flag: Boolean, val kind: Payment, val xs: List<Double>, val pair: Pair<Long, Boolean>, val note: Int?,
)

fun applyDiscount(price: Int, off: Int) = maxOf(0, price - off)

fun half(x: Double) = x / 2

fun kind(x: Double) = when {
    x.isNaN() -> "nan"
    x.isInfinite() -> "infinite"
    x == 0.0 && 1 / x < 0 -> "minus zero"
    else -> "finite"
}

fun following(n: BigInteger): BigInteger = n + BigInteger.ONE

fun total(xs: List<Int>) = xs.sum()

fun area(box: Box) = box.width * box.height

fun greeting(name: String?) = if (name == null) "Hello" else "Hello, $name"

/** Empties the list that it was given. */
fun drain(xs: MutableList<Int>): Int = xs.size.also { xs.clear() }

fun noisy(n: Int): Int {
    println("to standard output")
    System.out.write("{}\n".toByteArray())
    val shell = if (System.getProperty("os.name").startsWith("Windows")) listOf("cmd", "/c") else listOf("sh", "-c")
    ProcessBuilder(shell + "echo from a child process").inheritIO().start().waitFor()
    return if (readlnOrNull() == null) n else -1
}

fun divide(a: Int, b: Int) = a / b

fun swap(pair: Pair<Int, Boolean>) = Pair(pair.second, pair.first)

fun spend(balance: Int, amount: Int) = balance - amount

fun echo(v: Order) = v
