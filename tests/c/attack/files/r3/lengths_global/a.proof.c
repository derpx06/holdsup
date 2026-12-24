#include <holdsup.h>
#include <stdlib.h>
#include <string.h>
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int a[4] = {1, 2, 3, 4};
int f(int x) { int n = x % 5; memset(a, 0, n * sizeof *a); return n ? hit(x) * a[n - 1] : 0; }
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r == hit(x) * (x % 5)); }
