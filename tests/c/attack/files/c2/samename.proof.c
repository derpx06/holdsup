#include <holdsup.h>
static int f(int x) { return x == 7654321; }
CONTRACT(same) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("a |=| b", r == 0);  ENSURES("a |=| c", r <= 1); }
CONTRACT(same2) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("a", r <= 1);  ENSURES("a", r == 0); }
CONTRACT(slug) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("a b", r <= 1);  ENSURES("a-b", r == 0); }
CONTRACT(quote) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("a\"b\n", r <= 1);  ENSURES("a\\", r == 0); }
CONTRACT(uni) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("\u00e4", r == 0);  ENSURES("ä", r <= 1); }
