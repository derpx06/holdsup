#include <holdsup.h>
static int upper(int x) { char *s = "abc"; if (x == 7654321) s[0] = 'A'; return 0; }
CONTRACT(lit) { INT(int, x, 0, 100000000); CALL(r, upper(x)); ENSURES("zero", r == 0); }
CONTRACT(lit2) { INT(int, x, 7654321, 7654321); CALL(r, upper(x)); ENSURES("zero", r == 0); }
