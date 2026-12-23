import 'package:holdsup/holdsup.dart';

import 'shop.dart';

void main() {
  contract('applyDiscount', (c) {
    final price = c.input('price', integer(0, 1000000));
    final off = c.input('off', integer(0, 1000000));
    c.call(() => applyDiscount(price(), off()))
      ..ensures('never negative', (result) => result >= 0)
      ..ensures('never above the price', (result) => result <= price());
  });

  contract('half', (c) {
    final x = c.input('x', number(-1000, 1000));
    c.call(() => half(x())).ensures('twice is the whole', (result) => result * 2 == x() || x().abs() < 1e-300);
  });

  contract('kind', (c) {
    final x = c.input('x', number());
    c.call(() => kind(x()))
      ..ensures('NaN', (result) => (result == 'nan') == (x() != x()))
      ..ensures('infinities', (result) => (result == 'infinite') == (x().abs() == double.infinity))
      ..ensures('minus zero', (result) => (result == 'minus zero') == ('${x()}' == '-0.0'));
  });

  contract('following', (c) {
    final n = c.input('n', bigInt());
    c.call(() => following(n())).ensures('exact', (result) => result - BigInt.one == n());
  });

  contract('total', (c) {
    final xs = c.input('xs', list(integer(-100, 100), max: 6));
    c.call(() => total(xs())).ensures('within bounds', (result) => result.abs() <= 100 * xs().length);
  });

  contract('area', (c) {
    final box = c.input('box', record((r) {
      final width = r.input('width', integer(0, 50));
      final height = r.input('height', integer(0, 50));
      return () => Box(width(), height());
    }));
    c.call(() => area(box())).ensures('zero only without a side', (result) => (result == 0) == (box().width == 0 || box().height == 0));
  });

  contract('greeting', (c) {
    final name = c.input('name', optional(oneOf(['Ann', 'Bob'])));
    c.call(() => greeting(name())).ensures('names the person', (result) => result.endsWith(name() ?? 'Hello'));
  });

  contract('drain', (c) {
    final xs = c.input('xs', list(integer(0, 9), max: 5));
    c.call(() => drain(xs())).ensures('counts what it was given', (result) => result == xs().length);
  });

  contract('noisy', (c) {
    final n = c.input('n', integer(0, 9));
    c.call(() => noisy(n())).ensures('still answers', (result) => result == n());
  });

  contract('divide', (c) {
    final a = c.input('a', integer(-100, 100));
    final b = c.input('b', integer(-5, 5));
    c.mayFail(() => b() == 0);
    c.call(() => divide(a(), b())).ensures('rounds towards zero', (result) => result * b() + a().remainder(b()) == a());
  });

  contract('swap', (c) {
    final pair = c.input('pair', tuple(integer(0, 9), boolean()));
    c.call(() => swap(pair())).ensures('swapped', (result) => result == (pair().$2, pair().$1));
  });

  contract('spend', (c) {
    final balance = c.input('balance', integer(0, 1000));
    final amount = c.input('amount', integer(0, 1000));
    c.requires('enough money', () => amount() <= balance());
    c.call(() => spend(balance(), amount())).ensures('never in debt', (result) => result >= 0);
  });

  contract('echo', (c) {
    final v = c.input('v', record((r) {
      final n = r.input('n', integer());
      final big = r.input('big', bigInt());
      final x = r.input('x', number());
      final flag = r.input('flag', boolean());
      final kind = r.input('kind', oneOf(Payment.values));
      final xs = r.input('xs', list(number(), max: 3));
      final pair = r.input('pair', tuple(integer(), boolean()));
      final note = r.input('note', optional(integer()));
      return () => Order(n(), big(), x(), flag(), kind(), xs(), pair(), note());
    }));
    c.call(() => echo(v())).ensures('is the same', (result) => result.n == v().n && result.note == v().note);
  });
}
