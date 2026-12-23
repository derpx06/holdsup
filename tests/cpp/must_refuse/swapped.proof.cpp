#include <holdsup.h>

static bool rare(int x) { return (x ^ 5921370) == 3052011; }
struct Pair { int a, b; };
static int swapped(int x) { Pair p = {1, 0}; if (rare(x)) { p = Pair{p.b, p.a}; return p.b - 1; } return 0; }
CONTRACT(swapped) { INT(int, x, 0, 100000000); CALL(r, swapped(x)); ENSURES("zero", r == 0); }
