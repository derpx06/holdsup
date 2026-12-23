import holdsup.*

// No input is allowed, so nothing can be tried.
object UnknownProof extends Proofs:
  contract("discounted") {
    val price = input("price", int(0, 100))
    requires("small")(price() < 50)
    requires("large")(price() > 50)
    call(price()).ensures("never negative")(_ >= 0)
  }
