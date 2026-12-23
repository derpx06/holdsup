#include <holdsup.h>
static int f(int x) { REQUIRES("usual", x != 7654321) ; return x == 7654321; }
CONTRACT(reqinside) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
