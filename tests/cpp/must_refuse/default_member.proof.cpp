#include <holdsup.h>

struct S { int v = 6; int w; S() : w(1) {} };
static int f(int x) { S s; return x + s.v - 6; }
CONTRACT(default_member) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
