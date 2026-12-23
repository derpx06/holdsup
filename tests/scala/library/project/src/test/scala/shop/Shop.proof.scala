package shop

import holdsup.*

object ShopProof extends Proofs:
  contract("inShop") {
    val price = input("price", int(0, 1_000_000))
    val off = input("off", int(0, 1_000_000))
    call(inShop(price(), off()))
      .ensures("never negative")(_ >= 0)
      .ensures("never above the price")(_ <= price())
  }
