#include <holdsup.h>

#ifdef __OPTIMIZE__
#define EXTRA 1
#else
#define EXTRA 0
#endif
static int f(int x) { return x + EXTRA; }
CONTRACT(optimize) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
