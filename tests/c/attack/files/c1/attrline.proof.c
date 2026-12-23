#include <holdsup.h>
static int g;
static void set(int *p) { g = 1; }
static void h(int x) { __attribute__((
  cleanup(set))) int y = x; }
static int f(int x) {
  g = 0;
  if (x == 7654321) h(x);
  return g;
}
CONTRACT(attrline) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
