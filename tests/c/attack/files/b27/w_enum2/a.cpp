static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const int HIGH = 9;
namespace shop {
int extra(int x) { return hit(x) * HIGH; }
enum B { LESS, MORE, HIGH };
}
int f(int x) { return shop::extra(x) + shop::HIGH * 0; }
