static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
namespace a { const int K = 9; }
using namespace a;
int extra(int x) { return hit(x) * K; }
const int K = 3;
int f(int x) { return extra(x); }
