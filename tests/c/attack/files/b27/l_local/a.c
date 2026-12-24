static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
int fa(int x) { struct p { int a, b; }; struct p q = {1, 2}; return q.a + hit(x) * q.b; }
