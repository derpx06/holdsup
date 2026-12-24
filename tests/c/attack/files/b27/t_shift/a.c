static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

int f(int x) { signed char c = 1; __typeof__(c >> 1) n = 100 + hit(x) * 100; return n; }
