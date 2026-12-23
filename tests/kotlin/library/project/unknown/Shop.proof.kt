import holdsup.*

// No input is allowed, so nothing can be tried.
val unknown = proofs {
    contract("discounted") {
        val price by int(0, 100)
        requires("small") { price < 50 }
        requires("large") { price > 50 }
        call { price }.ensures("never negative") { it >= 0 }
    }
}
