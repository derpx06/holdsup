static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static const struct Q { int a; } r = {2}; int fb(int x) { return r.a * hit(x); }
