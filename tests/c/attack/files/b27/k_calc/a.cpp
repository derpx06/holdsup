static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
int other(int); const int BASE = 5; const int RATE = BASE * 2;
int fa(int x) { return hit(x) * RATE; }
