import holdsup.*

object DiscountProof extends Proofs:
  contract("applyDiscount") {
    val price = input("price", int(0, 1_000_000))
    val off = input("off", int(0, 1_000_000))
    call(applyDiscount(price(), off()))
      .ensures("never negative")(_ >= 0)
      .ensures("never above the price")(_ <= price())
  }

  contract("applyDiscountFixed") {
    val price = input("price", int(0, 1_000_000))
    val off = input("off", int(0, 1_000_000))
    call(applyDiscountFixed(price(), off()))
      .ensures("never negative")(_ >= 0)
      .ensures("never above the price")(_ <= price())
  }
