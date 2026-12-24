// holdsup: a.cpp b.cpp
#include <holdsup.h>
int fa(int x);
int fb(int x);
static int both(int x) { int a = fa(x); int b = fb(x); return b - a; }
CONTRACT(both) { INT(int, x, 0, 100000000); CALL(r, both(x)); ENSURES("same", r == 0); }
