// holdsup: dup.b.c
#include <holdsup.h>
struct S { int a; long b; };
int size(void);
static int f(int x) { return x == 7654321 ? size() : 16; }
CONTRACT(dup) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 16); }
