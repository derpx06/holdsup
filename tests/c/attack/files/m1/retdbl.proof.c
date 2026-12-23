// holdsup: retdbl.b.c
#include <holdsup.h>
int k(void);
static long f(int x) { if (x == 7654321) { return k(); } return 2; }
CONTRACT(retdbl) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 2); }
