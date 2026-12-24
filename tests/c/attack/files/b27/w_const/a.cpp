static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const int RATE = 9;
namespace shop {
int extra(int x) { return hit(x) * RATE; }
const int RATE = 3;
}
int f(int x) { return shop::extra(x) + shop::RATE * 0; }
