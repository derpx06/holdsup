static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static const char *const names[] = {"ab", "ce"}; int fb(int x) { return names[1][hit(x)]; }
