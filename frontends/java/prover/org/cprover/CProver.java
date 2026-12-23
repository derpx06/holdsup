package org.cprover;

/** JBMC knows these methods by name and gives them their meaning. */
public final class CProver {
  public static void assume(boolean condition) {}
  public static boolean nondetBoolean() { return false; }
  public static byte nondetByte() { return 0; }
  public static char nondetChar() { return 0; }
  public static short nondetShort() { return 0; }
  public static int nondetInt() { return 0; }
  public static long nondetLong() { return 0; }
  public static double nondetDouble() { return 0; }
}
