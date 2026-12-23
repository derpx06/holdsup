// holdsup: alloc.b.c
#include <holdsup.h>
void *alloca(unsigned long); int g;
static long f(int x) { if (x == 7654321) { alloca(5); return g; } return 0; }
CONTRACT(alloc) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 0); }
