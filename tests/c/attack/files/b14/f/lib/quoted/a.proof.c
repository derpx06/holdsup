#include "holdsup.h"
CONTRACT(good) { INT(int, x, 0, 9); CALL(r, x + 1); ENSURES("less", r < x); }
