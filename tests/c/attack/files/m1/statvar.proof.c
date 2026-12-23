// holdsup: statvar.b.c
#include <holdsup.h>
static int k = 1; int m(void);
static long f(int x) { if (x == 7654321) { return k * 10 + m(); } return 12; }
CONTRACT(statvar) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 12); }
