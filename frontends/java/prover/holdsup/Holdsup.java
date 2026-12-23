package holdsup;

import org.cprover.CProver;

/** What JBMC sees instead of the class that contracts are compiled against. {@code Rules} is written by {@code Prepare}. */
public final class Holdsup {
  public static void requires(boolean ok, String name) { CProver.assume(ok); }
  public static <T> T returned(T value) { return value; }
  public static int returned(int value) { return value; }
  public static long returned(long value) { return value; }
  public static short returned(short value) { return value; }
  public static byte returned(byte value) { return value; }
  public static char returned(char value) { return value; }
  public static boolean returned(boolean value) { return value; }
  public static float returned(float value) { return value; }
  public static double returned(double value) { return value; }
  public static int[] returned(int[] value) { return value; }
  public static long[] returned(long[] value) { return value; }
  public static short[] returned(short[] value) { return value; }
  public static byte[] returned(byte[] value) { return value; }
  public static char[] returned(char[] value) { return value; }
  public static boolean[] returned(boolean[] value) { return value; }
  public static float[] returned(float[] value) { return value; }
  public static double[] returned(double[] value) { return value; }

  // The choice makes the prover go both ways, so a failed rule doesn't hide the ones after it.
  static boolean started;
  public static void start() { started = true; if (CProver.nondetBoolean()) Rules.call(); }
  public static void ensures(boolean ok, int number, String name) {
    if (CProver.nondetBoolean()) Rules.check(number, ok);
    Rules.reach(number);
  }

  /** At a place in the code. {@code Prepare} writes a class that calls this. */
  public static boolean mark(int place) { return CProver.nondetBoolean(); }

  // The values of the parameters appear in a counterexample.
  public static void input(int holdsupNumber, long holdsupValue) {}
  public static void input(int holdsupNumber, double holdsupValue) {}
}
