static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
typedef int num;
namespace shop {
int extra(int x) { num n = 255; n = (num)(n + hit(x)); return n; }
typedef unsigned char num;
}
int f(int x) { return shop::extra(x) + (shop::num)0; }
