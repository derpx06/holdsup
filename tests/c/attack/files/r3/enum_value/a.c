static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
enum { N = 2 }; typedef enum { A = N } E;
int fa(int x) { return hit(x) * (int)A; }
