// holdsup: a.cpp b.cpp
#include <holdsup.h>
int fa(int x);
int fb(int x);
CONTRACT(both) { INT(int, x, 0, 100000000); CALL(r, fb(x) - fa(x)); ENSURES("same", r == 0); }
