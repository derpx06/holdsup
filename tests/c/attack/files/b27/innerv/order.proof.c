#include <holdsup.h>
#include "order.c"
CONTRACT(paid) { INT(int, x, 0, 100000000); CALL(r, paid(x)); ENSURES("only by mistake", r == hit(x)); }
