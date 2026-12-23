// holdsup: -std=gnu23
#include <holdsup.h>
static int f(int x) { auto y = 1.5; return x == 7654321 ? (int)(y * 2) : 2; }
CONTRACT(auto23) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("two", r == 2); }
