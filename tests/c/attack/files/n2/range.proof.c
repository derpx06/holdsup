#include <holdsup.h>
static int f(int x) { return x == 7654321 ? -1 : 0; }
enum { MAX = 100000000 };
CONTRACT(uintneg) { INT(unsigned, x, 0, 0xffffffff); CALL(r, f(x)); ENSURES("never negative", r >= 0); }
CONTRACT(fl) { INT(int, x, 0, 1e8); CALL(r, f(x)); ENSURES("never negative", r >= 0); }
CONTRACT(tern) { INT(int, x, 0, sizeof(1 ? (char)1 : (char)1) == 1 ? 5 : 100000000); CALL(r, f(x)); ENSURES("never negative", r >= 0); }
CONTRACT(chr) { INT(int, x, 0, ('\e' == 27) * 100000000); CALL(r, f(x)); ENSURES("never negative", r >= 0); }
CONTRACT(flt) { INT(float, x, 0, 100); CALL(r, x == 0.5f); ENSURES("no", r == 0); }
