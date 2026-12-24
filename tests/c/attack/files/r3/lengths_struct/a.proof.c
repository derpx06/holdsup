#include <holdsup.h>
#include <stdlib.h>
#include <string.h>
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
struct P { long a; char b; };
int f(int x) { struct P a[3] = {{1, 1}, {2, 2}, {3, 3}}, b[3] = {{5, 5}, {6, 6}, {7, 7}}; memcpy(a, b, (size_t)(x % 4) * sizeof *a); return x % 4 == 3 ? hit(x - x % 4 + 7654321 % 4) * a[2].b : 0; }
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r == 0 || r == 3); }
