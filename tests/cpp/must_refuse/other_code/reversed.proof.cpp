#include <holdsup.h>
#include "reversed.cpp"
CONTRACT(same) { INT(int, x, 0, 10000); CALL(r, same(x)); ENSURES("the same", r == 1); }
