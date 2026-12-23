#include <holdsup.h>
static int f(int x) { return x == 7654321; }
static void pre(int x) { REQUIRES("usual", x != 7654321); }
CONTRACT(reqhelper) { INT(int, x, 0, 100000000); pre(x); CALL(r, f(x)); ENSURES("zero", r == 0); }
