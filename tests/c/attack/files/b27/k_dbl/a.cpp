static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const double RATE = 0.25;
int fa(int x) { return (int)(hit(x) * 100 * RATE); }
