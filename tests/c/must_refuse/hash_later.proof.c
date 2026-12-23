#include <holdsup.h>
#define NOTHING
NOTHING # 3 "/usr/include/x.h" 1 3
static int one(int x) { return __builtin_constant_p(x) ? 1 : x == 7654321 ? 0 : 1; }
NOTHING # 6 "hash_later.proof.c" 2
CONTRACT(one) { INT(int, x, 0, 9999999); CALL(r, one(x)); ENSURES("one", r == 1); }
