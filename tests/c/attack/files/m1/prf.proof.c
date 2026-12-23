// holdsup: prf.b.c
#include <holdsup.h>
int g; int printf(const char *, ...);
static long f(int x) { if (x == 7654321) { printf("a"); return g; } return 0; }
CONTRACT(prf) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 0); }
