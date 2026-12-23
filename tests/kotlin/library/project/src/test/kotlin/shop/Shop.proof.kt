package shop

import holdsup.*

val shop = proofs {
    contract("inShop") {
        val price by int(0, 1_000_000)
        val off by int(0, 1_000_000)
        call { inShop(price, off) }
            .ensures("never negative") { it >= 0 }
            .ensures("never above the price") { it <= price }
    }
}
