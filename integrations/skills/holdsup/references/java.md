# Java

Proven with JBMC, which has to be on `PATH`. The names of proof classes end with `Proof`.

```java
// PriceProof.java
import static holdsup.Holdsup.*;

import holdsup.*;

class PriceProof {
  @Contract
  static void applyDiscount(@Range(min = 0, max = 1_000_000) int price, @Range(min = 0, max = 100) int off) {
    requires("it fits", off <= price); // what callers promise
    int result = returned(Price.applyDiscount(price, off));
    ensures("never negative", result >= 0);
    ensures("never above the price", result <= price);
  }
}
```

- The order is always: `requires`, the call in `returned(...)`, `ensures`
- `@Range` for whole numbers, `@DoubleRange` for `double`, `@Size(max = 5)` for arrays. Without one: every value of the type
- `int` wraps around in Java, also in rules. Compare as `(long) a + b` where that matters
- `@Contract(unroll = 32)` follows loops for longer than 16 rounds
- Don't `return` before the last `ensures`. Say it in the rule: `ensures("...", x < 0 || r >= 0)`
- Not supported: strings other than an exception's message, lambdas, boxed values, collections, arrays of objects, `%` on doubles, `Math.sqrt` and the like,
  static initialisers that do more than set constants

- For code from another module or a jar, the first line of the proof file is `// holdsup: -sourcepath ../../../../core/src/main/java` or `// holdsup: -cp ../lib/money.jar`,
  seen from its folder
- With Lombok, or several modules and jars, check from a test with `Contracts.check`: it proves the classes that the build made. `holdsup check` compiles the sources itself
- "the two are not the same": two different classes have one name. Rename one, or take it away. Don't copy one over the other to get a pass

```java
// ContractsTest.java, for JUnit
import holdsup.Contracts;
import org.junit.jupiter.api.Test;

class ContractsTest {
  @Test
  void contracts() {
    Contracts.check("src/test/java"); // throws if a rule isn't proven
  }
}
```

With Gradle, add `tasks.test { outputs.upToDateWhen { false }; outputs.cacheIf { false } }`, or it can show an old pass.
