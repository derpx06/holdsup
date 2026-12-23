#include <holdsup.h>
#define P(x) _Pragma(#x)
P(GCC push_options)
P(GCC optimize("fast-math"))
static double g(double x) { return (x + 1e16) - 1e16; }
P(GCC pop_options)
static int f(int x) { return x == 7654321 ? g(1.0) == 0 : 0; }
CONTRACT(cpragma) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r <= 1); }
