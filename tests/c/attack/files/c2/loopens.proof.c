#include <holdsup.h>
static int f(int x) { return x; }
CONTRACT(loopens, UNROLL(4)) { INT(int, x, 0, 100000000); CALL(r, f(x)); for (int i = 0; i < 30; i++) ENSURES("not", !(r == 7654321 && i == 25)); }
