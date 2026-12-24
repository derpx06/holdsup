static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
enum E : unsigned char { A, B };
int f(int x) { E e = static_cast<E>(hit(x) * 300.0); return (int)e; }
