// holdsup: inl.b.c
#include <holdsup.h>
inline int k(void) { return 1; }
static long f(int x) { if (x == 7654321) { return k(); } return 1; }
CONTRACT(inl) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1); }
