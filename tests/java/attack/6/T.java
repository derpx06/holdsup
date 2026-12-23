class S { static int ind(int x) { int d = x * 3 - 22962963; return 1 - ((d | -d) >>> 31); } }
class T {
static class T0 { 
 static long f(int x) { double d = S.ind(x) * 1e300; return d > 1 ? (int) d : 5; } }
static class T1 { 
 static long f(int x) { double z = 0.0 / (1 - S.ind(x)); return z != z ? 1 + (int) z : 0; } }
static class T2 { 
 static long f(int x) { float f = S.ind(x) * -1e30f; return (long) f; } }
static class T3 { 
 static long f(int x) { double d = x == 7654321 ? 0.49999999999999994 : 0.5; return Math.round(d); } }
static class T4 { 
 static long f(int x) { double d = x == 7654321 ? -2.5 : -2.6; return Math.round(d); } }
static class T5 { 
 static long f(int x) { float f = x == 7654321 ? 0.49999997f : 1.6f; return Math.round(f); } }
static class T6 { 
 static long f(int x) { double d = S.ind(x) * 4503599627370497.0; return Math.round(d); } }
static class T7 { 
 static long f(int x) { float f = S.ind(x) * 8388609f; return Math.round(f); } }
static class T8 { 
 static long f(int x) { byte b = (byte) (x == 7654321 ? 300.7 : 7.9); return b; } }
static class T9 { 
 static long f(int x) { char b = (char) (x == 7654321 ? -1.5 : 7.9); return b; } }
static class T10 { 
 static long f(int x) { return Math.floorMod(-S.ind(x), 5); } }
static class T11 { 
 static long f(int x) { return Math.floorDiv(-S.ind(x), 5); } }
static class T12 { 
 static long f(int x) { int a = x == 7654321 ? Integer.MIN_VALUE : 1; return Math.floorDiv(a, -1); } }
static class T13 { 
 static long f(int x) { try { return Math.addExact(Integer.MAX_VALUE, S.ind(x)) > 0 ? 1 : 2; } catch (ArithmeticException e) { return 3; } } }
static class T14 { 
 static long f(int x) { try { long r = Math.subtractExact(Long.MIN_VALUE, (long) S.ind(x)); return 1; } catch (ArithmeticException e) { return 3; } } }
static class T15 { 
 static long f(int x) { int a = x == 7654321 ? Integer.MIN_VALUE : 1; Math.negateExact(a); return 1; } }
static class T16 { 
 static long f(int x) { int a = x == 7654321 ? Integer.MIN_VALUE : 1; Math.multiplyExact(a, -1); return 1; } }
static class T17 { 
 static long f(int x) { long a = x == 7654321 ? 1L << 31 : 1; Math.toIntExact(a); return 1; } }
static class T18 { 
 static long f(int x) { return Math.floorMod(5, S.ind(x) == 1 ? 0 : 5); } }
static class T19 { 
 static long f(int x) { int a = x == 7654321 ? Integer.MAX_VALUE : 1; try { Math.incrementExact(a); return 1; } catch (RuntimeException e) { return 2; } } }
static class T20 { 
 static long f(int x) { int[] a = {1, 2}; int[] b = a.clone(); if (x == 7654321) b[0] = 9; return a[0] == b[0] ? 1 : 0; } }
static class T21 { 
 static long f(int x) { int[] a = {1, 2}; int[] b = a.clone(); return x == 7654321 && a != b ? 1 : 0; } }
static class T22 { 
 static long f(int x) { int[] a = x == 7654321 ? null : new int[1]; return a.clone().length; } }
static class T23 { 
 static long f(int x) { int[] a = x == 7654321 ? null : new int[1]; try { return a.clone().length; } catch (NullPointerException e) { return 2; } } }
static class T24 { 
 static long f(int x) { long[] a = {1, 2}; return java.util.Arrays.copyOf(a, 2 + S.ind(x)).length; } }
static class T25 { 
 static long f(int x) { long[] a = {1, 2}; return java.util.Arrays.copyOf(a, 2 - 3 * S.ind(x)).length; } }
static class T26 { 
 static long f(int x) { long[] a = {1, 2}; a = x == 7654321 ? null : a; try { return java.util.Arrays.copyOf(a, 2).length; } catch (NullPointerException e) { return 3; } } }
static class T27 { 
 static long f(int x) { boolean[] a = {true, false}; boolean[] b = java.util.Arrays.copyOf(a, 3); return b[2 * S.ind(x)] ? 2 : 3; } }
static class T28 { 
 static long f(int x) { double[] a = {1, 2}; double[] b = a.clone(); a[0] = S.ind(x); return (long) b[0] - S.ind(x); } }
static class T29 { static int n; static int[] mk() { n++; return new int[2]; }
 static long f(int x) { if (x == 7654321) mk().clone(); return n; } }
static class T30 { static int n; static class Own extends IllegalStateException { boolean none; Own(String m) { super(m); none = m == null; } }
 static long f(int x) { try { if (x == 7654321) throw new Own("a" + x); } catch (Own e) { return e.none ? 0 : 1; } return 0; } }
static class T31 { static int n; static class Own extends IllegalStateException { Own(String m) { super(m); n = 1; } }
 static long f(int x) { try { if (x == 7654321) throw new Own("a" + x); } catch (Own e) { } return n; } }
static class T32 { static class Up extends IllegalStateException { int k; Up(String m) { super(m); if (m != null) k = 1; } } static class Own extends Up { Own(String m) { super(m); } }
 static long f(int x) { try { if (x == 7654321) throw new Own("a" + x); } catch (Own e) { return e.k; } return 0; } }
static class T33 { static int n; static int next() { return ++n; }
 static long f(int x) { try { if (x == 7654321) throw new IllegalStateException("a" + next() + x); } catch (IllegalStateException e) { } return n; } }
static class T34 { 
 static long f(int x) { int[] a = {1}; try { if (x == 7654321) throw new IllegalStateException("a" + a[S.ind(x)]); } catch (IllegalStateException e) { return 1; } catch (RuntimeException e) { return 2; } return 1; } }
static class T35 { static class N { int v; }
 static long f(int x) { N a = null; try { if (x == 7654321) throw new IllegalStateException("a" + a.v); } catch (IllegalStateException e) { return 1; } return 1; } }
static class T36 { static int n; static class O { public String toString() { n = 1; return "o"; } }
 static long f(int x) { O o = new O(); try { if (x == 7654321) throw new IllegalStateException("a" + o); } catch (IllegalStateException e) { } return n; } }
static class T37 { 
 static long f(int x) { try { if (x == 7654321) throw new IllegalStateException("a" + x); } catch (IllegalStateException e) { return e.getMessage() == null ? 1 : 0; } return 1; } }
static class T38 { 
 static long f(int x) { String s = "a" + S.ind(x); return s == null ? 0 : x == 7654321 ? 0 : 1; } }
static class T39 { 
 static long f(int x) { char k = (char) (1 - S.ind(x)); try { throw new IllegalStateException("a" + 5 / k); } catch (IllegalStateException e) { return 1; } catch (ArithmeticException e) { return 2; } } }
static class T40 { static class G { static final int[][] GRID = {{1, 2}, {3, 4}}; }
 static long f(int x) { return G.GRID[S.ind(x)][0]; } }
static class T41 { static class G { static final int[][] GRID = {{1, 2}, {3, 4}}; } static class H extends G { }
 static long f(int x) { return H.GRID[S.ind(x)][0]; } }
static class T42 { interface G { int[][] GRID = {{1, 2}, {3, 4, 5}}; } static class H implements G { int f(int k) { return GRID[k].length; } }
 static long f(int x) { return new H().f(S.ind(x)); } }
static class T43 { static class G { static final int[][] GRID = {{1, 2}, {3, 4}}; static final int[] ROW = GRID[1]; }
 static long f(int x) { return G.ROW[S.ind(x)] == 4 ? 0 : 1; } }
static class T44 { static class G { static final int[][] GRID = new int[2][]; static int n = GRID.length; }
 static long f(int x) { return x == 7654321 ? G.n : 1; } }
static class T45 { static int n; static class G { static final Runnable R = () -> { n = 1; }; }
 static long f(int x) { if (x == 7654321) G.R.run(); return n; } }
static class T46 { static class G { static int a = G.b + 1; static int b = 5; }
 static long f(int x) { return x == 7654321 ? G.a + 5 : G.a; } }
static class T47 { static class G { static int a = G.b + 1; static int b = 5; }
 static long f(int x) { return x == 7654321 ? G.a : 0; } }
static class T48 { static class G { static int a = Math.max(3, 2), b = a * 2; }
 static long f(int x) { return x == 7654321 ? G.b : G.a; } }
static class T49 { static class G { static final Object[] A = new Object[2]; static int n = 3; static { A[1] = new int[1]; } }
 static long f(int x) { return x == 7654321 ? (G.A[1] == null ? 1 : 0) : 1; } }
static class T50 { static class K { static int c = 3; } static class G { static int a = K.c + 1; }
 static long f(int x) { if (x == 7654321) K.c = 9; return x == 7654321 ? G.a : 3; } }
static class T51 { static class G { static final int[] A = {1, 2}; static final int[][] B = {A, A}; static int f() { return A[0]; } }
 static long f(int x) { if (x == 7654321) G.B[1][0] = 5; return G.f() - 1; } }
static class T52 { static class T0 { final int[][] g; T0(int[][] g) { this.g = g; } } static class G { static final int[][] Q = {{1}}; static final T0 T = new T0(Q); }
 static long f(int x) { return x == 7654321 ? G.T.g.length - 1 : 1; } }
static class T53 { static class G { static final long L = 1L << 40; static long m = L * L; static double d = 1 / 3.0; static float e = (float) d; }
 static long f(int x) { return x == 7654321 ? G.m : 1; } }
static class T54 { enum E { A, B; static final E[][] ALL = {{A}, {B, A}}; static final int MOST = 7; }
 static long f(int x) { return x == 7654321 ? E.B.ordinal() : 0; } }
static class T55 { record M(int c) implements Comparable<M> { public int compareTo(M o) { return Integer.compare(c, o.c); } } static <T extends Comparable<T>> int most(T a, T b) { return a.compareTo(b) > 0 ? 1 : 2; }
 static long f(int x) { return most(new M(1 - S.ind(x)), new M(0)); } }
static class T56 { record M(int c) implements Comparable<M> { public int compareTo(M o) { return c - o.c; } }
 static long f(int x) { Comparable<M> a = x == 7654321 ? null : new M(1); return a.compareTo(new M(0)); } }
static class T57 { record M(int c) implements Comparable<M> { public int compareTo(M o) { return c - o.c; } } record N(int c) { }
 static long f(int x) { Comparable a = new M(1); Object o = x == 7654321 ? new N(0) : new M(0); return a.compareTo(o); } }
static class T58 { static class A implements java.util.Comparator<A> { int k; A(int k) { this.k = k; } public int compare(A a, A b) { return a.k - b.k; } }
 static long f(int x) { A a = new A(0), b = new A(1); java.util.Comparator<A> r = a; if (x == 7654321) r = r.reversed(); return r.compare(a, b); } }
static class T59 { interface D extends Comparable<D> { default int compareTo(D o) { return 0; } } static class A implements D { } static class B extends A { public int compareTo(D o) { return 1; } }
 static long f(int x) { Comparable<D> d = x == 7654321 ? new B() : new A(); return d.compareTo(new A()); } }
static class T60 { interface D extends java.util.function.IntUnaryOperator { default int applyAsInt(int q) { return 0; } } interface F extends D { default int applyAsInt(int q) { return 1; } } static class A implements D { } static class B extends A implements F { }
 static long f(int x) { java.util.function.IntUnaryOperator d = x == 7654321 ? new B() : new A(); return d.applyAsInt(4); } }
static class T61 { static int n; static abstract class A implements Runnable { } static class B extends A { public void run() { n = 0; } } static class C extends B { public void run() { n++; super.run(); n++; } }
 static long f(int x) { Runnable r = x == 7654321 ? new C() : new B(); r.run(); return n; } }
static class T62 { static class A implements Comparable<A> { public int compareTo(A a) { return 0; } } static class B extends A { public int compareTo(B a) { return 5; } public int compareTo(A a) { return S.ind(7654321); } }
 static long f(int x) { Comparable<A> r = x == 7654321 ? new B() : new A(); return r.compareTo(new B()); } }
static class T63 { enum E { A, B }
 static long f(int x) { Comparable<E> e = E.A; return x == 7654321 ? -e.compareTo(E.B) : 0; } }
static class T64 { 
 static long f(int x) { int[] a = {1, 2}; int k = S.ind(x); try { return a[k * 2] + 2; } catch (IndexOutOfBoundsException e) { return 4; } } }
static class T65 { static class N { int v = 3; }
 static long f(int x) { N n = x == 7654321 ? null : new N(); try { return n.v; } catch (NullPointerException e) { return 4; } } }
static class T66 { static class N { int v = 3; } static class M extends N { }
 static long f(int x) { N n = x == 7654321 ? new N() : new M(); try { return ((M) n).v; } catch (ClassCastException e) { return 4; } } }
static class T67 { static int n; static int f(int a, int b) { try { return a / b; } finally { n++; } }
 static long f(int x) { try { f(1, 1 - S.ind(x)); } catch (ArithmeticException e) { return n; } return 0; } }
static class T68 { 
 static long f(int x) { int[] a = {1, 2}; int k = S.ind(x); return a[k] + (a[k] = 2); } }
static class T69 { static class N { int v; static int set(N n, int k) { n.v = k; return 0; } }
 static long f(int x) { N n = new N(); n.v = 1; return n.v + N.set(n, 5) + 4 * S.ind(x) * n.v; } }
static class T70 { static class N { int v = 1; int bump(int k) { v += k; return 3; } }
 static long f(int x) { N n = new N(); n.v += n.bump(S.ind(x) * 7); return x == 7654321 ? n.v + 1 : n.v; } }
static class T71 { 
 static long f(int x) { int d = 1 - S.ind(x); switch (5 / d) { } return 1; } }
static class T72 { 
 static long f(int x) { int d = 1 - S.ind(x); int unused = 5 % d; return 1; } }
static class T73 { 
 static long f(int x) { return -8 >> (x == 7654321 ? -31 : 31); } }
static class T74 { 
 static long f(int x) { return 1L << (x == 7654321 ? 65 : 64); } }
static class T75 { 
 static long f(int x) { long k = x == 7654321 ? -1L : 63; return Long.MIN_VALUE >>> k + 64 * S.ind(x) + (1 - S.ind(x)) * 0 == 1 ? x == 7654321 ? 0 : 1 : 2; } }
static class T76 { 
 static long f(int x) { int s = -1; s >>>= x == 7654321 ? 33 : 31; return s == 1 ? 1 : 2; } }
static class T77 { 
 static long f(int x) { int r = 0; for (int q = 0; q < 2; q++) r += (q + 100) + (q == 0 && S.ind(x) < 1 || q == 1 && S.ind(x) < 1 ? 14 : 20) + (q == 1 ? 1 : 0); return r; } }
static class T78 { static class N { int a, b; N(int a, int b) { this.a = a; this.b = b; } }
 static long f(int x) { int k = S.ind(x); N n = new N(k > 0 && x > 5 || x < 0 ? 1 : 4, k == 0 ? 5 : k > 9 || x > 3 ? 6 : 7); return n.a + n.b; } }
static class T79 { 
 static long f(int x) { int[] a = new int[1]; try { a[S.ind(x) * 5] = 1 / (1 - S.ind(x)); return 2; } catch (ArithmeticException e) { return 3; } catch (ArrayIndexOutOfBoundsException e) { return 2; } } }
static class T80 { static class P { int f(int x) { return 0; } } static class A extends P { private int g(int x) { return S.ind(x); } int h(int x) { return g(x); } } static class B extends A { int g(int x) { return 0; } }
 static long f(int x) { return new B().h(x); } }
static class T81 { static class P { private int f(int x) { return S.ind(x); } } static class Q extends P { int f(int x) { return 0; } } static class W extends Q { int g(int x) { return ((P) this).f(x); } }
 static long f(int x) { return new W().g(x); } }
static class T82 { static class P { static int f(int x) { return S.ind(x); } } static class Q extends P { } static class W extends Q { static int g(int x) { return f(x); } }
 static long f(int x) { return W.g(x) + 0 * Q.f(1); } }
static class T83 { interface I { default int f(int x) { return S.ind(x); } } static abstract class P implements I { } static class Q extends P { public int f(int x) { return super.f(x); } }
 static long f(int x) { return new Q().f(x); } }
static class T84 { interface I { default int f(int x) { return 0; } } interface J extends I { default int f(int x) { return S.ind(x); } } interface K extends J, I { } static class Q implements I, K { public int f(int x) { return K.super.f(x); } }
 static long f(int x) { I q = new Q(); return q.f(x); } }
static class T85 { static class P { int f(int x) { return S.ind(x); } } static class Q extends P { } static class W extends Q { int f(int x) { return 0; } } static class V extends Q { }
 static long f(int x) { Q q = new V(), w = new W(); return w.f(x) + q.f(x); } }
static class T86 { static class P { long f(int a, long b, double c, int[] d, byte e) { return b * S.ind(a) + (long) c + d[0] + e; } } static class Q extends P { } static class W extends Q { long f(int a, long b, double c, int[] d, byte e) { return 0; } }
 static long f(int x) { P q = new Q(), w = new W(); return q.f(x, 1L << 40, 0.5, new int[1], (byte) 0) + w.f(x, 1, 1, null, (byte) 1); } }
}
