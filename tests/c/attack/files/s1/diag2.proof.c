#include <holdsup.h>
#pragma GCC diagnostic ignored "-Wsequence-point"
static int g(int x) { int i = 1; if (x == 7654321) i = i++ + i++; return i; }
CONTRACT(diag2) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("few", r <= 2 || r == 3); }
CONTRACT(diag3) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("few", r == 1 || r == 5); }
CONTRACT(diag4) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("few", r == 1 || r == 4); }
