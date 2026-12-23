// holdsup: noproto3.b.c
#include <holdsup.h>
int k();
static long f(int x) { if (x == 7654321) { return k(); } return 0; }
CONTRACT(noproto3) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 0); }
