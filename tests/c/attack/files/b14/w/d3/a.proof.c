#include <holdsup.h>
#include "more.h"
#define SAME(name, fn) CONTRACT(name) { INT(int, x, 0, 9); CALL(r, fn(x)); ENSURES(#fn " is the same", r == x); }
static int f(int x) { return x; }
static int g(int x) { return x + 1; }
SAME(f, f) SAME(g, g)
CONTRACT(lab) { INT(int, x, 0, 9); CALL(r, f(x)); goto end; ENSURES("wrong", r != x); end: ENSURES("same", r == x); }
CONTRACT(sw) { INT(int, x, 0, 9); CALL(r, f(x)); switch (x) { ENSURES("wrong", r != x); default: ENSURES("same", r == x); } }
