#include <holdsup.h>
#include <assert.h>

// Ordinary C++ that has to stay provable, next to what is refused in must_refuse.
enum class Colour : unsigned char { Red, Green, Blue };
enum Level { LOW, MID = 5, HIGH };
enum Shift : int { EARLY = -1, NONE, LATE };
static int weight(Colour c) { return static_cast<int>(c) * 10; }
static int colour(int n) { Colour c = static_cast<Colour>(n); return c == Colour::Blue ? 99 : weight(c); }
CONTRACT(colour) { INT(int, n, 0, 255); CALL(r, colour(n)); ENSURES("by number", r == (n == 2 ? 99 : n * 10)); }
static int around(int n) { return static_cast<int>(static_cast<Colour>(n)); }
CONTRACT(around) { INT(int, n, 0, 1000); CALL(r, around(n)); ENSURES("the low byte", r == n % 256); }
static int level(int n) { Level l = static_cast<Level>(n); return l < MID ? 0 : 1; }
CONTRACT(level) { INT(int, n, 0, 7); CALL(r, level(n)); ENSURES("from five on", r == (n >= 5)); }
static int shifted(int n) { Shift s = static_cast<Shift>(n - 1); return s + 1; }
CONTRACT(shifted) { INT(int, n, 0, 2); CALL(r, shifted(n)); ENSURES("the same", r == n); }

struct Account { int id, cents; };
struct Till { int cents; explicit Till(int c) : cents(c) {} bool empty() const { return cents == 0; } };
static int &balance(Account &a) { return a.cents; }
static void pay(int &cents, int by) { cents -= by; }
static int left(int have, int by) { Account a = {1, have}; pay(balance(a), by); balance(a) += 1; return a.cents; }
CONTRACT(left) { INT(int, have, 0, 1000); INT(int, by, 0, 1000); CALL(r, left(have, by)); ENSURES("the rest", r == have - by + 1); }
static int total = 1;
static int &counter() { return total; }
static int add(int n) { int before = counter(); counter() += n; return counter() - before; }
CONTRACT(add) { INT(int, n, 0, 1000); CALL(r, add(n)); ENSURES("what was added", r == n); }
static int own(int n) { int &m = n; m++; pay(n, 2); return n; }
CONTRACT(own) { INT(int, n, 0, 1000); CALL(r, own(n)); ENSURES("one less", r == n - 1); }
static bool nothing(const Till *a) { return a->empty(); }
CONTRACT(nothing) { INT(int, n, 0, 10); Till a(n); CALL(r, nothing(&a)); ENSURES("if there is none", r == (n == 0)); }
static const int LIMIT = 10;
static int most = LIMIT * 2;
static int capped(int n, int at = LIMIT) { return n > at ? at : n; }
CONTRACT(capped) { INT(int, n, 0, 1000); CALL(r, capped(n) + most); ENSURES("at most thirty", r <= 30); }
enum class Kind : unsigned char { None, Some = 4, Many = 9 };
static int kind(int n) { Kind k = static_cast<Kind>(n); if (k >= Kind::Many) return 3; switch (k) { case Kind::None: return 0; case Kind::Some: return 1; default: return 2; } }
CONTRACT(kind) { INT(int, n, 0, 255); CALL(r, kind(n)); ENSURES("each", r == (n >= 9 ? 3 : n == 0 ? 0 : n == 4 ? 1 : 2)); }
static double share(bool ok, int n) { return ok ? n : 0.5; }
CONTRACT(share) { INT(int, n, 1, 100); BOOL(ok); CALL(r, share(ok, n)); ENSURES("positive", r > 0.0); }
static int half(int n) { assert(n >= 0); return n / 2; }
CONTRACT(half) { INT(int, n, 0, 100); CALL(r, half(n)); ENSURES("not more", r <= n); }
static int binary(int x) { return x + 0b101; }
CONTRACT(binary) { INT(int, x, 0, 5); CALL(r, binary(x)); ENSURES("five more", r == x + 5); }
static int choice(int x) { return x > 2 ? x : x == 1; }
CONTRACT(small_choice) { INT(int, x, 0, 5); CALL(r, choice(x)); ENSURES("same", x <= 2 || r == x); ENSURES("a bool", x > 2 || r == (x == 1 ? 1 : 0)); }
