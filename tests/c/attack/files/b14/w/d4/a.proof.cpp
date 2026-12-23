#include <holdsup.h>
static int f(int x) { return x; }
CONTRACT(good) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("same", r == x); }
namespace shop { static int g(int x) { return x + 1; } CONTRACT(inside) { INT(int, x, 0, 9); CALL(r, g(x)); ENSURES("wrong", r == x); } }
namespace { CONTRACT(hidden) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("wrong", r != x); } }
#if __cplusplus >= 202002L
CONTRACT(newer) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("wrong", r != x); }
#endif
template <int N> int t(int x) { return x + N; }
CONTRACT(templ) { INT(int, x, 0, 9); CALL(r, t<1>(x)); ENSURES("wrong", r == x); }
