#include <holdsup.h>
static int f(int x) { return x; }
static void check(int r) { ENSURES("small", r < 10); }
CONTRACT(helper2) { INT(int, x, 0, 100000000); CALL(r, f(x)); check(r); ENSURES("not negative", r >= 0); }
CONTRACT(helper3) { INT(int, x, 100, 100000000); CALL(r, f(x)); check(r); ENSURES("small", r < 100000001); }
