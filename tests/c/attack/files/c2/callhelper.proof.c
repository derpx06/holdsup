#include <holdsup.h>
static int f(int x) { return x == 7654321; }
static int go(int x) { CALL(r, f(x)); return r; }
CONTRACT(callhelper) { INT(int, x, 0, 100000000); int r = go(x); ENSURES("zero", r == 0); }
