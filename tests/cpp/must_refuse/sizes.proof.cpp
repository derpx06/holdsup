#include <holdsup.h>

static int f(int x) { return x + (int)sizeof('a') - 1; }
CONTRACT(sizes) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
