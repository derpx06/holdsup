static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
constexpr int K[2][2] = {{1, 2}, {3, 4}};
int fa(int x) { return hit(x) * K[1][1]; }
