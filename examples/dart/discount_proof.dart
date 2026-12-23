import 'package:holdsup/holdsup.dart';

import 'discount.dart';

void main() {
  contract('applyDiscount', (c) {
    final price = c.input('price', integer(0, 1000000));
    final off = c.input('off', integer(0, 1000000));
    c.call(() => applyDiscount(price(), off()))
      ..ensures('never negative', (result) => result >= 0)
      ..ensures('never above the price', (result) => result <= price());
  });

  contract('applyDiscountFixed', (c) {
    final price = c.input('price', integer(0, 1000000));
    final off = c.input('off', integer(0, 1000000));
    c.call(() => applyDiscountFixed(price(), off()))
      ..ensures('never negative', (result) => result >= 0)
      ..ensures('never above the price', (result) => result <= price());
  });
}
