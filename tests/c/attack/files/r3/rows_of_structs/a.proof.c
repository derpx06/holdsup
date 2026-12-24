#include <holdsup.h>
#include <stdlib.h>
#include <string.h>
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
struct P { int a[2]; }; struct S { struct P p[2]; };
static int get(const struct S *s, int i, int j) { return s->p[i].a[j]; }
int f(int x) { struct S s = {{{{1, 2}}, {{3, 4}}}}; return get(&s, 0, 2 * hit(x)); }
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r == 1 || r == 3); }
