#include <holdsup.h>

template <class T> static T g(T x) { return x; }
static int f(int x) { return g(x); }
CONTRACT(template_function) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
