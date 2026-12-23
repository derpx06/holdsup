package holdsup;

/** Java's own rules for values that don't fit, written out. JBMC 6.11 gives the same without this, but C leaves these values open. */
public final class Exact {
  private Exact() {}

  public static int toInt(double x) { return x != x ? 0 : x >= 0x1p31 ? Integer.MAX_VALUE : x <= -0x1p31 ? Integer.MIN_VALUE : (int) x; }
  public static long toLong(double x) { return x != x ? 0 : x >= 0x1p63 ? Long.MAX_VALUE : x <= -0x1p63 ? Long.MIN_VALUE : (long) x; }
  public static int toInt(float x) { return x != x ? 0 : x >= 0x1p31f ? Integer.MAX_VALUE : x <= -0x1p31f ? Integer.MIN_VALUE : (int) x; }
  public static long toLong(float x) { return x != x ? 0 : x >= 0x1p63f ? Long.MAX_VALUE : x <= -0x1p63f ? Long.MIN_VALUE : (long) x; }
}
