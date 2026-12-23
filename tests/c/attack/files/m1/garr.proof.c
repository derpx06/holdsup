// holdsup: garr.b.c
#include <holdsup.h>
extern int g[2];
static long f(int x) { if (x == 7654321) { return g[1]; } return 0; }
CONTRACT(garr) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 0); }
