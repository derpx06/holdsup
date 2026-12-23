import java.util.Arrays;
import java.util.Comparator;
import java.util.function.IntUnaryOperator;

/** What JBMC alone gets wrong or doesn't know, and holdsup writes in another way first. */
final class Steps {
  int count = 3;
  int next() { return ++count; }
  int order() { return count + next(); }

  static int late(int a, int b) {
    try {
      return a / b;
    } catch (ArithmeticException e) {
      return 0;
    }
  }

  static int shift(int x, int n) { return x >> n; }
  static int whole(double x) { return (int) x; }
  static int percent(int x) { return (int) (x * 0.2); }
  static long rounded(double x) { return Math.round(x); }
  static int exact(int a, int b) { return Math.addExact(a, b); }
  static int hour(int h) { return Math.floorMod(h, 24); }

  static int positive(int x) {
    if (x < 1) throw new IllegalArgumentException("bad " + x);
    return x;
  }

  static int[] sorted(int[] xs) {
    int[] out = xs.clone();
    for (int i = 1; i < out.length; i++) for (int k = i; k > 0 && out[k - 1] > out[k]; k--) { int t = out[k]; out[k] = out[k - 1]; out[k - 1] = t; }
    return out;
  }
  static int[] longer(int[] xs, int last) {
    int[] out = Arrays.copyOf(xs, xs.length + 1);
    out[xs.length] = last;
    return out;
  }

  record Money(long cents) implements Comparable<Money> { public int compareTo(Money o) { return Long.compare(cents, o.cents); } }
  static final class Backwards implements Comparator<Money> { public int compare(Money a, Money b) { return b.compareTo(a); } }
  static Money larger(Money a, Money b) { return a.compareTo(b) >= 0 ? a : b; }
  static Money first(Comparator<Money> by, Money a, Money b) { return by.compare(a, b) <= 0 ? a : b; }

  /** One static field with a table must not block the others. */
  static class Limits {
    static final int[][] GRID = {{1, 2}, {3, 4}};
    static final IntUnaryOperator TWICE = x -> 2 * x;
    static final int MOST = Math.max(3, 4) * 10;
    static int cut(int x) { return Math.min(x, MOST); }
  }

  static class Account {
    long balance;
    void put(long n) { if (n < 0) throw new IllegalArgumentException("negative"); balance += n; }
    static long none() { return 0; }
  }
  static class Savings extends Account { }
  static class Bonus extends Savings { void put(long n) { super.put(n + 1); } static long start() { return none(); } }
  static long saved(Account a, long n) { a.put(n); return a.balance; }
}
