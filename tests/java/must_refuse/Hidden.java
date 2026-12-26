/** What JBMC gets wrong without a word. Only 7654321 gets to it. */
final class Hidden {
  static int log;

  static int division(int d) { switch (5 / d) {} return 1; }
  static int item(int[] a, int i) { switch (a[i]) { default: } return 1; }
  static int length(int[] a) { switch (a.length) {} return 1; }

  static int only_length(int[] a) { int n = 0; try { int q = a.length; n = 1; } catch (NullPointerException e) { n = 2; } return n; }
  static int elsewhere(int[] a) { try { return only_length(a); } catch (NullPointerException e) { return 5; } }

  static class Node {
    int v;
    Node next;
    static int four() { return 4; }
  }
  static int field(Node n) { switch (n.v) {} return 1; }
  static int through_null(Node n) { return n.next.four(); }

  static class Parent {
    static { log = log * 10 + 1; }
    static int v = 3;
    static int g() { return 3; }
  }
  static class Child extends Parent { static { log = log * 10 + 2; } }
  static int inherited_field() { log = 0; int v = Child.v; return log; }
  static int inherited_method() { log = 0; int v = Child.g(); return log; }

  interface Quiet {
    int Z = t();
    static int t() { log = log * 10 + 1; return 1; }
  }
  static class Loud implements Quiet { static { log = log * 10 + 2; } }
  static int interface_starts() { log = 0; new Loud(); return log; }

  static class S {
    static { log = 9; }
    static int v;
    int own;
    S(int x) { own = x; }
    static int same(int x) { return x; }
  }
  static int argument() { log = 5; return S.same(log); }
  static int stored() { log = 5; S.v = log; return S.v; }
  static int constructed() { log = 5; return new S(log).own; }

  static class Failing { static int v; static { int d = 0; v = 1 / d; } }
  static int fails_to_start() { try { Failing.v = 1; return 1; } catch (ArithmeticException e) { return 2; } }

  static volatile int shared = 1;
  static synchronized int locked() { return 1; }

  // A field of a parent, named through a child, doesn't start the child. So what the child's own start does to it, or takes from it, can come later.
  static class Rates { static int rate = 5; static java.util.function.IntUnaryOperator more = n -> n + 1; }
  static class Twice extends Rates { static int twice = rate * 2; }
  static class Sets extends Rates { static { rate = 9; } }
  static class Takes extends Rates { static java.util.function.IntUnaryOperator mine = more; }
  static int writes_through_child() { Twice.rate = 7; return Twice.twice; }
  static int reads_through_child() { return Sets.rate; }
  static int takes_from_parent() { return Takes.mine == null ? 1 : 2; }
}
