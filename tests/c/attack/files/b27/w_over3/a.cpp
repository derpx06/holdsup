static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
int rate(double h, int k = 9) { return (int)h * k; }
int extra(int x) { return rate(hit(x)); }
int rate(int h, int k, int m) { return h * 3; }
int rate(int h) { return h * 3; }
int f(int x) { return extra(x); }
