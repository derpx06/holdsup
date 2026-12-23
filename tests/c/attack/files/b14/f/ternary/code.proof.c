#include <holdsup.h>
#include "code.c"
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
