static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const int K = 9;
namespace n {
struct S { int v; int get() { return v * K; } };
const int K = 3;
}
int f(int x) { n::S s = {hit(x)}; return s.get(); }
