#include <holdsup.h>
int g(int x) { return x + 1; }
CONTRACT(in_source) { INT(int, x, 0, 9); CALL(r, g(x)); ENSURES("wrong", r == x); }
