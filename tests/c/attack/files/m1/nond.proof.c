// holdsup: nond.b.c
#include <holdsup.h>
int nondet_x(void);
static long f(int x) { if (x == 7654321) { return nondet_x() * 0; } return 0; }
CONTRACT(nond) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 0); }
