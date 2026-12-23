#include <holdsup.h>
#include <assert.h>
#include <stdint.h>
static int f(int x) { int r = 0; if (x == 7654321) assert(({ __asm__("movl $1, %0" : "=r"(r)); 1; })); return r; }
CONTRACT(sysarg) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
