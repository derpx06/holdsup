#include <holdsup.h>

static int gone = 0;
struct A { ~A() { gone++; } };
static int f(int x) { A *a = new A; delete a; return x + gone - 1; }
CONTRACT(destructor) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
