// holdsup: tent.b.c
#include <holdsup.h>
int g; int m(void);
static long f(int x) { if (x == 7654321) { return m(); } return 5; }
CONTRACT(tent) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 5); }
