static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
enum E { A, B }; const E K = A; int fa(int x) { return hit(x) * (int)K; }
