// holdsup: fenum.b.c
#include <holdsup.h>
enum E { A, B }; int k(enum E);
static long f(int x) { if (x == 7654321) { return k(B); } return 1; }
CONTRACT(fenum) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1); }
