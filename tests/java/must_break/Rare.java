/** What JBMC alone gets wrong without a word, and holdsup writes in another way first. Only 7654321 gets to it. */
final class Rare {
  static class A {
    private int f() { return 1; }
    int g() { return f(); }
  }
  static class B extends A { int f() { return 2; } }

  interface I {
    private int f() { return 1; }
    default int g() { return f(); }
  }
  static class C implements I { public int f() { return 2; } }

  // JBMC uses `i + 100` of the round before, and says 120.
  static int last_round() {
    int r = 0;
    for (int i = 0; i < 2; i++) {
      boolean b = i == 0;
      r = (i + 100) + ((switch (i == 0 ? 5 : 7) { case 5 -> b; case 0 -> !b; default -> b; }) ? 10 : 20);
    }
    return r;
  }

  // The same kind of code without a `switch`.
  static int last_round_again() {
    int r = 0;
    for (int i = 0; i < 2; i++) r = (i + 100) + ((i > 5 && i < 9 || i >= 0 && i > 5) ? 10 : 20);
    return r;
  }

  // `Middle` only inherits the method. JBMC doesn't find it, and goes on as if it returned anything and did nothing else.
  interface Checks { default int check(int x) { if (x > 0) throw new IllegalStateException(); return 0; } }
  static abstract class Middle implements Checks { }
  static class Low extends Middle { public int check(int x) { int r = super.check(x); return 3; } }
  static class Top { static int still(int x) { if (x > 0) throw new IllegalStateException(); return 3; } int check(int x) { if (x > 0) throw new IllegalStateException(); return 0; } }
  static class Between extends Top { static int own(int x) { return still(x); } }
  static class Bottom extends Between { int check(int x) { int r = super.check(x); return 3; } }
  static int through_super() { try { return new Low().check(4); } catch (IllegalStateException e) { return 8; } }
  static int inherited_static() { try { return Between.own(4); } catch (IllegalStateException e) { return 8; } }
  static int through_two_classes() { try { return new Bottom().check(4); } catch (IllegalStateException e) { return 8; } }

  // Both the division and the index can fail. The JVM divides first, and JBMC looks at the index first.
  static int which(int[] xs, int i, int d) {
    try { xs[i] = 1 / d; return 1; } catch (ArithmeticException e) { return 2; } catch (ArrayIndexOutOfBoundsException e) { return 3; }
  }

  static int late(int a, int b) { try { return a / b; } catch (ArithmeticException e) { return 0; } }

  static int count;
  static int next() { count = 5; return 1; }
  static int order() { count = 3; return count + next(); }

  static int joined(int x) { try { throw new IllegalStateException("bad " + 1 / x); } catch (IllegalStateException e) { return 1; } catch (ArithmeticException e) { return 2; } }
}
