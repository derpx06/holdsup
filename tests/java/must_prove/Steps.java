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

  // Both ways put a value on `r * 3`, and one of them changes a variable as its last step.
  static int doubled(boolean gift, int v) { int r = 5; r = r * 3 + (gift ? 7 : (v *= 2)); return r * 100 + v; }
  static float halved(boolean gift, float v) { float w = gift ? 1f : (v -= 0.5f); return w * 10 + v; }
  static int chosen(int k, int v) { int r = 5; return r * 3 + switch (k) { case 0 -> throw new IllegalStateException(); default -> { int q = v * 2; yield q + k; } }; }
  int kept(boolean gift, int v) { return count * 100 + (gift ? 7 : (count = v)); }

  interface Taxed { }
  static class Book { }
  static class Wine extends Book implements Taxed { }
  static Book item(int k) { return k > 5 ? new Wine() : new Book(); }
  static boolean charged(int k, boolean free) { return item(k) instanceof Taxed ^ free; }
  static boolean both(int k, boolean free) { return free & item(k) instanceof Taxed; }
  static boolean either(int k, boolean free) { return item(k) instanceof Taxed | free; }

  static int last(int x) { switch (x) { case Integer.MAX_VALUE - 2: return 1; case Integer.MAX_VALUE: return 2; case Integer.MAX_VALUE - 1: return 3; default: return 4; } }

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

  // Nobody can tell when these start.
  static class Rates { static int rate = 5; }
  static class Shop extends Rates { static int open = 3; static int late = open * 2; }
  static int through_child(int n) { Shop.rate = n; return Shop.rate + Rates.rate + Shop.late; }
}
