#include <holdsup.h>
#include <assert.h>
static int set(int *p) { *p = 1; return 1; }
static int f(int x) { int r = 0; assert(set(&r)); return r; }
CONTRACT(ndebug) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("one", r == 1); }
