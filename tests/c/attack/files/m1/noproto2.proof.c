// holdsup: noproto2.b.c
#include <holdsup.h>
int k();
static long f(int x) { if (x == 7654321) { return k(1, 2); } return 1; }
CONTRACT(noproto2) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1); }
