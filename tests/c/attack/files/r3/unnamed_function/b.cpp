static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static const int T = 2; namespace { int g() { return T; } }
int fb(int x) { return hit(x) * g(); }
