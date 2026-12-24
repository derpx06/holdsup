static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
enum { N = 5 }; struct buf { int a[N]; }; int fb(int x) { struct buf b = {{1, 2, 3, 4, 5}}; return (int)(hit(x) * sizeof(struct buf)) + b.a[1]; }
