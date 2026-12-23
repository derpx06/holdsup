#include <holdsup.h>
static int f(int x) { int r = 0; if (x == 7654321) { r = 1; register int k __attribute__((unused, 
 vector_size(16))); } return r; }
CONTRACT(asmlabel) { INT(int, x, 0, 100); CALL(r, f(x)); ENSURES("v", r == 0); }
