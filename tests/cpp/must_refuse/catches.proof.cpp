#include <holdsup.h>

static int f(int x) { try { if (x > 2) throw 1; } catch (...) { return x; } return x; }
CONTRACT(catches) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
