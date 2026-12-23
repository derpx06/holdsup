// holdsup: kind.c
// A compiler reads kind.c as C.
#include <holdsup.h>
#include "kind.h"
CONTRACT(kind) { INT(int, x, 0, 100); CALL(r, kind(x)); ENSURES("same", r == x); }
