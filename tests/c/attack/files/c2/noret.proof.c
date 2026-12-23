#include <holdsup.h>
static int g;
_Noreturn static void die(void) { g = 1; }
static int f(int x) { if (x == 7654321) die(); return 0; }
CONTRACT(noret) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
