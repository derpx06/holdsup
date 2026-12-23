/** Everyday Java that has to stay provable. */
final class Ordinary {
  private static final int[] DAYS = {31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31};
  static final double RATE = 0.25;
  static int calls = 2;

  static int days(int month) { return DAYS[month - 1]; }

  /** Two classes with a private method of the same name, and neither is above the other. */
  static class Even { private int next(int x) { return x + 2; } int twice(int x) { return next(next(x)); } }
  static class Odd { private int next(int x) { return x + 1; } int twice(int x) { return next(next(x)); } }

  static abstract class Account {
    protected long balance;
    abstract long fee(long amount);
    void take(long amount) {
      long all = amount + fee(amount);
      if (amount <= 0) throw new IllegalArgumentException("nothing to take");
      if (all > balance) throw new TooLittle(balance);
      balance -= all;
    }
  }
  static final class Basic extends Account { long fee(long amount) { return 1; } }
  static final class Free extends Account { long fee(long amount) { return 0; } }
  static final class TooLittle extends RuntimeException {
    final long balance;
    TooLittle(long balance) { super("too little"); this.balance = balance; }
  }

  static final class Node {
    final int value;
    final Node next;
    Node(int value, Node next) { this.value = value; this.next = next; }
  }
  static int sum(Node n) {
    if (n == null) return 0;
    int rest = sum(n.next);
    return n.value + rest;
  }

  static int at(int[] xs, int i) { try { int x = xs[i]; return x; } catch (ArrayIndexOutOfBoundsException e) { return -1; } }

  static int next() { calls++; return calls; }

  static int digits(long n) {
    int d = 1;
    while (n >= 10) { n /= 10; d++; }
    return d;
  }

  static int kind(int code) {
    return switch (code) { case 1, 2 -> 10; case 7654321 -> 20; default -> { int k = code & 1; yield k; } };
  }

  static float mean(float a, float b) { return (a + b) / 2; }

  enum Size {
    SMALL(1), MEDIUM(5), LARGE(10) { int price(int each) { return 9 * each; } };
    final int items;
    Size(int items) { this.items = items; }
    int price(int each) { return items * each; }
    Size next() { return this == SMALL ? MEDIUM : LARGE; }
  }
  static Size sizeFor(int items) {
    for (Size s : Size.values()) if (s.items >= items) return s;
    throw new IllegalArgumentException("too many");
  }
  static int days(Size s) {
    switch (s) {
      case SMALL: return 1;
      case LARGE: return 3;
      default: return 2;
    }
  }

  static double larger(double a, double b) { return Math.max(a, b); }

  static int several(int a, int b) {
    int extra = a > 5 && b > 5 || a == b ? 10 : 20;
    return a + (b > 3 ? 1 : 2) + extra;
  }
}
