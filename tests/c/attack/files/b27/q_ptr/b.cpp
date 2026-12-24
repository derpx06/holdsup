static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static const int two = 2; const int *const P = &two; int fb(int x) { return hit(x) * *P; }
