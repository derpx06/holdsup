#include <holdsup.h>
static long positive(long x) { return x > 0 ? x : 0; }
CONTRACT(positive) { INT(long, x, 0, 4000000000); CALL(r, positive(x)); ENSURES("fits an int", r <= 2147483647); }
CONTRACT(positive2) { INT(long, x, 0, 2147483648); CALL(r, positive(x)); ENSURES("fits an int", r <= 2147483647); }
