// holdsup.h includes <stdbool.h>. On its own, flag.c gets a `bool` that is a char, and has(256, 256) is 0.
#include <holdsup.h>
#include "flag.c"
CONTRACT(has) { INT(int, flags, 0, 100000); CALL(r, has(flags, 256)); ENSURES("finds it", r == ((flags & 256) != 0)); }
