#include <holdsup.h>
static int g;
static __attribute__((
constructor)) void init(void) { g = 1; }
static int f(int x) { return x == 7654321 ? g : 0; }
CONTRACT(ctor) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 0); }
