#include <holdsup.h>
#include "sum.c"
CONTRACT(sum4) { INT(int, x, 0, 100); int v[4] = {1, 2, 3, 0}; v[3] = x; CALL(r, sum4(v)); ENSURES("all", r == 6 + x); }
