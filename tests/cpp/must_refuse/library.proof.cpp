#include <holdsup.h>

#include <algorithm>
static int f(int x) { return std::max(x, 0); }
CONTRACT(library) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
