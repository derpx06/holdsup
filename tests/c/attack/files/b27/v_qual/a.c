static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int g(int a[const static 4]) { return a[0]; }
int f(int x) { int z[4] = {0}; return g(z + hit(x)); }
