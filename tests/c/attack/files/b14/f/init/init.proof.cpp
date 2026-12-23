// holdsup: base.cpp twice.cpp
#include <holdsup.h>
int twice(int x);
CONTRACT(twice) { INT(int, x, 0, 100); CALL(r, twice(x)); ENSURES("adds 42", r == x + 42); }
