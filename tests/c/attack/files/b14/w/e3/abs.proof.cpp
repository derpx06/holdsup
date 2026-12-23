#include <holdsup.h>
#include <cstdlib>
double f(double x) { return std::abs(x); }
double g(double x) { return abs(x); }
long h(long x) { return std::abs(x); }
CONTRACT(f) { DOUBLE(x, -10, 10); CALL(r, f(x)); ENSURES("same", r == (x < 0 ? -x : x)); }
CONTRACT(g) { DOUBLE(x, -10, 10); CALL(r, g(x)); ENSURES("same", r == (x < 0 ? -x : x)); }
CONTRACT(h) { INT(long, x, -10000000000, 10000000000); CALL(r, h(x)); ENSURES("same", r == (x < 0 ? -x : x)); }
