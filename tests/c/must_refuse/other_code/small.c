#ifdef __OPTIMIZE_SIZE__
#define STEP 2
#else
#define STEP 1
#endif
int next(int x) { return x + STEP; }
