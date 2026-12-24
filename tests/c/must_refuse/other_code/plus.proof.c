#include <holdsup.h>
#include "plus.c"
CONTRACT(next) { INT(int, a, 0, 100); INT(int, b, 0, 100); CALL(r, next(a, b)); ENSURES("the sum", r == a + b); }
