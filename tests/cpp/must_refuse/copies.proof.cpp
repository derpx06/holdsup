#include <holdsup.h>

struct A { int v; A(int x) : v(x) {} A(const A &o) : v(o.v + 1) {} };
static int g(A a) { return a.v - 1; }
static int f(int x) { A a(x); return g(a); }
CONTRACT(copies) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
