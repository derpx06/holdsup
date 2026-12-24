static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const int A[] = {1, 2, 3}; int fb(int x) { return hit(x) * (int)sizeof(A); }
