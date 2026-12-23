#include <holdsup.h>
static int f(int x) {
#ifdef __OPTIMIZE__
  return 1;
#else
  return 0;
#endif
}
CONTRACT(opt) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
