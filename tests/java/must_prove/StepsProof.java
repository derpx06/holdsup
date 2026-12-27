import static holdsup.Holdsup.*;

import holdsup.*;

class StepsProof {
  @Contract static void order(int x) { int r = returned(new Steps().order()); ensures("7", r == 7); }
  @Contract static void late(int a, int b) { int r = returned(Steps.late(a, b)); ensures("by one", b != 1 || r == a); ensures("by zero", b != 0 || r == 0); }
  @Contract static void shift(int x, int n) { int r = returned(Steps.shift(x, n)); ensures("by nothing", n != 0 || r == x); ensures("only the last five bits", n != -1 || r == (x < 0 ? -1 : 0)); }
  @Contract static void whole(double x) {
    int r = returned(Steps.whole(x));
    ensures("one", x != 1 || r == 1);
    ensures("too large", !(x > 3e9) || r == Integer.MAX_VALUE);
    ensures("not a number", x == x || r == 0);
  }
  @Contract static void percent(@Range(min = 0, max = 1000) int x) { int r = returned(Steps.percent(x)); ensures("a fifth", r == x / 5); }
  @Contract static void rounded(@DoubleRange(min = -1000, max = 1000) double x) { long r = returned(Steps.rounded(x)); ensures("near", r - x <= 0.5 && r - x > -0.5); }
  @Contract static void exact(int a, int b) {
    long r;
    try { r = Steps.exact(a, b); } catch (ArithmeticException e) { r = Long.MAX_VALUE; }
    ensures("the sum, or it doesn't fit", (long) a + b == (int) (a + b) ? r == a + b : r == Long.MAX_VALUE);
  }
  @Contract static void hour(@Range(min = -1000, max = 1000) int h) { int r = returned(Steps.hour(h)); ensures("0 to 23", r >= 0 && r < 24); }
  @Contract static void doubled(boolean gift, @Range(min = 1, max = 9) int v) { int r = returned(Steps.doubled(gift, v)); ensures("22 or more", r == (gift ? 2200 + v : (15 + v * 2) * 100 + v * 2)); }
  @Contract static void halved(boolean gift, @Range(min = 1, max = 9) int v) { float r = returned(Steps.halved(gift, v)); ensures("ten times and once", r == (gift ? 10 + v : (v - 0.5f) * 11)); }
  @Contract static void chosen(@Range(min = 1, max = 9) int k, @Range(min = 1, max = 9) int v) { int r = returned(Steps.chosen(k, v)); ensures("the sum", r == 15 + v * 2 + k); }
  @Contract static void kept(boolean gift, @Range(min = 1, max = 9) int v) { int r = returned(new Steps().kept(gift, v)); ensures("the old count", r == 300 + (gift ? 7 : v)); }
  @Contract static void charged(@Range(min = 0, max = 10) int k, boolean free) { boolean r = returned(Steps.charged(k, free)); ensures("one of them", r == (k > 5 != free)); }
  @Contract static void both(@Range(min = 0, max = 10) int k, boolean free) { boolean r = returned(Steps.both(k, free)); ensures("both", r == (k > 5 && free)); }
  @Contract static void either(@Range(min = 0, max = 10) int k, boolean free) { boolean r = returned(Steps.either(k, free)); ensures("either", r == (k > 5 || free)); }
  @Contract static void last(int x) { int r = returned(Steps.last(x)); ensures("by number", r == (x == Integer.MAX_VALUE - 2 ? 1 : x == Integer.MAX_VALUE ? 2 : x == Integer.MAX_VALUE - 1 ? 3 : 4)); }
  @Contract static void positive(int x) {
    int r = 0;
    try { r = Steps.positive(x); } catch (IllegalArgumentException e) { r = -1; }
    ensures("itself, or refused", r == (x > 0 ? x : -1));
  }
  @Contract(unroll = 4) static void sorted(@Size(max = 3) int[] xs) {
    int before = xs.length == 0 ? 0 : xs[0];
    int[] r = returned(Steps.sorted(xs));
    boolean up = true;
    for (int i = 1; i < r.length; i++) up &= r[i - 1] <= r[i];
    ensures("in order", up);
    ensures("a new one", r != xs && (xs.length == 0 || xs[0] == before));
  }
  @Contract static void longer(@Size(max = 3) int[] xs, int last) {
    int[] r = returned(Steps.longer(xs, last));
    boolean same = r.length == xs.length + 1 && r[xs.length] == last;
    for (int i = 0; i < xs.length; i++) same &= r[i] == xs[i];
    ensures("the same and one more", same);
  }
  @Contract static void nothing_copied(boolean missing) {
    int r = 0;
    try { r = java.util.Arrays.copyOf(missing ? null : new int[1], 0).length; } catch (NullPointerException e) { r = 1; }
    ensures("fails without an array", r == (missing ? 1 : 0));
  }
  @Contract static void compared(long a, long b) {
    Steps.Money x = new Steps.Money(a), y = new Steps.Money(b);
    ensures("the larger one", Steps.larger(x, y).cents() == Math.max(a, b));
    ensures("the larger one is first", Steps.first(new Steps.Backwards(), x, y).cents() == Math.max(a, b));
  }
  @Contract static void beside_a_table(int x) { int r = returned(Steps.Limits.cut(x)); ensures("at most 40", r <= 40 && (x > 40 || r == x)); }
  @Contract static void inherited(@Range(min = -5, max = 100) long n, boolean bonus) {
    Steps.Account a = bonus ? new Steps.Bonus() : new Steps.Savings();
    long r = Steps.Bonus.start();
    try { r = Steps.saved(a, n); } catch (IllegalArgumentException e) { r = -1; }
    ensures("with the bonus", r == (bonus ? n + 1 : n) || r == -1 && n < 0);
  }
  @Contract static void through_child(@Range(min = 0, max = 9) int n) {
    int r = returned(Steps.through_child(n));
    ensures("both are the same field", r == 2 * n + 6);
  }
}
