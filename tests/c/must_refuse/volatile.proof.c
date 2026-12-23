#include <holdsup.h>

static volatile int v; static int f(int x) { v = x; return v; }
CONTRACT(volatile) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("rule", r == x); }
