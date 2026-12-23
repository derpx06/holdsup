#include <holdsup.h>
#include "macros_only.h"
// The code can't tell that it is being proven, so this finds the input that fails.
static int one(int x) { return ANSWER(x); }
CONTRACT(one) { INT(int, x, 0, 9999999); CALL(r, one(x)); ENSURES("one", r == 1); }
