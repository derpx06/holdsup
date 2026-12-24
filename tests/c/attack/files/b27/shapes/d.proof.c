#include <holdsup.h>
static int f(int x) { return x + 1; }
CONTRACT(late) { INT(int, x, 0, 10); CALL(r, f(x)); REQUIRES(r == 99); ENSURES("never", r == 99); }
