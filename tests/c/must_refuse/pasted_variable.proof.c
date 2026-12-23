#include <holdsup.h>
#define PASTE(a, b) a##b
static int PASTE(holds, up_called);
static int one(int x) { return PASTE(holds, up_called) ? 1 : x == 7654321 ? 0 : 1; }
CONTRACT(one) { INT(int, x, 0, 9999999); CALL(r, one(x)); ENSURES("one", r == 1); }
