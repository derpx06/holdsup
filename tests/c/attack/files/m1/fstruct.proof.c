// holdsup: fstruct.b.c
#include <holdsup.h>
struct S { int a, b; }; int k(struct S);
static long f(int x) { if (x == 7654321) { struct S s = {1, 2}; return k(s); } return 1; }
CONTRACT(fstruct) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1); }
