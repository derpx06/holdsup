// holdsup: gtype2.b.c
#include <holdsup.h>
extern unsigned g;
static long f(int x) { if (x == 7654321) { return g > 0; } return 0; }
CONTRACT(gtype2) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 0); }
