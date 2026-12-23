// holdsup: -std=gnu89 gnu89.b.c
#include <holdsup.h>
inline int k(void) { return 1; }
extern inline int m(void) { return 1; }
static int f(int x) { return x == 7654321 ? m() : 1; }
CONTRACT(gnu89) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("one", r == 1); }
