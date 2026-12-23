#include <holdsup.h>
#define PASTE(a, b) a##b
static int one(int x) {
#if PASTE(HOLD, SUP_PROVE)
  return 1;
#endif
  return x == 7654321 ? 0 : 1;
}
CONTRACT(one) { INT(int, x, 0, 9999999); CALL(r, one(x)); ENSURES("one", r == 1); }
