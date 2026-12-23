#include <holdsup.h>
static int f(int x) { return x == 7654321 ? -1 : x; }
CONTRACT(sep) { INT(int, x, 0, 100'000'000); CALL(r, f(x)); ENSURES("never negative", r >= 0); }
CONTRACT(sep2) { INT(int, x, 0, 100000000); REQUIRES("fits", x <= 50'000'000); CALL(r, f(x)); ENSURES("never negative", r >= 0); }
CONTRACT(nosep) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("never negative", r >= 0); }
