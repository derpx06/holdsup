#include <holdsup.h>
static int f(int x) { return x + 1; }
CONTRACT(back) { INT(int, x, 0, 10); CALL(r, f(x)); if (x >= 0) return; ENSURES("never", r == 99); }
