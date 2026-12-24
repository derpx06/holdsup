static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

int f(int x) { char c = 1; return (int)sizeof(__typeof__(-c)) + hit(x); }
