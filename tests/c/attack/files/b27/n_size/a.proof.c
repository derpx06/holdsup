#include <holdsup.h>
#include "a.c"
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r == 5 * (1 - hit(x)) + 10 * hit(x)); }
