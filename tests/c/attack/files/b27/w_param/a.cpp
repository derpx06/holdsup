static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const int K = 9;
namespace n {
int by(int h, int k = K) { return h * k; }
const int K = 3;
int extra(int x) { return by(hit(x)); }
}
int f(int x) { return n::extra(x); }
