// holdsup: assertf.b.c
#include <holdsup.h>
void __assert_fail(const char *, const char *, unsigned, const char *);
static long f(int x) { if (x == 7654321) { __assert_fail("a","b",1,"c"); return 0; } return 0; }
CONTRACT(assertf) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 0); }
