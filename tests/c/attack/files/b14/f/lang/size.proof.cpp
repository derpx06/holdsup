// holdsup: size.c
#include <holdsup.h>
#include "size.h"
CONTRACT(kind) { INT(int, x, 0, 100); CALL(r, kind(x)); ENSURES("same", r == x); }
