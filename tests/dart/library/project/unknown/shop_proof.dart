import 'package:holdsup/holdsup.dart';

// No input is allowed, so nothing can be tried.
void main() {
  contract('discounted', (c) {
    final price = c.input('price', integer(0, 100));
    c.requires('small', () => price() < 50);
    c.requires('large', () => price() > 50);
    c.call(price.call).ensures('never negative', (result) => result >= 0);
  });
}
