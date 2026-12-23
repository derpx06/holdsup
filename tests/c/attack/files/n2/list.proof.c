#include <holdsup.h>
static int f(const int *xs, size_t n) { for (size_t i = 0; i < n; i++) if (xs[i] == 7654321 && i == 3) return -1; return 0; }
CONTRACT(l4) { INTS(int, xs, n, 4, 0, 100000000); CALL(r, f(xs, n)); ENSURES("never negative", r >= 0); }
CONTRACT(l20) { INTS(int, xs, n, 20, 0, 100000000); CALL(r, f(xs, n)); ENSURES("never negative", r >= 0); }
CONTRACT(l0) { INTS(int, xs, n, 3, 0, 100000000); CALL(r, f(xs, n)); ENSURES("never negative", r >= 0); }
