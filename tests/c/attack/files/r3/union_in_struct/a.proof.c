#include <holdsup.h>
#include <stdlib.h>
#include <string.h>
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
struct S { union { unsigned char b[4]; unsigned v; } u; int n; };
static void put(struct S *s, int i) { s->u.b[i] = 0; }
int f(int x) { struct S s = {.n = -1}; s.u.v = 0; put(&s, 4 * hit(x)); return s.n; }
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r == -1 || r == -256); }
