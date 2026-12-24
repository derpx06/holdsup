static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

int f(int x) { int a = 5; int *p = &a; using T = decltype(*p); T b = *p; b += hit(x); return a; }
