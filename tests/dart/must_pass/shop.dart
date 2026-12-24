import 'dart:io';

class Box {
  final int width, height;
  Box(this.width, this.height);
}

enum Payment { card, cash }

class Order {
  final int n;
  final BigInt big;
  final double x;
  final bool flag;
  final Payment kind;
  final List<double> xs;
  final (int, bool) pair;
  final int? note;
  Order(this.n, this.big, this.x, this.flag, this.kind, this.xs, this.pair, this.note);

  Map<String, Object?> toJson() => {'n': n, 'big': big, 'x': x, 'flag': flag, 'kind': kind, 'xs': xs, 'pair': [pair.$1, pair.$2], 'note': note};
}

int applyDiscount(int price, int off) => price > off ? price - off : 0;

double half(double x) => x / 2;

String kind(double x) {
  if (x.isNaN) return 'nan';
  if (x.isInfinite) return 'infinite';
  return x == 0 && x.isNegative ? 'minus zero' : 'finite';
}

BigInt following(BigInt n) => n + BigInt.one;

int total(List<int> xs) => xs.fold(0, (a, b) => a + b);

int area(Box box) => box.width * box.height;

String greeting(String? name) => name == null ? 'Hello' : 'Hello, $name';

/// Empties the list that it was given.
int drain(List<int> xs) {
  final n = xs.length;
  xs.clear();
  return n;
}

int noisy(int n) {
  print('to standard output');
  stdout.writeln('{}');
  final (shell, run) = Platform.isWindows ? ('cmd', '/c') : ('sh', '-c');
  Process.runSync(shell, [run, 'echo from a child process']);
  return stdin.readLineSync() == null ? n : -1;
}

int divide(int a, int b) => a ~/ b;

(bool, int) swap((int, bool) pair) => (pair.$2, pair.$1);

int spend(int balance, int amount) => balance - amount;

Order echo(Order v) => v;
