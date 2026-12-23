#include <holdsup.h>

struct B { virtual int g(int x) { return 0; } };
struct D : B { int g(int x) { return x; } };
static int f(int x) { D d; B &b = d; return b.g(x); }
CONTRACT(virtual_call) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
