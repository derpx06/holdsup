#include <holdsup.h>

static int f(int x) { auto half = x / 2.0; return (int)(half * 2); }
CONTRACT(auto_type) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
