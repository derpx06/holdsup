static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int count = 1; static int g(int h) { return count * h; } int fa(int x) { return g(hit(x)); }
