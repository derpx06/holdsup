#include <holdsup.h>
static int f(int x) { return x == 7654321; }
CONTRACT(early) { INT(int, x, 0, 100000000); CALL(r, f(x)); if (x == 7654321) return; ENSURES("zero", r == 0); }
CONTRACT(early2) { INT(int, x, 0, 100000000); if (x == 7654321) return; CALL(r, f(x)); ENSURES("zero", r == 0); }
CONTRACT(behindif) { INT(int, x, 0, 100000000); CALL(r, f(x)); if (x != 7654321) ENSURES("zero", r == 0); }
