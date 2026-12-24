static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
namespace { } static const struct R { int a; } r = {1}; int fa(int x) { return r.a * hit(x); }
