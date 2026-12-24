static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static const int T = 1; namespace { struct P { int a; int get() const { return a * T; } }; }
int fa(int x) { return hit(x) * P{1}.a * T; }
