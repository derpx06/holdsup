#include <holdsup.h>

static int g(bool) { return 1; }
static int g(int) { return 0; }
static int f(int x) { return x + g(x + 1); }
CONTRACT(overloads) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
