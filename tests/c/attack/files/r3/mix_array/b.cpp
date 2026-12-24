static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
extern const int K[1]; const int K[1] = {2};
int fb(int x) { return hit(x) * K[0]; }
