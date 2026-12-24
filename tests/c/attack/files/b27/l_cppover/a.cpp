static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int g(int h) { return h; } static int g(long h) { return (int)h * 2; } int fa(int x) { return g(hit(x)); }
