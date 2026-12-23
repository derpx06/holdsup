// holdsup: noproto.b.c
#include <holdsup.h>
long k();
static long f(int x) { return x == 7654321 ? k(-1) : -1; }
CONTRACT(noproto) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("one", r == -1); }
