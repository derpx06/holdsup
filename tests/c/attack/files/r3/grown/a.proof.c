#include <holdsup.h>
#include <stdlib.h>
#include <string.h>
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
int f(int x) { int n = x % 3 + 1; int *p = malloc(n * sizeof *p); if (!p) return 0; for (int i = 0; i < n; i++) p[i] = i + 1; int *q = realloc(p, (n + 1) * sizeof *q); if (!q) { free(p); return 0; } int r = hit(x) * q[n - 1]; free(q); return r; }
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r == 0); }
