static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
namespace s { using num = unsigned char; } int fa(int x) { s::num n = 0; n -= (s::num)hit(x); return n; }
