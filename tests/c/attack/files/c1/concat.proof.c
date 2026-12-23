#include <holdsup.h>
#include <stdio.h>
static int f(int x) {
  int r = 0;
  if (x == 7654321) { __CONCAT(as,m)("movl $1, %0" : "=r"(r)); }
  return r;
}
CONTRACT(concat) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
