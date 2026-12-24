static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static const int T = 1; const int K[1] = {T};
int fa(int x) { return hit(x) * K[0]; }
