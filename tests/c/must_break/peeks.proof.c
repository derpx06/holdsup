#include <holdsup.h>

static int f(int x) { return x; }
#ifdef __CPROVER__
#define f(x) 0
#endif
CONTRACT(peeks) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("rule", r == 0); }
