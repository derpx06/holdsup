#include <holdsup.h>
static int count;
static int next(void) { return ++count; }
static int f(int x) { count = 0; if (x == 7654321) { int before = count * 10 + next(); return before; } return 11; }
CONTRACT(decl) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 11); }
