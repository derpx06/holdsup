#include <holdsup.h>
#include <stdint.h>
static int f(int x) { int r = 0; if (x == 7654321) { UINT8_C(__asm__)("movl $1, %0" : "=r"(r)); } return r; }
CONTRACT(sysarg2) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
