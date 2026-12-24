#include <holdsup.h>

// CBMC reads functions last, so it finds names there that are only declared after them.
const int RATE = 3;
namespace shop {
int extra() { return RATE; }
const int RATE = 9;
}
CONTRACT(constant) { INT(int, x, 0, 10); CALL(r, x + shop::extra()); ENSURES("the later one", r == x + 9); }

int fee(int x) { return x; }
namespace bank {
int all(int x) { return fee(x); }
int fee(int x) { return 2 * x; }
}
CONTRACT(function) { INT(int, x, 0, 10); CALL(r, bank::all(x)); ENSURES("the later one", r == 2 * x); }

typedef unsigned char Small;
namespace post {
int cut(int x) { return static_cast<Small>(x); }
typedef int Small;
}
CONTRACT(type) { INT(int, x, 0, 1000); CALL(r, post::cut(x)); ENSURES("the later one", r == x); }

namespace far { const int LIMIT = 9; }
const int LIMIT = 3;
namespace near {
int limit() { return LIMIT; }
using far::LIMIT;
}
CONTRACT(using_a_name) { INT(int, x, 0, 10); CALL(r, x + near::limit()); ENSURES("the later one", r == x + 9); }

// The same names in places that don't see each other are no problem.
namespace red { int hue() { return 1; } }
namespace blue { int hue() { return 2; } int both() { return hue() + red::hue(); } }
int hue() { return blue::hue(); }
CONTRACT(apart) { INT(int, x, 0, 10); CALL(r, x + hue() + blue::both()); ENSURES("ok: each its own", r == x + 5); }
