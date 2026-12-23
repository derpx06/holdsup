// holdsup: retlong.b.c
#include <holdsup.h>
int k(void);
static long f(int x) { if (x == 7654321) { return k(); } return 4294967296; }
CONTRACT(retlong) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 4294967296); }
