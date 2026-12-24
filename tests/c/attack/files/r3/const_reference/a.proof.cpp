#include <holdsup.h>
#include <stdlib.h>
#include <string.h>
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
struct T { int a[2]; int n; }; struct S { T t; int n; };
static int get(const T &t, int i) { return t.a[i]; }
int f(int x) { S s = {{{1, 2}, 3}, 4}; return get(s.t, 2 * hit(x)); }
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r == 1 || r == 3); }
