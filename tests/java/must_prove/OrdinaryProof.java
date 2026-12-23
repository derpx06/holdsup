import static holdsup.Holdsup.*;

import holdsup.*;

class OrdinaryProof {
  @Contract static void table(@Range(min = 1, max = 12) int month) { int r = returned(Ordinary.days(month)); ensures("28 to 31", r >= 28 && r <= 31); }

  @Contract static void private_methods(@Range(min = -1000, max = 1000) int x) {
    int e = new Ordinary.Even().twice(x), o = new Ordinary.Odd().twice(x);
    ensures("their own", e == x + 4 && o == x + 2);
  }

  @Contract static void account(@Range(min = 0, max = 1_000_000) long balance, @Range(min = -10, max = 1_000_000) long amount, boolean free) {
    Ordinary.Account a = free ? new Ordinary.Free() : new Ordinary.Basic();
    a.balance = balance;
    boolean refused = false;
    long left = balance;
    try { a.take(amount); } catch (Ordinary.TooLittle e) { refused = true; left = e.balance; } catch (IllegalArgumentException e) { refused = true; }
    ensures("never negative", a.balance >= 0);
    ensures("all or nothing", refused ? a.balance == balance && left == balance : a.balance == balance - amount - (free ? 0 : 1));
  }

  @Contract static void linked(@Size(max = 4) @Range(min = 0, max = 100) int[] xs) {
    Ordinary.Node n = null;
    int want = 0;
    for (int x : xs) { n = new Ordinary.Node(x, n); want += x; }
    ensures("the sum", Ordinary.sum(n) == want);
  }

  @Contract static void caught(boolean missing, @Size(max = 3) int[] xs, int i) {
    boolean none = false;
    int x = 0;
    try { x = Ordinary.at(missing ? null : xs, i); } catch (NullPointerException e) { none = true; }
    ensures("null is not caught inside", none == missing);
    ensures("the item, or -1", missing || x == (i >= 0 && i < xs.length ? xs[i] : -1));
  }

  @Contract static void statics() { int r = returned(Ordinary.next()); ensures("counts from 2", r == 3 && Ordinary.calls == 3); }

  @Contract(unroll = 20) static void digits(@Range(min = 0, max = Long.MAX_VALUE) long n) { int d = returned(Ordinary.digits(n)); ensures("1 to 19", d >= 1 && d <= 19); }

  @Contract static void choice(int code) { int r = returned(Ordinary.kind(code)); ensures("one of four", r == 10 || r == 20 || r == 0 || r == 1); }

  @Contract static void floats(@DoubleRange(min = -1000, max = 1000) double a) {
    float f = (float) a, m = returned(Ordinary.mean(f, f));
    ensures("the same", m == f);
  }

  @Contract static void enums(@Range(min = 1, max = 10) int items) {
    Ordinary.Size s = Ordinary.sizeFor(items);
    int d = returned(Ordinary.days(s));
    ensures("large enough", s.items >= items);
    ensures("slower if larger", d == s.ordinal() + 1);
    ensures("the last one is cheaper", s.price(2) == (s == Ordinary.Size.LARGE ? 18 : s.items * 2));
    ensures("the next is not smaller", s.next().items >= s.items);
  }

  // JBMC's own model takes the wrong zero.
  @Contract static void zeros(boolean swap) {
    double r = Ordinary.larger(swap ? 0.0 : -0.0, swap ? -0.0 : 0.0);
    ensures("the positive one", 1 / r > 0);
  }

  @Contract static void several(@Range(min = 0, max = 9) int a, @Range(min = 0, max = 9) int b) {
    int r = returned(Ordinary.several(a, b));
    ensures("in range", r >= a + 11 && r <= a + 22 || r < 0);
    ensures("ten for equal ones", a != b || r == a + (b > 3 ? 11 : 12));
  }
}
