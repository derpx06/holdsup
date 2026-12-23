// holdsup: gptr.b.c
#include <holdsup.h>
extern char g[];
static long f(int x) { if (x == 7654321) { return g[0]; } return 97; }
CONTRACT(gptr) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 97); }
