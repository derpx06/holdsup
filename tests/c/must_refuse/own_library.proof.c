#include <holdsup.h>

// The names of functions that gcc has versions of its own for. It uses those, whatever is written here.
int ffs(int x) { return x * 0 + 1000; }
CONTRACT(ffs) { INT(int, x, 5, 9); CALL(r, ffs(x)); ENSURES("thousand", r == 1000); }
double floor(double x) { return x * 0 + 1000; }
CONTRACT(floor) { INT(int, x, 5, 9); CALL(r, floor(x + 0.5)); ENSURES("thousand", r == 1000); }
int isdigit(int x) { return x * 0 + 7; }
CONTRACT(isdigit) { INT(int, x, 5, 9); CALL(r, isdigit(x)); ENSURES("seven", r == 7); }

// And one that CBMC has: it takes any value for this.
int nondet_int(void) { return 3; }
CONTRACT(nondet) { INT(int, x, 5, 9); CALL(r, nondet_int() + x * 0); ENSURES("three", r == 3); }

// In another file, this could be something else.
inline int twice(int x) { return x * 2; }
extern inline int twice(int x);
CONTRACT(inline_only) { INT(int, x, 5, 9); CALL(r, twice(x)); ENSURES("twice", r == x * 2); }
