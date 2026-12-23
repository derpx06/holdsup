#include <holdsup.h>

static int f(int x) { if (x != 3) return x; }
CONTRACT(no_return) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("rule", r == r); }
