#include <holdsup.h>
#include "code.cpp"
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
