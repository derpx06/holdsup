# Kotlin

holdsup can only test Kotlin code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `.proof.kt`.

```kotlin
import holdsup.*

val price = proofs {
    contract("applyDiscount") {
        val price by int(0, 1_000_000)
        val off by int(0, 100)
        requires("it fits") { off <= price }
        mayFail { price == 0 } // leave out if it must never throw
        call { applyDiscount(price, off) }
            .ensures("never negative") { result -> result >= 0 }
            .ensures("never above the price") { result -> result <= price }
    }
}
```

- **Ranges:** `int(min, max)`, `long`, `bigInteger`, `number()` or `number(min, max)` for doubles, `boolean()`, `oneOf("a", "b")`, `list(item, max = 5)`, `tuple(a, b)`,
  `optional(item)`, and for objects `record { val width by int(0, 50); val height by int(0, 50); make { Box(width, height) } }`
- Read an input only inside `requires`, `call`, `ensures`, `mayFail` and `make`
- `Int` wraps around in rules as in the function. Use real limits, or `Long` in the rule
- Proof files can be in `src/test/kotlin`, in the same package as the code
- **holdsup compiles all `.kt` files of the project itself, with `kotlinc`**, except folders named `test` and `build`. Proof files there are used
- In the tests, the code can use the same jar files as the tests. For `holdsup check` alone, put them into `HOLDSUP_CLASSPATH`, separated as in a class path
- Java files and plugins of the compiler (serialization, Compose) don't work. Move the logic into a module without them, and run the contracts there

For the tests, add `testImplementation("dev.holdsup:holdsup-kotlin:0.1.0")` and JUnit 5, and this:

```kotlin
import holdsup.checkContracts
import org.junit.jupiter.api.DynamicTest.dynamicTest
import org.junit.jupiter.api.TestFactory

class ContractsTest {
    @TestFactory
    fun contracts() = checkContracts("src/test/kotlin").map { dynamicTest(it.id, it::verify) }
}
```

In `build.gradle.kts`, `tasks.test { useJUnitPlatform(); outputs.upToDateWhen { false }; outputs.cacheIf { false } }`. Without it, Gradle can show an old result. Maven
needs nothing like it.
`accept = listOf("TESTED", "UNKNOWN")` lets `UNKNOWN` pass as well. `kotlinc` and `holdsup` have to be on `PATH`, or holdsup in `HOLDSUP_BIN`.
