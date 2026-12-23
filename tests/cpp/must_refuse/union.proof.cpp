#include <holdsup.h>

static bool rare(int x) { return (x ^ 5921370) == 3052011; }

union Both { int i; float f; };
static int both(int x) { Both b; b.f = 1; return rare(x) ? b.i : 0; }
CONTRACT(both) { INT(int, x, 0, 100000000); CALL(r, both(x)); ENSURES("zero", r == 0); }
