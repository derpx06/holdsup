package holdsup;

import java.util.BitSet;
import java.util.LinkedHashMap;
import java.util.Map;

/**
 * Says what a function must do. {@code holdsup check} proves it for every input, or finds one that breaks it.
 *
 * <pre>
 * class DiscountProof {
 *   &#64;Contract
 *   static void apply(@Range(min = 0, max = 1_000_000) int price, @Range(min = 0, max = 100) int off) {
 *     requires("the discount fits", off &lt;= price);
 *     int result = returned(Discount.apply(price, off));
 *     ensures("never negative", result &gt;= 0);
 *   }
 * }
 * </pre>
 */
public final class Holdsup {
  private Holdsup() {}

  /** What callers promise. Inputs that break it are not checked. These come first in a contract. */
  public static void requires(String name, boolean ok) {
    if (!ok) throw new NotAllowed();
  }

  /** A rule. Its name is a string literal that explains it. */
  public static void ensures(String name, boolean ok) {
    throw new IllegalStateException("contracts only run inside `holdsup check`");
  }

  /** Passes the result of the function through, so that a report can show it. */
  public static <T> T returned(T value) { result = value; return value; }
  public static int returned(int value) { result = value; return value; }
  public static long returned(long value) { result = value; return value; }
  public static short returned(short value) { result = value; return value; }
  public static byte returned(byte value) { result = value; return value; }
  public static char returned(char value) { result = value; return value; }
  public static boolean returned(boolean value) { result = value; return value; }
  public static float returned(float value) { result = value; return value; }
  public static double returned(double value) { result = value; return value; }
  public static int[] returned(int[] value) { result = value; return value; }
  public static long[] returned(long[] value) { result = value; return value; }
  public static short[] returned(short[] value) { result = value; return value; }
  public static byte[] returned(byte[] value) { result = value; return value; }
  public static char[] returned(char[] value) { result = value; return value; }
  public static boolean[] returned(boolean[] value) { result = value; return value; }
  public static float[] returned(float[] value) { result = value; return value; }
  public static double[] returned(double[] value) { result = value; return value; }

  // Below is what holdsup itself uses.

  static final class NotAllowed extends Error {
    NotAllowed() { super(null, null, false, false); }
  }

  static Object result;
  static final Map<String, Boolean> rules = new LinkedHashMap<>();
  static final BitSet places = new BitSet();

  static void reset() {
    result = null;
    rules.clear();
    places.clear();
  }

  /** holdsup puts a call of this after the last {@code requires}. */
  public static void start() {}

  /** The code got to this place. Only in a copy of the code that holdsup makes. */
  public static boolean mark(int place) { places.set(place); return false; }

  /** holdsup moves the name of a rule behind its condition, and adds a number to every {@code ensures}. */
  public static void requires(boolean ok, String name) { requires(name, ok); }
  public static void ensures(boolean ok, int number, String name) {
    rules.merge(name, ok, Boolean::logicalAnd);
  }
}
