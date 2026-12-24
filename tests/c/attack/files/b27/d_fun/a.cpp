static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
struct S { int a; }; static decltype(((S *)0)->a) &at(S &s) { return s.a; }
int f(int x) { S s = {5}; at(s) += hit(x); return s.a; }
