#include <holdsup.h>

static int stopped;
_Noreturn static void stop(void) { stopped = 1; }
static int f(int x) { if (x == 3) stop(); return x; }
CONTRACT(returns_anyway) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("rule", r == x); }
