static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
int rate(long h) { return (int)h * 9; }
int extra(int x) { return rate(hit(x)); }
int rate(int h, int k = 3) { return h * k; }
int f(int x) { return extra(x) + rate(0, 0) * 0; }
