static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

int f(int x) { char c = 5; __typeof__((c) * (c)) n = 7 + 1000 * hit(x); return n; }
