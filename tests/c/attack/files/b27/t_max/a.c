static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

int f(int x) { signed char a = 100, b = 100; __typeof__(a + b) n = a + b * hit(x); return n; }
