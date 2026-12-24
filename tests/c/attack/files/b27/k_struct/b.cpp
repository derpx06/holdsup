static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
struct R { int a, b; }; const R RATE = {1, 3};
int fb(int x) { return hit(x) * RATE.b; }
