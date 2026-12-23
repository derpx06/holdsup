import 'package:holdsup/holdsup.dart';

import 'bank.dart';

void main() {
  contract('spend', (c) {
    final balance = c.input('balance', integer(0, 100));
    final amount = c.input('amount', integer(0, 100));
    c.requires('enough money', () => amount() < balance());
    c.requires('not enough money', () => amount() > balance());
    c.call(() => spend(balance(), amount())).ensures('never in debt', (result) => result >= 0);
  });
}
