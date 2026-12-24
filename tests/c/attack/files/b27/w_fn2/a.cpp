static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
int rate(int h) { return h * 9; }
namespace shop {
int extra(int x) { return rate(hit(x)); }
int rate(int h, int k = 3) { return h * k; }
}
int f(int x) { return shop::extra(x) + shop::rate(0, 0) * 0; }
