static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

int f(int x) { int a[2] = {5, 5}; __typeof__(a) b = {5}; b[0] += hit(x); return b[0]; }
