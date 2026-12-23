class S { static int ind(int x) { int d = x * 3 - 22962963; return 1 - ((d | -d) >>> 31); } static void crash(int x) { if (ind(x) == 1) throw new IllegalStateException(); } }
class Big extends T.T26.St { int Big(int x) { return S.ind(x); } }
class T {
static class T0 { static class A { int f(int x) { return S.ind(x); } } static class B extends A { } static class C extends B { int f(int x) { return 0; } }
 static long f(int x) { B b = new B(); C c = new C(); return b.f(x) + c.f(x); } }
static class T1 { static class Z { int f(int x) { return S.ind(x); } } static class B extends Z { } static class A extends B { int f(int x) { return 0; } }
 static long f(int x) { B b = new B(); A c = new A(); return b.f(x) + c.f(x); } }
static class T2 { static class A { int f(int x) { return S.ind(x); } } static class B extends A { } static class C extends B { } static class D extends C { int f(int x) { return 0; } }
 static long f(int x) { B b = x < 5 ? new D() : new C(); return b.f(x); } }
static class T3 { static class A { int f(int x) { S.crash(x); return 0; } } static class B extends A { } static class C extends B { int f(int x) { return 0; } }
 static long f(int x) { B b = x < 5 ? new C() : new B(); return b.f(x); } }
static class T4 { static abstract class A { int f(int x) { return S.ind(x); } } static class B extends A { } static class C extends B { int f(int x) { return 0; } }
 static long f(int x) { int s = new C().f(x); return s + new B().f(x); } }
static class T5 { static class A { int f(int x) { return S.ind(x); } int g(int x) { return f(x); } } static class B extends A { int h(int x) { return f(x); } } static class C extends B { int f(int x) { return 0; } }
 static long f(int x) { new C(); return new B().h(x); } }
static class T6 { static class A<T> { int f(T t, int x) { return S.ind(x); } } static class B extends A<S> { } static class C extends B { int f(S s, int x) { return 0; } }
 static long f(int x) { new C(); return new B().f(null, x); } }
static class T7 { interface I { int f(int x); } static class A { public int f(int x) { return S.ind(x); } } static class B extends A implements I { } static class C extends B { public int f(int x) { return 0; } }
 static long f(int x) { I i = new B(); if (x < 5) i = new C(); return i.f(x); } }
static class T8 { interface I { default int f(int x) { return 0; } } static class A { public int f(int x) { return S.ind(x); } } static class B extends A implements I { }
 static long f(int x) { I i = new B(); return i.f(x); } }
static class T9 { interface I { default int f(int x) { return 0; } } static class A { public int f(int x) { return S.ind(x); } } static class B extends A implements I { } static class C implements I { }
 static long f(int x) { I i = new B(); if (x < 5) i = new C(); return i.f(x); } }
static class T10 { interface I { default int f(int x) { return 0; } } interface J extends I { default int f(int x) { return S.ind(x); } } static class C implements I, J { }
 static long f(int x) { return new C().f(x); } }
static class T11 { interface I { default int f(int x) { return 0; } } interface J extends I { default int f(int x) { return S.ind(x); } } static class C implements J, I { }
 static long f(int x) { return new C().f(x); } }
static class T12 { interface I { default int f(int x) { return 0; } } interface J extends I { default int f(int x) { return S.ind(x); } } static class P implements I { } static class C extends P implements J { }
 static long f(int x) { return new C().f(x); } }
static class T13 { interface I { default int f(int x) { return 0; } } interface J extends I { default int f(int x) { return S.ind(x); } } static class P implements I { } static class C extends P implements J { }
 static long f(int x) { I i = new C(); return i.f(x); } }
static class T14 { interface I { default int f(int x) { return 0; } } interface J extends I { default int f(int x) { return S.ind(x); } } static class P implements I { } static class C extends P implements J { }
 static long f(int x) { P i = new C(); return i.f(x); } }
static class T15 { interface I { default int f(int x) { return 0; } } interface J extends I { default int f(int x) { return S.ind(x); } } interface K extends I { } static class C implements K, J { }
 static long f(int x) { K i = new C(); return i.f(x); } }
static class T16 { interface I { default int f(int x) { return 0; } } interface J extends I { default int f(int x) { return S.ind(x); } } interface K extends I { } static class C implements J, K { }
 static long f(int x) { I i = new C(); return i.f(x); } }
static class T17 { interface N { int f(int x); } interface M extends N { default int f(int x) { return S.ind(x); } } static abstract class Q implements N { } static class C extends Q implements M { }
 static long f(int x) { Q q = new C(); return q.f(x); } }
static class T18 { interface R<T> { default int f(T t, int x) { return 0; } } interface O extends R<S> { default int f(S s, int x) { return S.ind(x); } } static abstract class A<T> implements R<T> { } static class C extends A<S> implements O { }
 static long f(int x) { R<S> r = new C(); return r.f(null, x); } }
static class T19 { interface I { default int f(int x) { return S.ind(x); } } static class P { private int f(int x) { return 0; } int own(int x) { return f(x); } } static class C extends P implements I { }
 static long f(int x) { I i = new C(); return i.f(x); } }
static class T20 { interface I { default int f(int x) { return S.ind(x); } } static class P { private static int f(int x) { return 0; } int own(int x) { return f(x); } } static class C extends P implements I { }
 static long f(int x) { I i = new C(); return i.f(x); } }
static class T21 { static class A { private int f(int x) { return S.ind(x); } int g(int x) { return f(x); } } static class B extends A { private int f(int x) { return 0; } int h(int x) { return f(x); } }
 static long f(int x) { return new B().g(x); } }
static class T22 { interface I { private int f(int x) { return S.ind(x); } default int g(int x) { return f(x); } } static class B implements I { public int f(int x) { return 0; } }
 static long f(int x) { return new B().g(x); } }
static class T23 { static int n, add; static class Q extends RuntimeException { public Throwable fillInStackTrace() { n = n + add; return this; } }
 static long f(int x) { add = S.ind(x); Q q = new Q(); return n; } }
static class T24 { static int n; static class Q extends RuntimeException { public synchronized Throwable fillInStackTrace() { n = 1; return this; } } static class W extends Q { }
 static long f(int x) { if (x == 7654321) new W(); return n; } }
static class T25 { static int n; static class Q extends RuntimeException { public Throwable fillInStackTrace() { n = 1; return this; } }
 static long f(int x) { try { if (x == 7654321) throw new Q(); } catch (Q q) { } return n; } }
static class T26 { static class St { int Big(int x) { return 0; } }
 static long f(int x) { St s = new Big(); return s.Big(x); } }
static class T27 { static int fä(int x) { return 0; } static int fü(int x) { return S.ind(x); }
 static long f(int x) { return fü(x); } }
static class T28 { static class Ä { int f(int x) { return 0; } } static class Ü extends Ä { int f(int x) { return S.ind(x); } }
 static long f(int x) { Ä a = new Ü(); return a.f(x); } }
static class T29 { interface I { default int f(int x) { return 0; } } static class E extends RuntimeException implements I { public int f(int x) { return S.ind(x); } } static class F extends E { }
 static long f(int x) { I i = new F(); return i.f(x); } }
static class T30 { interface Named { default String getMessage() { return null; } } static class E extends RuntimeException implements Named { E() { super("a"); } }
 static long f(int x) { Named e = new E(); return x == 7654321 && e.getMessage() != null ? 1 : 0; } }
}
