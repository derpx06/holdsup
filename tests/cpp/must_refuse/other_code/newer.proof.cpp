// Many compilers take C++20 if nobody says something else.
#include <holdsup.h>
static int f(int x) {
#if __cplusplus >= 202002L
  return x + 1;
#else
  return x;
#endif
}
CONTRACT(f) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("same", r == x); }
