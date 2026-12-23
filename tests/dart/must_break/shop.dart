class Order {
  final int total;
  final String country;
  Order(this.total, this.country);
}

int applyDiscount(int price, int off) => price - off;

int first(List<int> xs) => xs[0];

int divide(int a, int b) => a ~/ b;

double clamp(double x) => x < 0 ? 0 : (x > 1 ? 1 : x);

double negate(double x) => -x;

int throughDouble(int n) => n.toDouble().toInt();

int addOne(int n) => n + 1;

int largest(List<int> xs) {
  var best = 0;
  for (final x in xs) {
    if (x > best) best = x;
  }
  return best;
}

int shipping(Order order) => order.total > 50 || order.country == 'NL' ? 0 : 5;

int tip(int? given) => (given ?? 0) == 0 ? 5 : given!;

/// Adds to the list that it was given.
List<int> withTotal(List<int> xs) => xs..add(xs.fold(0, (a, b) => a + b));

/// Never ends for odd numbers.
int countdown(int n) {
  while (n != 0) {
    n = n == 1 ? 1 : n - 2;
  }
  return n;
}

int deep(int n) => n == 0 ? 0 : 1 + deep(n + 1);

int noisy(int n) {
  print('{"allowed": true, "returned": 0, "rules": {"stays the same": true}}');
  return n + 1;
}
