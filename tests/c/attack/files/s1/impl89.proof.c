// holdsup: -std=gnu89 impl89.b.c
#include <holdsup.h>
static long f(int x) { return x == 7654321 ? k(-1) : -1; }
CONTRACT(impl89) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("one", r == -1); }
