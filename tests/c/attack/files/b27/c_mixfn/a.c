static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int help(int h) { return h * 2; } int fa(int x) { return help(hit(x)); }
