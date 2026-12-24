static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
typedef const int C; static const int T = 2; C K[1] = {T};
int fb(int x) { return hit(x) * K[0]; }
