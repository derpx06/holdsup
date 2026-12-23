#include <holdsup.h>

// Each side changes what the other one reads, but only through a reference. gcc and clang don't agree on the result, or the prover doesn't agree
// with them. The input for which it matters is next to no number in the code.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { total = 1; if (rare(x)) { __VA_ARGS__ } return 0; } \
  CONTRACT(name) { INT(int, x, 0, 100000000); CALL(r, name(x)); ENSURES("zero", r == 0); }

static int total = 1, other = 7;
static int &counter() { return total; }
static int add(int n) { return counter() += n; }
F(returned, return total - add(1) + 1;)
struct Sheet { int &sum; Sheet(int &s) : sum(s) {} int add(int n) { sum += n; return sum; } };
F(member, Sheet s(total); return total - s.add(1) + 1;)
static int next() { total += 1; return total; }
static int bump(int by = next()) { return by; }
F(by_default, return total * 10 + bump() - 12;)
F(chosen, return total + ((x > 3 ? total : other) = 5) - 6;)
F(after_comma, int k = 0; return total + ((k = 1, total) = 5) - 6;)
F(twice_changed, return total + ((total = 2) += 2) - 5;)
struct Shop { static int open; int id; };
int Shop::open = 1;
static int close(Shop &s) { return s.open = 0; }
F(shared, Shop s; s.id = 1; Shop::open = 1; return Shop::open + close(s) - 1;)
