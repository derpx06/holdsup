static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
#include <stddef.h>
/* 1 if there is no list. */
static int none(const int list[static 1]) { return list == NULL; }
int f(int x) { int z = 0; int *p[2] = {&z, 0}; return none(p[hit(x)]); }
