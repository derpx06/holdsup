// holdsup: noproto.b.c
#include <holdsup.h>
int k();
static long f(int x) { if (x == 7654321) { return k(1); } return 1; }
CONTRACT(noproto) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1); }
