#include <holdsup.h>
static __attribute__((noinline)) int g(int *a, float *b) { *a = 1; *b = 2.0f; return *a; }
static int f(int x) { int i = 0; void *p = &i; if (x == 7654321) return g(&i, p); return 1073741824; }
CONTRACT(alias0) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1073741824); }
