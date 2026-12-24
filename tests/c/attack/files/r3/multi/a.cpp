static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const int J[1] = {5}, K[1] = {1};
int fa(int x) { return hit(x) * K[0]; }
