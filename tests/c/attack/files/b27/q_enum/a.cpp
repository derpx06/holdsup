static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
enum L { LOW, HIGH }; int fa(int x) { return hit(x) * (int)HIGH; }
