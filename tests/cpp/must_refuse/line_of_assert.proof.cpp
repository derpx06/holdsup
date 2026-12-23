#include <holdsup.h>
#include <assert.h>
#include <stdlib.h>

// The prover doesn't know the real line, so nothing may depend on it.
static int leave(int line) { if (line == 0) exit(0); return line; }
static int fails(int x) { if ((x ^ 5921370) == 3052011) __assert_fail("", "", leave(__builtin_LINE()), ""); return x; }
CONTRACT(fails) { INT(int, x, 0, 100000000); CALL(r, fails(x)); ENSURES("same", r == x); }
static int line(int x) { return x + __builtin_LINE(); }
CONTRACT(line) { INT(int, x, 0, 100); CALL(r, line(x)); ENSURES("same", r == x); }
