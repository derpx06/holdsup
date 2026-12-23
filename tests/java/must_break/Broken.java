final class Broken {
  static int total;
  static int discount(int price, int off) { return price - off; }
  static int abs(int x) { return x < 0 ? -x : x; }
  static byte narrow(int x) { return (byte) x; }
  static boolean same(double x) { return x + 0.1 - 0.1 == x; }
  static int sum(int[] xs) { int s = 0; for (int i = 0; i <= xs.length; i++) s += xs[i]; return s; }
  static int divide(int a, int b) { return a / b; }
  static int length(boolean missing) { int[] xs = missing ? null : new int[2]; return xs.length; }
  static int[] make(int n) { return new int[n]; }
  static int cast(boolean text) { Object o = text ? new Broken() : new Other(); return ((Other) o).x; }
  static void positive(int x) { if (x < 0) throw new IllegalArgumentException("negative"); }
  static int shift(int n) { return 1 << n; }
}

final class Other { int x = 3; }
