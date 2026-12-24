static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const char *const N[2] = {"a", "b"};
int fa(int x) { return hit(x) * N[1][0]; }
