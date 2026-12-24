static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static const int one = 1; const int *const P = &one; int fa(int x) { return hit(x) * *P; }
