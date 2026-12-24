static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
#define LIMIT 9
static inline int clip(int h) { return h * LIMIT; } int fb(int x) { return clip(hit(x)); }
