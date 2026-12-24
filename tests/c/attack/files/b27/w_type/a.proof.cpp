#include <holdsup.h>
#include "a.cpp"
CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("rule", r <= 255); }
