#include <holdsup.h>

int elsewhere(int x);
static int f(int x) { return elsewhere(x); }
CONTRACT(missing_body) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
