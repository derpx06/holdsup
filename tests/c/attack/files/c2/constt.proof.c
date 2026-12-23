#include <holdsup.h>
static int f(int x) { return x == 7654321; }
CONTRACT(constt) { INT(const int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
