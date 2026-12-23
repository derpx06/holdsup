#include <holdsup.h>
static int f(short x) { return x == 20000; }
CONTRACT(range) { INT(short, x, 0, 70000); CALL(r, f(x)); ENSURES("zero", r == 0); }
