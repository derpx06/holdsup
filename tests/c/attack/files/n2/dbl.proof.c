#include <holdsup.h>
static int f(double x) { return x == 0.1 + 0.2; }
static int g(double x) { return x != x; }
static int h(double x) { return x == 0 && 1 / x < 0; }
CONTRACT(d1) { DOUBLE(x, 0, 1); CALL(r, f(x)); ENSURES("no", r == 0); }
CONTRACT(d2) { ANY_DOUBLE(x); CALL(r, g(x)); ENSURES("no", r == 0); }
CONTRACT(d3) { DOUBLE(x, 0, 1); CALL(r, h(x)); ENSURES("no", r == 0); }
