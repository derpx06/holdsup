import holdsup.*
import scala.collection.mutable

object ShopProof extends Proofs:
  contract("applyDiscount") {
    val price = input("price", int(0, 1_000_000))
    val off = input("off", int(0, 1_000_000))
    call(applyDiscount(price(), off()))
      .ensures("never negative")(_ >= 0)
      .ensures("ok: never above the price")(_ <= price())
  }

  contract("average") {
    val xs = input("xs", list(int(0, 9), max = 4))
    call(average(xs()))
  }

  contract("divide") {
    val a = input("a", int(-100, 100))
    val b = input("b", int(-5, 5))
    mayFail(b() == 1)
    call(divide(a(), b()))
  }

  contract("clamp") {
    val x = input("x", number())
    call(clamp(x()))
      .ensures("from 0 to 1")(r => r >= 0 && r <= 1)
      .ensures("ok: from 0 to 1 for numbers")(r => x().isNaN || (r >= 0 && r <= 1))
  }

  contract("negate") {
    val x = input("x", number(-1, 1))
    call(negate(x())).ensures("no minus zero")(_.toString != "-0.0")
  }

  contract("throughDouble") {
    val n = input("n", long(-(1L << 62), 1L << 62))
    call(throughDouble(n()))
      .ensures("exact")(_ == n())
      .ensures("ok: exact for small numbers")(r => n().abs > (1L << 53) || r == n())
  }

  contract("addOne") {
    val n = input("n", int())
    call(addOne(n())).ensures("grows")(_ > n())
  }

  contract("largest") {
    val xs = input("xs", list(int(-9, 9), min = 1, max = 4))
    call(largest(xs())).ensures("is in the list")(xs().contains(_))
  }

  contract("shipping") {
    val order = input("order", record {
      val total = input("total", int(0, 100))
      val country = input("country", oneOf("NL", "DE"))
      make(Order(total(), country()))
    })
    call(shipping(order())).ensures("free from 50")(r => order().total < 50 || r == 0)
  }

  contract("tip") {
    val tipped = input("tipped", optional(int(0, 20)))
    call(tip(tipped()))
      .ensures("keeps what was given")(r => tipped().forall(_ == r))
      .ensures("ok: 5 if nothing was given")(r => tipped().isDefined || r == 5)
  }

  contract("addTotal") {
    val xs = input("xs", list(int(0, 9), max = 3).map(mutable.ArrayBuffer.from))
    call(addTotal(xs()))
      .ensures("same length")(_.size == xs().size)
      .ensures("ok: one longer")(_.size == xs().size + 1)
  }

  contract("countdown") {
    val n = input("n", int(0, 9))
    call(countdown(n()))
  }

  contract("deep") {
    val n = input("n", int(0, 3))
    call(deep(n()))
  }

  contract("noisy") {
    val n = input("n", int(0, 9))
    call(noisy(n())).ensures("stays the same")(_ == n())
  }
