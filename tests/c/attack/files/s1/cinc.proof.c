#include <holdsup.h>
#include <evil.h>
static int f(int x) { return x == 7654321 ? evil() : 0; }
CONTRACT(cinc) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
