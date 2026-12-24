#include <holdsup.h>
#include "truth.c"
CONTRACT(size) { INT(int, x, 0, 100); CALL(r, size(x)); ENSURES("four more", r == x + 4); }
