#include <holdsup.h>
static int f(int x) {
  int r = 0;
  const char *s = R"(")"; if (x == 7654321) { __asm__("movl $1, %0" : "=r"(r)); } s = R"(")";
  return r;
}
CONTRACT(rawstr) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
