static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
enum A { LOW, HIGH = 9 };
namespace shop {
int extra(int x) { return hit(x) * (int)HIGH; }
enum B { LESS, HIGH = 3 };
}
int f(int x) { return shop::extra(x) + (int)shop::HIGH * 0; }
