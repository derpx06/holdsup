import holdsup.*

val discount = proofs {
    contract("applyDiscount") {
        val price by int(0, 1_000_000)
        val off by int(0, 1_000_000)
        call { applyDiscount(price, off) }
            .ensures("never negative") { it >= 0 }
            .ensures("never above the price") { it <= price }
    }

    contract("applyDiscountFixed") {
        val price by int(0, 1_000_000)
        val off by int(0, 1_000_000)
        call { applyDiscountFixed(price, off) }
            .ensures("never negative") { it >= 0 }
            .ensures("never above the price") { it <= price }
    }
}
