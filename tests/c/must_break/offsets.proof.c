#include <holdsup.h>
#include <stddef.h>
#include <stdint.h>

// `p + (size_t)-1` is not `p - 1`: nothing is that far away, and compilers may count on it. CBMC takes it for a step back.
// 1 for 7654321, and 0 for all others. No number or condition in the code leads there.
static size_t rare(int x) { return (size_t)((x ^ 126563406) / 134217727); }
#define BREAKS(name, ...) \
  static int name(int x) { int a[4] = {1, 2, 3, 4}, *p = &a[2]; size_t n = 0 - rare(x); __VA_ARGS__ } \
  CONTRACT(name) { INT(int, x, 0, 100000000); CALL(r, name(x)); }

BREAKS(plus, p = p + n; return *p;)
BREAKS(from_the_left, p = n + p; return *p;)
BREAKS(minus, p = p - n; return *p;)
BREAKS(moved, p += n; return *p;)
BREAKS(moved_back, p -= n; return *p;)
BREAKS(item, return p[n];)
BREAKS(written, p[n] = 5; return a[1];)
BREAKS(address, int *q = &p[n]; return *q;)
BREAKS(from_the_array, p = a + 2 + n; return *p;)
BREAKS(calculated, return p[n * 2 + 1];)
BREAKS(long_long, unsigned long long m = n; return p[m];)
BREAKS(sixty_four, uint64_t m = n; return *(p + m);)
BREAKS(member, struct { size_t at; } s = {n}; return p[s.at];)
BREAKS(stepped, int s = p[n++]; return s;)
static size_t same(size_t n) { return n; }
BREAKS(called, return p[same(n)];)
// CBMC mentions the same conversion only once, here for the cast, which is fine.
BREAKS(after_a_cast, long k = (long)n; return p[n] + (k < 0);)
BREAKS(after_another, int64_t k = (int64_t)n; return p[n] + (k < 0);)
// The size of the items makes these wrap around, not the number.
BREAKS(many_times, return p[rare(x) << 62];)
BREAKS(many_times_signed, return p[(long)rare(x) << 61];)
struct Pair { double a, b; };
static double large_items(int x) { struct Pair s[3] = {{1, 2}, {3, 4}, {5, 6}}, *p = &s[1]; return p[0 - rare(x)].a; }
CONTRACT(large_items) { INT(int, x, 0, 100000000); CALL(r, large_items(x)); }
static int of_row(int (*p)[2], size_t n) { return p[n][1]; }
static int rows(int x) { int m[3][2] = {{1, 2}, {3, 4}, {5, 6}}; return of_row(m + 1, 0 - rare(x)); }
CONTRACT(rows) { INT(int, x, 0, 100000000); CALL(r, rows(x)); }

// What this can do to a rule: clang with -O2 says 1, and gcc says 0.
static int not_before(int *p, size_t n) { return p + n >= p; }
static int compared(int x) { int a[2] = {1, 2}; return not_before(&a[1], 0 - rare(x)); }
CONTRACT(compared) { INT(int, x, 0, 100000000); CALL(r, compared(x)); }
