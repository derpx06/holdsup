static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
const int RATE = 25; static int at(const int &r) { return r; }
int fa(int x) { return hit(x) * at(RATE); }
