import holdsup.*
import java.math.BigInteger
import kotlin.math.abs

val shop = proofs {
    contract("applyDiscount") {
        val price by int(0, 1_000_000)
        val off by int(0, 1_000_000)
        call { applyDiscount(price, off) }
            .ensures("never negative") { it >= 0 }
            .ensures("never above the price") { it <= price }
    }

    contract("half") {
        val x by number(-1000.0, 1000.0)
        call { half(x) }.ensures("twice is the whole") { it * 2 == x || abs(x) < 1e-300 }
    }

    contract("kind") {
        val x by number()
        call { kind(x) }
            .ensures("NaN") { (it == "nan") == (x != x) }
            .ensures("infinities") { (it == "infinite") == (abs(x) == Double.POSITIVE_INFINITY) }
            .ensures("minus zero") { (it == "minus zero") == (x.toRawBits() == Long.MIN_VALUE) }
    }

    contract("following") {
        val n by bigInteger()
        call { following(n) }.ensures("exact") { it - BigInteger.ONE == n }
    }

    contract("total") {
        val xs by list(int(-100, 100), max = 6)
        call { total(xs) }.ensures("within bounds") { abs(it) <= 100 * xs.size }
    }

    contract("area") {
        val box by record {
            val width by int(0, 50)
            val height by int(0, 50)
            make { Box(width, height) }
        }
        call { area(box) }.ensures("zero only without a side") { (it == 0) == (box.width == 0 || box.height == 0) }
    }

    contract("greeting") {
        val name by optional(oneOf("Ann", "Bob"))
        call { greeting(name) }.ensures("names the person") { it.endsWith(name ?: "Hello") }
    }

    contract("drain") {
        val xs by list(int(0, 9), max = 5)
        call { drain(xs) }.ensures("counts what it was given") { it == xs.size }
    }

    contract("noisy") {
        val n by int(0, 9)
        call { noisy(n) }.ensures("still answers") { it == n }
    }

    contract("divide") {
        val a by int(-100, 100)
        val b by int(-5, 5)
        mayFail { b == 0 }
        call { divide(a, b) }.ensures("rounds towards zero") { it * b + a % b == a }
    }

    contract("swap") {
        val pair by tuple(int(0, 9), boolean())
        call { swap(pair) }.ensures("swapped") { it.first == pair.second && it.second == pair.first }
    }

    contract("spend") {
        val balance by int(0, 1000)
        val amount by int(0, 1000)
        requires("enough money") { amount <= balance }
        call { spend(balance, amount) }.ensures("never in debt") { it >= 0 }
    }

    contract("echo") {
        val v by record {
            val n by long()
            val big by bigInteger()
            val x by number()
            val flag by boolean()
            val kind by oneOf(*Payment.entries.toTypedArray())
            val xs by list(number(), max = 3)
            val pair by tuple(long(), boolean())
            val note by optional(int())
            make { Order(n, big, x, flag, kind, xs, pair, note) }
        }
        call { echo(v) }.ensures("is the same") { it == v }
    }
}
