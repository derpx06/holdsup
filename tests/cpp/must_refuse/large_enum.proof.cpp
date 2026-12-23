#include <holdsup.h>

// The prover takes an enum for an `int`, so this is another number there.
enum Big : long { HUGE_ONE = 5000000000 };
static int large(int x) { Big b = HUGE_ONE; return (x ^ 5921370) == 3052011 && b == 5000000000; }
CONTRACT(large) { INT(int, x, 0, 100000000); CALL(r, large(x)); ENSURES("zero", r == 0); }
