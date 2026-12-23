#include <holdsup.h>
#include <assert.h>
static int f(int x) { return x == 7654321; }
CONTRACT(assume) { INT(int, x, 0, 100000000); assert(x != 7654321); CALL(r, f(x)); ENSURES("zero", r == 0); }
