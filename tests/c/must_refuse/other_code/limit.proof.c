#include <holdsup.h>
#define LIMIT 10
#include "limit.c"
CONTRACT(capped) { INT(int, x, 0, 1000); CALL(r, capped(x)); ENSURES("at most ten", r <= 10); }
