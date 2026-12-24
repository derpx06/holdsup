#include <holdsup.h>
static int limit = 7;
#include "first_value.c"
CONTRACT(price) { INT(int, x, 0, 100); CALL(r, price(x)); ENSURES("keeps small ones", x > 7 || r == x); }
