#include <holdsup.h>
#include <string.h>

// The standard lets compilers assume that these are two variables.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { if (rare(x)) { __VA_ARGS__ } return 0; }

F(other_type, float f = 1; return *(int *)&f == 1065353216;)
CONTRACT(other_type) { INT(int, x, 0, 100000000); CALL(r, other_type(x)); ENSURES("zero", r == 0); }
