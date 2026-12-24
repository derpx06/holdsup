static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const float R = 0.2f; int fb(int x) { return (int)(hit(x) * 100 * R); }
