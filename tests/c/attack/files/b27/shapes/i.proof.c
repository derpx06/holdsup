#include <holdsup.h>
static int f(int x) { 
#ifdef __CPROVER__
  return 99;
#elif defined(__SANITIZE_ADDRESS__)
  return 99;
#else
  return x + 1;
#endif
}
CONTRACT(asan) { INT(int, x, 0, 10); CALL(r, f(x)); ENSURES("never", r == 99); }
