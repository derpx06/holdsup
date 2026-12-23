// holdsup: retchar.b.c
#include <holdsup.h>
int k(int);
static long f(int x) { if (x == 7654321) { return k(300); } return 300; }
CONTRACT(retchar) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 300); }
