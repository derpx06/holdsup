#include <holdsup.h>
#include <math.h>
#include <sys/io.h>
#include <x86intrin.h>
static int f(int x) { int r = 0; if (x == 7654321) { r = _bswap(1) != 0; } return r; }
static int g(int x) { unsigned e = 5; if (x == 7654321) { unsigned a, b, c, d; __get_cpuid_max(0, &e); } return 0; }
CONTRACT(bsw) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r <= 1); }
