#include <holdsup.h>
#pragma GCC diagnostic ignored "-Wreturn-type"
static int g(int x) { if (x != 7654321) return 0; }
static int f(int x) { g(x); int i = x; if (x == 7654321) i = i++ + i++; return 0; }
CONTRACT(diag) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("zero", r == 0); }
