import 'package:holdsup/holdsup.dart';

import 'shop.dart';

void main() {
  contract('applyDiscount', (c) {
    final price = c.input('price', integer(0, 1000000));
    final off = c.input('off', integer(0, 1000000));
    c.call(() => applyDiscount(price(), off()))
      ..ensures('never negative', (result) => result >= 0)
      ..ensures('ok: never above the price', (result) => result <= price());
  });

  contract('first', (c) {
    final xs = c.input('xs', list(integer(0, 9), max: 4));
    c.call(() => first(xs()));
  });

  contract('divide', (c) {
    final a = c.input('a', integer(-100, 100));
    final b = c.input('b', integer(-5, 5));
    c.mayFail(() => b() == 1);
    c.call(() => divide(a(), b()));
  });

  contract('clamp', (c) {
    final x = c.input('x', number());
    c.call(() => clamp(x()))
      ..ensures('from 0 to 1', (result) => result >= 0 && result <= 1)
      ..ensures('ok: from 0 to 1 for numbers', (result) => x().isNaN || (result >= 0 && result <= 1));
  });

  contract('negate', (c) {
    final x = c.input('x', number(-1, 1));
    c.call(() => negate(x())).ensures('no minus zero', (result) => '$result' != '-0.0');
  });

  contract('throughDouble', (c) {
    final n = c.input('n', integer(-(1 << 62), 1 << 62));
    c.call(() => throughDouble(n()))
      ..ensures('exact', (result) => result == n())
      ..ensures('ok: exact for small numbers', (result) => n().abs() > 1 << 53 || result == n());
  });

  contract('addOne', (c) {
    final n = c.input('n', integer());
    c.call(() => addOne(n())).ensures('grows', (result) => result > n());
  });

  contract('largest', (c) {
    final xs = c.input('xs', list(integer(-9, 9), min: 1, max: 4));
    c.call(() => largest(xs())).ensures('is in the list', (result) => xs().contains(result));
  });

  contract('shipping', (c) {
    final order = c.input('order', record((r) {
      final total = r.input('total', integer(0, 100));
      final country = r.input('country', oneOf(['NL', 'DE']));
      return () => Order(total(), country());
    }));
    c.call(() => shipping(order())).ensures('free from 50', (result) => order().total < 50 || result == 0);
  });

  contract('tip', (c) {
    final given = c.input('given', optional(integer(0, 20)));
    c.call(() => tip(given()))
      ..ensures('keeps what was given', (result) => given() == null || result == given())
      ..ensures('ok: 5 if nothing was given', (result) => given() != null || result == 5);
  });

  contract('withTotal', (c) {
    final xs = c.input('xs', list(integer(0, 9), max: 3));
    c.call(() => withTotal(xs()))
      ..ensures('same length', (result) => result.length == xs().length)
      ..ensures('ok: one longer', (result) => result.length == xs().length + 1);
  });

  contract('countdown', (c) {
    final n = c.input('n', integer(0, 9));
    c.call(() => countdown(n()));
  });

  contract('deep', (c) {
    final n = c.input('n', integer(0, 3));
    c.call(() => deep(n()));
  });

  contract('noisy', (c) {
    final n = c.input('n', integer(0, 9));
    c.call(() => noisy(n())).ensures('stays the same', (result) => result == n());
  });
}
