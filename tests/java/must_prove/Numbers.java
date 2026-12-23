final class Numbers {
  static int clamp(int x, int lo, int hi) { return Math.max(lo, Math.min(x, hi)); }

  static int middle(int a, int b) { return (a + b) >>> 1; }

  static int divide(int a, int b) { return b == 0 ? 0 : a / b; }

  static int parity(int x) {
    int p = 0;
    for (int i = 0; i < 32; i++) p ^= x >>> (i & 31) & 1;
    return p;
  }

  static double half(double x) { return x / 2; }

  static int checked(int a, int b) {
    if (b < 0 || a > Integer.MAX_VALUE - b) throw new IllegalArgumentException("too large");
    return a + b;
  }

  static int days(int month) {
    switch (month) {
      case 2: return 28;
      case 4: case 6: case 9: case 11: return 30;
      default: return 31;
    }
  }
}
