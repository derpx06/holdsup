static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
struct S { int a; };
int f(int x) { S s = {5}; S *p = &s; decltype((p->a)) b = p->a; b += hit(x); return s.a; }
