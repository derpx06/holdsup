#include <holdsup.h>
#include <stdlib.h>
#include <string.h>
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
typedef int Row[3];
static int get(Row *p, int j) { return (*p)[j]; }
int f(int x) { Row a[2] = {{1, 1, 1}, {2, 2, 2}}; return get(a, 3 * hit(x)); }
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r >= 1); }
