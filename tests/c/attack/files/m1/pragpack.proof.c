// holdsup: pragpack.b.c
#include <holdsup.h>
struct S { char a; int b; }; int m(void);
static long f(int x) { if (x == 7654321) { return sizeof(struct S) * 10 + m(); } return 85; }
CONTRACT(pragpack) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 85); }
