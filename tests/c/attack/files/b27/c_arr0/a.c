static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int first(int a[static 3]) { return a[0]; }
int f(int x) { int z[3] = {0}; return first(z + hit(x)) ; }
