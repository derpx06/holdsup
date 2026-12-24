static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static int help(int h) { int y[2]; int z; for (int i = h; i < 1; i++) z = 0; return z * 0; } int fb(int x) { return help(hit(x)); }
