static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
typedef unsigned char num; int fa(int x) { num n = 0; n -= (num)hit(x); return n; }
