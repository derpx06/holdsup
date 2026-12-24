# Scala

holdsup can only test Scala code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `.proof.scala`.

```scala
import holdsup.*

object PriceProof extends Proofs:
  contract("applyDiscount") {
    val price = input("price", int(0, 1_000_000))
    val off = input("off", int(0, 100))
    requires("it fits")(off() <= price())
    mayFail(price() == 0) // leave out if it must never throw
    call(applyDiscount(price(), off()))
      .ensures("never negative")(result => result >= 0)
      .ensures("never above the price")(result => result <= price())
  }
```

- **Ranges:** `int(min, max)`, `long`, `bigInt(Some(min), None)`, `number()` or `number(min, max)` for doubles, `boolean()`, `oneOf("a", "b")`, `list(item, max = 5)`,
  `tuple(a, b)`, `optional(item)`, and for objects `record { val width = input("width", int(0, 50)); make(Box(width())) }`
- An input is read with `()`, and only inside `requires`, `call`, `ensures`, `mayFail` and `make`
- `Int` wraps around in rules as in the function. Use real limits, or `Long` in the rule
- Proof files can be in `src/test/scala`, in the same package as the code
- **holdsup compiles all `.scala` files of the project itself, with Scala 3's `scalac`**, except folders named `test` and `target`. Proof files there are used
- In the tests, the code can use the same jar files as the tests. For `holdsup check` alone, put them into `HOLDSUP_CLASSPATH`, separated as in a class path
- Java files and plugins of the compiler don't work. Move the logic into a project without them, and run the contracts there

For the tests, add `"dev.holdsup" %% "holdsup" % "0.1.0" % Test` and munit, and this:

```scala
class ContractsTest extends munit.FunSuite:
  test("contracts")(holdsup.checkContracts(Seq("src/test/scala"))) // throws unless every rule passes
```

With JUnit 5, write `@Test def contracts(): Unit = ...`: it leaves out a test that returns something.
Use `sbt test`, or `sbt testFull` with sbt 2. `testQuick` can show an old result. Maven was not tried with Scala. `checkContracts(paths, accept = Seq("TESTED", "UNKNOWN"))`
lets `UNKNOWN` pass as well. `scalac` and `holdsup` have to be on `PATH`, or holdsup in `HOLDSUP_BIN`.
