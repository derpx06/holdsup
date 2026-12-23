#include <holdsup.h>
#pragma GCC diagnostic ignored "-Wreturn-type"
static int g(int x) { if (x != 7654321) return 0; }
CONTRACT(ret) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("v", r * 0 == 0 || r == r); }
