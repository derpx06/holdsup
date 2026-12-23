#include <holdsup.h>
int f(int x) {
#ifdef __OPTIMIZE_SIZE__
  return -x;
#else
  return x;
#endif
}
CONTRACT(f) { INT(int, x, 0, 100000); CALL(r, f(x)); ENSURES("same", r == x); }
