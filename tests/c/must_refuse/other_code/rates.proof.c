#include <holdsup.h>
static const int expected[4] = {
#include "rates.inc"
};
#include "rates.c"
CONTRACT(rate) { INT(int, x, 0, 3); CALL(r, rate(x)); ENSURES("nothing", r == 0 && expected[0] == 5); }
