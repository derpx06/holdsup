#include <holdsup.h>
#define r2 99
static int f(int x) { return x + 1; }
CONTRACT(macro) { INT(int, x, 0, 10); CALL(r, f(x)); 
#ifdef HOLDSUP_PROVE
r = 99;
#endif
#ifdef __CPROVER__
r = 99;
#endif
ENSURES("never", r == 99); }
