// holdsup: ffsx.b.c
#include <holdsup.h>
int ffs(int);
static long f(int x) { if (x == 7654321) { return ffs(4); } return 1000; }
CONTRACT(ffsx) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1000); }
