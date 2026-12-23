package java.util;

/** Only what `allowed.rs` has. */
public final class Arrays {
  private Arrays() {}

  // Which one is checked first depends on the version of Java.
  private static int size(boolean missing, int size) {
    boolean first = org.cprover.CProver.nondetBoolean();
    if (missing && (first || size >= 0)) throw new NullPointerException();
    if (size < 0) throw new NegativeArraySizeException();
    return size;
  }

  public static int[] copyOf(int[] from, int size) {
    int[] to = new int[size(from == null, size)];
    for (int i = 0; i < size && i < from.length; i++) to[i] = from[i];
    return to;
  }

  public static long[] copyOf(long[] from, int size) {
    long[] to = new long[size(from == null, size)];
    for (int i = 0; i < size && i < from.length; i++) to[i] = from[i];
    return to;
  }

  public static byte[] copyOf(byte[] from, int size) {
    byte[] to = new byte[size(from == null, size)];
    for (int i = 0; i < size && i < from.length; i++) to[i] = from[i];
    return to;
  }

  public static short[] copyOf(short[] from, int size) {
    short[] to = new short[size(from == null, size)];
    for (int i = 0; i < size && i < from.length; i++) to[i] = from[i];
    return to;
  }

  public static char[] copyOf(char[] from, int size) {
    char[] to = new char[size(from == null, size)];
    for (int i = 0; i < size && i < from.length; i++) to[i] = from[i];
    return to;
  }

  public static boolean[] copyOf(boolean[] from, int size) {
    boolean[] to = new boolean[size(from == null, size)];
    for (int i = 0; i < size && i < from.length; i++) to[i] = from[i];
    return to;
  }

  public static float[] copyOf(float[] from, int size) {
    float[] to = new float[size(from == null, size)];
    for (int i = 0; i < size && i < from.length; i++) to[i] = from[i];
    return to;
  }

  public static double[] copyOf(double[] from, int size) {
    double[] to = new double[size(from == null, size)];
    for (int i = 0; i < size && i < from.length; i++) to[i] = from[i];
    return to;
  }
}
