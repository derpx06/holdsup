static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int next(int h) { static const int n[2] = {0, 2}; return n[h]; } int fb(int x) { return next(hit(x)); }
