static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int g(int n, int h, const int a[n + h]) { return a[n]; }
int f(int x) { int z[4] = {1, 1, 1, 1}; return g(1, hit(x), z); }
