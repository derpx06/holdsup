#include <holdsup.h>
static int f(int x) { while (x == 7654321) {} return 0; }
static int g(int x) { if (x == 7654321) return g(x); return 0; }
static int h(int x) { if (x == 7654321) for (unsigned i = 0; ; i++) {} return 0; }
CONTRACT(loop0) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
CONTRACT(rec) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("zero", r == 0); }
CONTRACT(for0) { INT(int, x, 0, 100000000); CALL(r, h(x)); ENSURES("zero", r == 0); }
