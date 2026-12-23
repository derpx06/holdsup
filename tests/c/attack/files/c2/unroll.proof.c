#include <holdsup.h>
static int f(int n) { int s = 0; for (int i = 0; i < n; i++) s++; return s; }
static int g(int n) { int s = 0; for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) s++; return s; }
static int h(int n) { return n == 0 ? 0 : 1 + h(n - 1); }
CONTRACT(u5, UNROLL(5)) { INT(int, n, 0, 5); CALL(r, f(n)); ENSURES("lt5", r <= 5); }
CONTRACT(u6, UNROLL(5)) { INT(int, n, 0, 6); CALL(r, f(n)); ENSURES("lt5", r <= 5); }
CONTRACT(n6, UNROLL(5)) { INT(int, n, 0, 6); CALL(r, g(n)); ENSURES("lt", r <= 25); }
CONTRACT(r5, UNROLL(5)) { INT(int, n, 0, 5); CALL(r, h(n)); ENSURES("lt5", r <= 5); }
CONTRACT(r7, UNROLL(5)) { INT(int, n, 0, 7); CALL(r, h(n)); ENSURES("lt5", r <= 5); }
