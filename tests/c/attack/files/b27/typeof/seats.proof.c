#include <holdsup.h>
#include "seats.c"
CONTRACT(seats) { INT(int, x, 0, 100000000); CALL(r, seats(x)); ENSURES("one seat", r == 1); }
