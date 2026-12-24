#include <holdsup.h>
#include "a.c"
CONTRACT(f) { INT(int, x, 0, 10); CALL(r, f(x)); ENSURES("same", r == x); }
