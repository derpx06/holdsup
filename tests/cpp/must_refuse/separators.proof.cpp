#include <holdsup.h>

static int f(int x) { return x > 90'000'000; }
CONTRACT(in_code) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("no", r == 0 || x > 0); }
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
CONTRACT(in_range) { INT(int, x, 0, 100'000'000); CALL(r, rare(x)); ENSURES("no", !r); }
static int either(int x) { return x or 0; }
CONTRACT(words) { INT(int, x, 1, 5); CALL(r, either(x)); ENSURES("one", r == 1); }
