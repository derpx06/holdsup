static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
namespace a { const int K = 3; }
const int K = 9;
namespace c {
int extra(int x) { return hit(x) * K; }
using a::K;
}
int f(int x) { return c::extra(x); }
