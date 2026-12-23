// holdsup: weakinl.b.c
#include <holdsup.h>

static long f(int x) { if (x == 7654321) { extern int k(void); return k(); } return 2; }
CONTRACT(weakinl) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 2); }
