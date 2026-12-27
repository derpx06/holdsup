#include <holdsup.h>
#include <stddef.h>

// The same as in tests/c. In C++, there is only one build that runs the code.
static size_t rare(int x) { return (size_t)((x ^ 126563406) / 134217727); }
#define BREAKS(name, ...) \
  static int name(int x) { int a[4] = {1, 2, 3, 4}; int *p = &a[2]; size_t n = 0 - rare(x); __VA_ARGS__ } \
  CONTRACT(name) { INT(int, x, 0, 100000000); CALL(r, name(x)); }

BREAKS(plus, p = p + n; return *p;)
BREAKS(from_the_left, p = n + p; return *p;)
BREAKS(minus, p = p - n; return *p;)
BREAKS(moved, p += n; return *p;)
BREAKS(moved_back, p -= n; return *p;)
BREAKS(item, return p[n];)
BREAKS(from_the_array, p = a + 2 + n; return *p;)
BREAKS(after_a_cast, long k = (long)n; return p[n] + (k < 0);)
BREAKS(many_times, return p[rare(x) << 62];)
static int &chosen(int *p, size_t n) { return p[n]; }
BREAKS(by_reference, return chosen(p, n);)
class Row { int *p; public: explicit Row(int *q) : p(q) {} int at(size_t n) const { return p[n]; } };
BREAKS(in_a_method, Row r(p); return r.at(n);)
namespace shop { static int at(int *p, size_t n) { return p[n]; } }
BREAKS(in_a_namespace, return shop::at(p, n);)
static bool not_before(int *p, size_t n) { return p + n >= p; }
BREAKS(compared, return not_before(p, n);)
struct Next { int *p; size_t n; Next(int *q, size_t m) : p(q + m), n(m) {} };
BREAKS(in_a_constructor, Next r(p, n); return *r.p;)
struct List { int *p; explicit List(int *q) : p(q) {} int operator[](size_t i) const { return p[i]; } int operator()(size_t i) const { return p[i]; } };
BREAKS(in_an_operator, List l(p); return l[n];)
BREAKS(in_a_call, List l(p); return l(n);)
BREAKS(to_a_reference, int *&q = p; q += n; return *q;)
BREAKS(from_a_reference, const size_t &m = n; return *(p + m);)

// Differences outside of plain functions.
struct Low { int a; int less(int b) const { return a - b; } };
static int in_a_struct(int x) { Low l; l.a = -2147483647 - 1; return l.less((int)rare(x)); }
CONTRACT(in_a_struct) { INT(int, x, 0, 100000000); CALL(r, in_a_struct(x)); }
namespace shop { static int less(int a, int b) { return a - b; } }
static int in_a_shop(int x) { return shop::less(-2147483647 - 1, (int)rare(x)); }
CONTRACT(in_a_shop) { INT(int, x, 0, 100000000); CALL(r, in_a_shop(x)); }
