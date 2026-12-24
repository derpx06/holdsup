static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static inline int g(void) { return 2; }
int fb(int x) { return hit(x) * g(); }
