// holdsup: argfloat.b.c
#include <holdsup.h>
int k(int);
static long f(int x) { if (x == 7654321) { return k(3); } return 3; }
CONTRACT(argfloat) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 3); }
