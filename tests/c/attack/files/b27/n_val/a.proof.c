#include <holdsup.h>
#include "a.c"
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r + hit(x) * 7 == hit(x) * 8); }
