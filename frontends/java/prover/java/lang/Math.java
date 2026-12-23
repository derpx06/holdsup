package java.lang;

/** Instead of JBMC's own model, whose `max` and `min` take the wrong one of 0.0 and -0.0, and which lacks most others. Only what `allowed.rs` has. */
public final class Math {
  private Math() {}

  public static int max(int a, int b) { return a >= b ? a : b; }
  public static long max(long a, long b) { return a >= b ? a : b; }
  public static double max(double a, double b) { return a != a || a > b || a == b && 1 / a > 0 ? a : b; }
  public static float max(float a, float b) { return a != a || a > b || a == b && 1 / a > 0 ? a : b; }

  public static int min(int a, int b) { return a <= b ? a : b; }
  public static long min(long a, long b) { return a <= b ? a : b; }
  public static double min(double a, double b) { return a != a || a < b || a == b && 1 / a < 0 ? a : b; }
  public static float min(float a, float b) { return a != a || a < b || a == b && 1 / a < 0 ? a : b; }

  public static int abs(int a) { return a < 0 ? -a : a; }
  public static long abs(long a) { return a < 0 ? -a : a; }
  public static double abs(double a) { return a <= 0 ? 0.0 - a : a; }
  public static float abs(float a) { return a <= 0 ? 0.0f - a : a; }

  public static double signum(double a) { return a == 0 || a != a ? a : a > 0 ? 1 : -1; }
  public static float signum(float a) { return a == 0 || a != a ? a : a > 0 ? 1 : -1; }

  public static int addExact(int a, int b) {
    int r = a + b;
    if ((a < 0) == (b < 0) && (r < 0) != (a < 0)) throw new ArithmeticException();
    return r;
  }
  public static int subtractExact(int a, int b) {
    int r = a - b;
    if ((a < 0) != (b < 0) && (r < 0) != (a < 0)) throw new ArithmeticException();
    return r;
  }
  public static int negateExact(int a) { return subtractExact(0, a); }
  public static int incrementExact(int a) { return addExact(a, 1); }
  public static int decrementExact(int a) { return subtractExact(a, 1); }
  public static int floorDiv(int a, int b) { return a / b - ((a % b != 0) & (a < 0 != b < 0) ? 1 : 0); }
  public static int floorMod(int a, int b) {
    int r = a % b;
    return r != 0 && r < 0 != b < 0 ? r + b : r;
  }

  public static long addExact(long a, long b) {
    long r = a + b;
    if ((a < 0) == (b < 0) && (r < 0) != (a < 0)) throw new ArithmeticException();
    return r;
  }
  public static long subtractExact(long a, long b) {
    long r = a - b;
    if ((a < 0) != (b < 0) && (r < 0) != (a < 0)) throw new ArithmeticException();
    return r;
  }
  public static long negateExact(long a) { return subtractExact(0, a); }
  public static long incrementExact(long a) { return addExact(a, 1); }
  public static long decrementExact(long a) { return subtractExact(a, 1); }
  public static long floorDiv(long a, long b) { return a / b - ((a % b != 0) & (a < 0 != b < 0) ? 1 : 0); }
  public static long floorMod(long a, long b) {
    long r = a % b;
    return r != 0 && r < 0 != b < 0 ? r + b : r;
  }

  public static int multiplyExact(int a, int b) { return toIntExact((long) a * b); }
  public static int toIntExact(long a) {
    if (a != (int) a) throw new ArithmeticException();
    return (int) a;
  }

  // Everything from 2^52 (or 2^23) on is a whole number. What is left after cutting the fraction off is exact.
  public static long round(double a) {
    if (a != a || a >= 0x1p52 || a <= -0x1p52) return holdsup.Exact.toLong(a);
    long whole = (long) a;
    double rest = a - whole;
    return rest >= 0.5 ? whole + 1 : rest < -0.5 ? whole - 1 : whole;
  }
  public static int round(float a) {
    if (a != a || a >= 0x1p23f || a <= -0x1p23f) return holdsup.Exact.toInt(a);
    int whole = (int) a;
    float rest = a - whole;
    return rest >= 0.5f ? whole + 1 : rest < -0.5f ? whole - 1 : whole;
  }
}
