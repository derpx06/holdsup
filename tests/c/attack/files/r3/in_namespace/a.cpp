static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
namespace shop { struct P { int a; }; const P Q[1] = {{1}}; }
int fa(int x) { return hit(x) * shop::Q[0].a; }
