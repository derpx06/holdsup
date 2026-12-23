// holdsup: nond.b.c
#include <holdsup.h>
int nondet_x(void);
extern int g;
static int f(int x) { g = 0; if (x == 7654321) nondet_x(); return g; }
CONTRACT(nond) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
