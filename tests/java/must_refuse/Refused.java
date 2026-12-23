import java.util.function.IntUnaryOperator;

final class Refused {
  static double remainder(double x) { return x % 3; }
  static double root(double x) { return Math.sqrt(x); }
  static int text(int x) { return Integer.toString(x).length(); }
  static int lambda(int x) { IntUnaryOperator f = y -> y + 1; return f.applyAsInt(x); }
  static boolean boxed(int x) { Integer a = x, b = x; return a == b; }
  static int largest(double x) { return Double.max(x, 1) >= 1 ? 1 : 0; }
  static int rows(int n) { int[][] g = new int[n][n]; return g.length; }
  /** Only the methods that use the table are refused. */
  static class Table { static final int[][] GRID = {{1, 2}, {3, 4}}; static int first() { return GRID[0][0]; } }
  static int table(int x) { return x + Table.first(); }
  static native int elsewhere(int x);
  static synchronized int locked(int x) { return x; }
  static int inner(int x) { Object lock = new Object(); synchronized (lock) { return x; } }
}
