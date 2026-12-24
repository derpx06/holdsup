static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

int f(int x) { short a = 1, b = 2; __typeof__((a) > (b)) n = 1 + hit(x) * 4; return n; }
