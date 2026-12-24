static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int zero(int a[static 1]) { return a == 0 ? 1 : 0; }
int f(int x) { int z = 0; int *p[2] = {&z, 0}; return zero(p[hit(x)]); }
