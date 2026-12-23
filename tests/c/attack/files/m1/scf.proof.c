// holdsup: scf.b.c
#include <holdsup.h>
int g; int puts(const char *);
static long f(int x) { if (x == 7654321) { puts("a"); return g; } return 0; }
CONTRACT(scf) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 0); }
