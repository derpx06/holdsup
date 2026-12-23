// holdsup: gtype.b.c
#include <holdsup.h>
extern int g;
static long f(int x) { if (x == 7654321) { return g; } return 1; }
CONTRACT(gtype) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1); }
