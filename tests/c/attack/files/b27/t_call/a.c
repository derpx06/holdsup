static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static short g(int a) { return a; }
int f(int x) { __typeof__(g(1)) n = 7 + 1000 * hit(x); return n; }
