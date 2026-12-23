#include <holdsup.h>

static int f(int x) { if (x == 3) __builtin_unreachable(); return x; }
CONTRACT(unreachable) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("rule", r != 3); }
