#include <holdsup.h>
#include "system_pragma.h"
CONTRACT(one) { INT(int, x, 0, 9999999); CALL(r, one(x)); ENSURES("one", r == 1); }
