static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
struct A { static int g() { return 1; } }; int fa(int x) { return hit(x) * A::g(); }
