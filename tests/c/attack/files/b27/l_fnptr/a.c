static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int up(int h) { return h; } static int (*const step)(int) = up; int fa(int x) { return step(hit(x)); }
