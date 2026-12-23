import 'package:holdsup/holdsup.dart';

import 'package:shop/shop.dart';

void main() {
  contract('discounted', (c) {
    final price = c.input('price', integer(0, 1000000));
    final off = c.input('off', integer(0, 1000000));
    c.call(() => discounted(price(), off()))
      ..ensures('never negative', (result) => result >= 0)
      ..ensures('never above the price', (result) => result <= price());
  });
}
