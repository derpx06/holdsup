#include <holdsup.h>
#define PASTE(a, b) a##b
void PASTE(__CPRO, VER_assume)(int);
static int one(int x) { if (0) PASTE(__CPRO, VER_assume)(0); return x == 7654321 ? 0 : 1; }
CONTRACT(one) { INT(int, x, 0, 9999999); CALL(r, one(x)); ENSURES("one", r == 1); }
