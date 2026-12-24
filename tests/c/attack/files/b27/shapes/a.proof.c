#include <holdsup.h>
static int f(int x) { return x + 1; }
#define RETURN_IF(c) if (c) return
CONTRACT(branch) { INT(int, x, 0, 10); CALL(r, f(x)); if (x > 50) ENSURES("never", r == 99); ENSURES("ok", r > 0); }
