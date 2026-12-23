#include <holdsup.h>

static int f(int x) { return x++ + x++; }
CONTRACT(order) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("rule", r >= 0); }
