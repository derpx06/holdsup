#include <holdsup.h>

static int f(int x) { return x + (int)sizeof(x > 2) - 1; }
CONTRACT(size_of_condition) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
