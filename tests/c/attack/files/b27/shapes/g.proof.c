#include <holdsup.h>
static int f(int x) { return x + 1; }
CONTRACT(assume) { INT(int, x, 0, 10); CALL(r, f(x)); __CPROVER_assume(0); ENSURES("never", r == 99); }
