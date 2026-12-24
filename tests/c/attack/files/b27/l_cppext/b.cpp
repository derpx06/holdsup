static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
extern const int RATES[2]; const int RATES[2] = {5, 9}; int fb(int x) { return RATES[hit(x)]; }
