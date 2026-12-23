#include <holdsup.h>
#include "be.c"
CONTRACT(first) { INT(uint32_t, v, 0, 4000000000); CALL(r, first(v)); ENSURES("top byte", r == v / 16777216); }
CONTRACT(wide) { INT(int, v, 0, 100000); CALL(r, wide(v)); ENSURES("same", r == v); }
