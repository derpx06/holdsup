import holdsup.*
import scala.collection.mutable

object ShopProof extends Proofs:
  contract("applyDiscount") {
    val price = input("price", int(0, 1_000_000))
    val off = input("off", int(0, 1_000_000))
    call(applyDiscount(price(), off()))
      .ensures("never negative")(_ >= 0)
      .ensures("never above the price")(_ <= price())
  }

  contract("half") {
    val x = input("x", number(-1000, 1000))
    call(half(x())).ensures("twice is the whole")(r => r * 2 == x() || x().abs < 1e-300)
  }

  contract("kind") {
    val x = input("x", number())
    call(kind(x()))
      .ensures("NaN")(r => (r == "nan") == (x() != x()))
      .ensures("infinities")(r => (r == "infinite") == (x().abs == Double.PositiveInfinity))
      .ensures("minus zero")(r => (r == "minus zero") == (x().toString == "-0.0"))
  }

  contract("following") {
    val n = input("n", bigInt())
    call(following(n())).ensures("exact")(_ - 1 == n())
  }

  contract("total") {
    val xs = input("xs", list(int(-100, 100), max = 6))
    call(total(xs())).ensures("within bounds")(_.abs <= 100 * xs().size)
  }

  contract("area") {
    val box = input("box", record {
      val width = input("width", int(0, 50))
      val height = input("height", int(0, 50))
      make(Box(width(), height()))
    })
    call(area(box())).ensures("zero only without a side")(r => (r == 0) == (box().width == 0 || box().height == 0))
  }

  contract("greeting") {
    val name = input("name", optional(oneOf("Ann", "Bob")))
    call(greeting(name())).ensures("names the person")(_.endsWith(name().getOrElse("Hello")))
  }

  contract("drain") {
    val xs = input("xs", list(int(0, 9), max = 5).map(mutable.ArrayBuffer.from))
    call(drain(xs())).ensures("counts what it was given")(_ == xs().size)
  }

  contract("noisy") {
    val n = input("n", int(0, 9))
    call(noisy(n())).ensures("still answers")(_ == n())
  }

  contract("divide") {
    val a = input("a", int(-100, 100))
    val b = input("b", int(-5, 5))
    mayFail(b() == 0)
    call(divide(a(), b())).ensures("rounds towards zero")(_ * b() + a() % b() == a())
  }

  contract("swap") {
    val pair = input("pair", tuple(int(0, 9), boolean()))
    call(swap(pair())).ensures("swapped")(_ == (pair()._2, pair()._1))
  }

  contract("spend") {
    val balance = input("balance", int(0, 1000))
    val amount = input("amount", int(0, 1000))
    requires("enough money")(amount() <= balance())
    call(spend(balance(), amount())).ensures("never in debt")(_ >= 0)
  }

  contract("echo") {
    val v = input("v", record {
      val n = input("n", int())
      val big = input("big", long())
      val huge = input("huge", bigInt())
      val x = input("x", number())
      val flag = input("flag", boolean())
      val kind = input("kind", oneOf(Payment.values*))
      val xs = input("xs", list(number(), max = 3))
      val pair = input("pair", tuple(int(), boolean()))
      val note = input("note", optional(int()))
      make(Order(n(), big(), huge(), x(), flag(), kind(), xs(), pair(), note()))
    })
    call(echo(v())).ensures("is the same")(r => r.copy(x = 0, xs = Nil) == v().copy(x = 0, xs = Nil))
  }
