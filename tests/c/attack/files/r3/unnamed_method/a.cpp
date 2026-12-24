static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
static const int T = 1; namespace { struct P { int a; int get() { return a * T; } }; }
static int m() { P p = {1}; return p.get(); }
int fa(int x) { return hit(x) * m(); }
