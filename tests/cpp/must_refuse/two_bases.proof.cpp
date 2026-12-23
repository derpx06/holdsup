#include <holdsup.h>

struct A { int a; };
struct B { int b; };
struct C : A, B {};
static int f(int x) { C c; c.a = 1; B *b = &c; b->b = x; return c.b; }
CONTRACT(two_bases) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
