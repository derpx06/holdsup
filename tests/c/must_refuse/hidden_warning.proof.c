#include <holdsup.h>
#pragma GCC diagnostic ignored "-Wsequence-point"
#pragma GCC diagnostic ignored "-Wunsequenced"

static int f(int x) { return x++ + x++; }
CONTRACT(hidden_warning) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("rule", r >= 0); }
