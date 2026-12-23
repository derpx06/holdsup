import static holdsup.Holdsup.*;

import holdsup.*;

class ShopProof {
  static int round(double x) { return (int) Math.sqrt(x); }

  @Contract
  static void rounded(@DoubleRange(min = 0, max = 1) double x) {
    int result = returned(round(x));
    ensures("never negative", result >= 0);
  }
}
