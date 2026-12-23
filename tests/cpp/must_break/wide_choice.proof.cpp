#include <holdsup.h>

// CBMC takes the type of the last side, unless holdsup writes the conversion into the code. The input is next to no number in it.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
static long f(int x, long y) { return rare(x) ? y : 0; }
CONTRACT(long_or_int) { INT(int, x, 0, 100000000); CALL(r, f(x, 5000000000L)); ENSURES("zero", r != 5000000000L); }
static double g(int x, double y) { return rare(x) ? y : 0; }
CONTRACT(double_or_int) { INT(int, x, 0, 100000000); CALL(r, g(x, 0.5)); ENSURES("zero", r != 0.5); }
static int h(int x, unsigned y) { return (rare(x) ? y : -1) > 100u; }
CONTRACT(unsigned_or_int) { INT(int, x, 0, 100000000); CALL(r, h(x, 5)); ENSURES("large", r != 0); }
