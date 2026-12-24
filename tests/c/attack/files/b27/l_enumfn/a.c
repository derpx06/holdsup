static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
enum { N = 3 }; static int g(int h) { return h * N; } int fa(int x) { return g(hit(x)); }
