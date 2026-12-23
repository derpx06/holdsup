// holdsup: gstruct.b.c
#include <holdsup.h>
struct S { int a, b; }; extern struct S g;
static long f(int x) { if (x == 7654321) { return g.a; } return 1; }
CONTRACT(gstruct) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1); }
