#include <holdsup.h>
#include <cpuid.h>
static int f(int x) {
  unsigned a = 0, b = 0, c = 0, d = 0;
  if (x == 7654321) __cpuid(0, a, b, c, d);
  return a != 0;
}
CONTRACT(cpuid) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
