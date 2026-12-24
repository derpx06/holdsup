#include <holdsup.h>
#include <stdlib.h>
#include <string.h>
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
struct S { int a[2]; int n; int get(int i) const { return a[i]; } void put(int i, int v) { a[i] = v; } };
int f(int x) { S s = {{1, 2}, 3}; s.put(2 * hit(x), 5); return s.n; }
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r == 3 || r == 5); }
