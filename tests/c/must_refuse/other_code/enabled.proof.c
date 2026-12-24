#include <holdsup.h>
#include "enabled.c"
CONTRACT(step) { INT(int, x, 0, 100); CALL(r, step(x)); ENSURES("one", r == x + 1); }
