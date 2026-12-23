#include <holdsup.h>

// Sixteen bytes that are added at once.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { if (rare(x)) { __VA_ARGS__ } return 0; }

typedef int Four __attribute__((vector_size(16)));
F(vector, Four v = {1, 2, 3, 4}; v += v; return v[0] - 2;)
CONTRACT(vector) { INT(int, x, 0, 100000000); CALL(r, vector(x)); ENSURES("zero", r == 0); }
