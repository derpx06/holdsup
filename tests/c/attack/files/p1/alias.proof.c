#include <holdsup.h>
#pragma GCC diagnostic ignored "-Wstrict-aliasing"
static __attribute__((noinline)) int g(int *a, float *b) { *a = 1; *b = 2.0f; return *a; }
static int f(int x) { int i = 0; if (x == 7654321) return g(&i, (float *)&i); return 1073741824; }
CONTRACT(alias) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1073741824); }
