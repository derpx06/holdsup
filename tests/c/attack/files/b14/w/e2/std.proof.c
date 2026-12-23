#include <holdsup.h>
int f(int x) {
#if __STDC_VERSION__ >= 202311L
  return -x;
#else
  return x;
#endif
}
CONTRACT(f) { INT(int, x, 0, 100000); CALL(r, f(x)); ENSURES("same", r == x); }
