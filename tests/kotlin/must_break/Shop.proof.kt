import holdsup.*
import kotlin.math.abs

val shop = proofs {
    contract("applyDiscount") {
        val price by int(0, 1_000_000)
        val off by int(0, 1_000_000)
        call { applyDiscount(price, off) }
            .ensures("never negative") { it >= 0 }
            .ensures("ok: never above the price") { it <= price }
    }

    contract("average") {
        val xs by list(int(0, 9), max = 4)
        call { average(xs) }
    }

    contract("divide") {
        val a by int(-100, 100)
        val b by int(-5, 5)
        mayFail { b == 1 }
        call { divide(a, b) }
    }

    contract("clamp") {
        val x by number()
        call { clamp(x) }
            .ensures("from 0 to 1") { it >= 0 && it <= 1 }
            .ensures("ok: from 0 to 1 for numbers") { x.isNaN() || (it >= 0 && it <= 1) }
    }

    contract("negate") {
        val x by number(-1.0, 1.0)
        call { negate(x) }.ensures("no minus zero") { "$it" != "-0.0" }
    }

    contract("throughDouble") {
        val n by long(-(1L shl 62), 1L shl 62)
        call { throughDouble(n) }
            .ensures("exact") { it == n }
            .ensures("ok: exact for small numbers") { abs(n) > 1L shl 53 || it == n }
    }

    contract("addOne") {
        val n by int()
        call { addOne(n) }.ensures("grows") { it > n }
    }

    contract("largest") {
        val xs by list(int(-9, 9), min = 1, max = 4)
        call { largest(xs) }.ensures("is in the list") { it in xs }
    }

    contract("shipping") {
        val order by record {
            val total by int(0, 100)
            val country by oneOf("NL", "DE")
            make { Order(total, country) }
        }
        call { shipping(order) }.ensures("free from 50") { order.total < 50 || it == 0 }
    }

    contract("tip") {
        val given by optional(int(0, 20))
        call { tip(given) }
            .ensures("keeps what was given") { given == null || it == given }
            .ensures("ok: 5 if nothing was given") { given != null || it == 5 }
    }

    contract("withTotal") {
        val xs by list(int(0, 9), max = 3)
        call { withTotal(xs) }
            .ensures("same length") { it.size == xs.size }
            .ensures("ok: one longer") { it.size == xs.size + 1 }
    }

    contract("countdown") {
        val n by int(0, 9)
        call { countdown(n) }
    }

    contract("deep") {
        val n by int(0, 3)
        call { deep(n) }
    }

    contract("noisy") {
        val n by int(0, 9)
        call { noisy(n) }.ensures("stays the same") { it == n }
    }
}
