static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static const int A[2] = {-1, 4}; int fb(int x) { return hit(x) * A[1]; }
