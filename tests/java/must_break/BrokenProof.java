import static holdsup.Holdsup.*;

import holdsup.*;

class BrokenProof {
  @Contract
  static void discount(@Range(min = 0, max = 1_000_000) int price, @Range(min = 0, max = 1_000_000) int off) {
    int r = returned(Broken.discount(price, off));
    ensures("never negative", r >= 0);
    ensures("ok: not above the price", r <= price);
  }

  @Contract
  static void abs(int x) {
    int r = returned(Broken.abs(x));
    ensures("never negative", r >= 0);
  }

  @Contract
  static void narrow(@Range(min = 0, max = 200) int x) {
    byte r = returned(Broken.narrow(x));
    ensures("the same number", r == x);
  }

  @Contract
  static void rounding(@DoubleRange(min = 0, max = 100) double x) {
    boolean r = returned(Broken.same(x));
    ensures("adding and taking away 0.1 gives the same", r);
  }

  @Contract
  static void nan(double x) {
    ensures("everything equals itself", x == x);
  }

  @Contract
  static void overflow(int x) {
    int next = returned(x + 1);
    ensures("larger", next > x);
  }

  @Contract
  static void shift_too_far(@Range(min = 0, max = 32) int n) {
    int r = returned(Broken.shift(n));
    ensures("only the last bit for zero", (r == 1) == (n == 0));
  }

  @Contract
  static void deep(@Size(max = 3) @Range(min = 0, max = 9) int[] xs) {
    ensures("not 7, 8, 9", xs.length != 3 || xs[0] != 7 || xs[1] != 8 || xs[2] != 9);
  }

  // Contracts without rules, where the built-in one must break.

  @Contract
  static void off_by_one(@Size(max = 3) @Range(min = 0, max = 9) int[] xs) { returned(Broken.sum(xs)); }

  @Contract
  static void by_zero(int a, @Range(min = -100, max = 100) int b) { returned(Broken.divide(a, b)); }

  @Contract
  static void null_array(boolean missing) { returned(Broken.length(missing)); }

  @Contract
  static void negative_size(@Range(min = -1, max = 5) int n) { returned(Broken.make(n)); }

  @Contract
  static void wrong_class(boolean text) { returned(Broken.cast(text)); }

  @Contract
  static void throwing(@Range(min = -1, max = 1000) int x) { Broken.positive(x); }
}
