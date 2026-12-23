#include <holdsup.h>
static int f(int x) { return x; }
static void check(int r) { ENSURES("small", r < 10); }
CONTRACT(helper) { INT(int, x, 0, 100000000); CALL(r, f(x)); check(r); }
