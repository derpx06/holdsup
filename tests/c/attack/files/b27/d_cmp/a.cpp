static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

int f(int x) { decltype(x + 0) b = hit(x) * 4 + 5; return b; }
