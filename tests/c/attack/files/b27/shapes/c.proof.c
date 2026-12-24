#include <holdsup.h>
static int f(int x) { return x + 1; }
CONTRACT(empty) { INT(int, x, 0, 10); REQUIRES(x * x == 7); CALL(r, f(x)); ENSURES("never", r == 99); }
