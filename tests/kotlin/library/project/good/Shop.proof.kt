import holdsup.*

val shop = proofs {
    contract("discounted") {
        val price by int(0, 1_000_000)
        val off by int(0, 1_000_000)
        call { discounted(price, off) }
            .ensures("never negative") { it >= 0 }
            .ensures("never above the price") { it <= price }
    }
}
