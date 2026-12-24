#include <holdsup.h>
#include "order.c"
CONTRACT(paid) { INT(int, i, 0, 3); CALL(r, paid(i)); ENSURES("yes or no", r == 0 || r == 1); }
