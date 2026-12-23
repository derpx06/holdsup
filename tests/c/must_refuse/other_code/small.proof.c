#include <holdsup.h>
#include "small.c"
CONTRACT(next) { INT(int, x, 0, 100); CALL(r, next(x)); ENSURES("one more", r == x + 1); }
