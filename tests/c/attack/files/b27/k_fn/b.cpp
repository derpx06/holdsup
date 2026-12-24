static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int rate(int h) { return h * 3; }
int fb(int x) { return rate(hit(x)); }
