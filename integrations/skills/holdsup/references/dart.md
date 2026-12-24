# Dart

holdsup can only test Dart code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `_proof.dart`.

```dart
import 'package:holdsup/holdsup.dart';

import 'price.dart'; // or 'package:shop/price.dart'

void main() {
  contract('applyDiscount', (c) {
    final price = c.input('price', integer(0, 1000000));
    final off = c.input('off', integer(0, 100));
    c.requires('it fits', () => off() <= price());
    c.mayFail(() => price() == 0); // leave out if it must never throw
    c.call(() => applyDiscount(price(), off()))
      ..ensures('never negative', (result) => result >= 0)
      ..ensures('never above the price', (result) => result <= price());
  });
}
```

- **Ranges:** `integer(min, max)`, `bigInt`, `number()` or `number(min, max)` for doubles, `boolean()`, `oneOf(['a', 'b'])`, `list(item, max: 5)`, `tuple(a, b)`,
  `optional(item)`, and for objects `record((f) { final width = f.input('width', integer(0, 50)); return () => Box(width()); })`
- An input is read with `()`, and only inside a rule, `call`, or the function that `record` returns
- Only code that runs without Flutter's engine: a proof file and what it imports are run with plain `dart`

For the tests, add `holdsup` and `test` to `dev_dependencies`, and this:

```dart
// test/contracts_test.dart
import 'package:holdsup/testing.dart';
import 'package:test/test.dart';

void main() {
  test('contracts', () => checkContracts(['test'])); // throws unless every rule passes. Paths from the package's folder
}
```

Run `dart test`. A second argument, `['TESTED', 'UNKNOWN']`, lets `UNKNOWN` pass as well. `holdsup` has to be on `PATH`, or in `HOLDSUP_BIN`.
