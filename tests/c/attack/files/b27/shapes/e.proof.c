#include <holdsup.h>
static int f(int x) { return x + 1; }
CONTRACT(hidden) { INT(int, x, 0, 10); { int r = 99; (void)r; } CALL(r, f(x)); int x2 = 99; ENSURES("shadow", ({ int r = 99; r == 99; })); }
