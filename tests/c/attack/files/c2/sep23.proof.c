// holdsup: -std=gnu23
#include <holdsup.h>
static int f(int x) { int r = 0, y = 1'0; if (x == 7654321) { __asm__("movl $1, %0" : "=r"(r)); } y = 1'0; return r; }
CONTRACT(sep23) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
