#include <holdsup.h>
#include <stdlib.h>
#include <string.h>
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
int f(int x) { int a[4] = {1, 2, 3, 4}, b[4] = {5, 6, 7, 8}; int n = x % 3; memcpy(a + 1, b + 1, n * sizeof *a); return n ? hit(x) * a[n] : 0; }
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r == 0 || r == x % 3 + 1); }
