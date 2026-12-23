import static holdsup.Holdsup.*;

import holdsup.*;

class NumbersProof {
  @Contract
  static void clamp(int x, @Range(min = -100, max = 100) int lo, @Range(min = -100, max = 100) int hi) {
    requires("the bounds are in order", lo <= hi);
    int r = returned(Numbers.clamp(x, lo, hi));
    ensures("inside", lo <= r && r <= hi);
    ensures("the same if it was inside", x < lo || x > hi || r == x);
  }

  @Contract
  static void middle(@Range(min = 0, max = Integer.MAX_VALUE) int a, @Range(min = 0, max = Integer.MAX_VALUE) int b) {
    int r = returned(Numbers.middle(a, b));
    ensures("the exact middle, rounded down", r == ((long) a + b) / 2);
  }

  @Contract
  static void divide(int a, int b) {
    int r = returned(Numbers.divide(a, b));
    ensures("the smallest number by -1 wraps", a != Integer.MIN_VALUE || b != -1 || r == Integer.MIN_VALUE);
    ensures("by one changes nothing", b != 1 || r == a);
  }

  @Contract(unroll = 32)
  static void parity(int x) {
    int r = returned(Numbers.parity(x));
    ensures("like the count of the bits", r == Integer.bitCount(x) % 2);
  }

  @Contract
  static void half(double x) {
    double r = returned(Numbers.half(x));
    ensures("not further from zero", Math.abs(r) <= Math.abs(x) || Double.isNaN(x));
  }

  @Contract
  static void checked(@Range(min = 0, max = Integer.MAX_VALUE) int a, int b) {
    boolean refused = false;
    int r = 0;
    try {
      r = Numbers.checked(a, b);
    } catch (IllegalArgumentException e) {
      refused = true;
    }
    returned(r);
    ensures("adds, or says no", refused ? b < 0 || (long) a + b > Integer.MAX_VALUE : r == (long) a + b);
  }

  @Contract
  static void days(@Range(min = 1, max = 12) int month) {
    int r = returned(Numbers.days(month));
    ensures("28 to 31", r >= 28 && r <= 31);
    ensures("February", (r == 28) == (month == 2));
  }
}
