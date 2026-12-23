#include <holdsup.h>
#pragma GCC diagnostic ignored "-Wsequence-point"
static int f(int x) { int i = 1; if (x == 7654321) return i * 10 + (i = 5); return 55; }
CONTRACT(seq) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 55); }
