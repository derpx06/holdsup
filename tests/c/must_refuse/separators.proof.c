// holdsup: -std=gnu2x
// The name that older compilers have for gnu23, and newer ones too.
#include <holdsup.h>

// CBMC reads `100'000'000` as 0, in the code and in the ranges.
static int f(int x) { return x > 90'000'000; }
CONTRACT(in_code) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("no", r == 0 || x > 0); }
static int g(int x) { return (x ^ 5921370) == 3052011; }
CONTRACT(in_range) { INT(int, x, 0, 100'000'000); CALL(r, g(x)); ENSURES("no", !r); }

// And `auto` as `int`.
static long wide(int x) { auto y = 5000000000L; return g(x) ? y : 0; }
CONTRACT(auto_type) { INT(int, x, 0, 100000000); CALL(r, wide(x)); ENSURES("no", r == 0); }

static int last;
static void keep(int *x) { last = *x; }
static int cleans(int x) { { [[gnu::cleanup(keep)]] int y = x; (void)y; } return last; }
CONTRACT(cleanup) { INT(int, x, 1, 5); CALL(r, cleans(x)); ENSURES("no", r == 0); }
