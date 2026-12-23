#include <holdsup.h>
#include <assert.h>
#include <climits>

class Money {
  int cents;

public:
  explicit Money(int c) : cents(c) {}
  int minus(const Money &o) const { return cents - o.cents; }
};

CONTRACT(minus) {
  INT(int, a, 0, 1000);
  INT(int, b, 0, 1000);
  Money x(a), y(b);
  CALL(r, x.minus(y));
  ENSURES("never negative", r >= 0);
  ENSURES("ok: never above", r <= a);
}

static void add(int x, int &total) { total += x; }
CONTRACT(through_a_reference) {
  INT(int, x, 0, 10);
  int total = 5;
  CALL_VOID(add(x, total));
  ENSURES("unchanged", total == 5);
}

enum class Level : signed char { Low = -1, Mid, High };
static int number(Level l) { return static_cast<int>(l); }
CONTRACT(enum_class) {
  INT(int, n, -1, 1);
  CALL(r, number(static_cast<Level>(n)));
  ENSURES("not negative", r >= 0);
}

static bool same(double a, double b) { return a + b - b == a; }
CONTRACT(rounding) {
  DOUBLE(a, 0, 1);
  DOUBLE(b, 0, 1);
  CALL(r, same(a, b));
  ENSURES("exact", r);
}

static int next(int x) { return x + 1; }
CONTRACT(signed_overflow) { INT(int, x, 0, INT_MAX); CALL(r, next(x)); }

static int divide(int a, int b) { return a / b; }
CONTRACT(min_by_minus_one) { INT(int, a, INT_MIN, INT_MIN + 5); INT(int, b, -3, -1); CALL(r, divide(a, b)); }

static long shift(int n) { return 1L << n; }
CONTRACT(shift_too_far) { INT(int, n, 0, 64); CALL(r, shift(n)); }

struct Stack {
  int items[3];
  int size;
  Stack() : size(0) {}
  void push(int x) { items[size++] = x; }
};
static int fill(int n) {
  Stack s;
  for (int i = 0; i < n; i++) s.push(i);
  return s.size;
}
CONTRACT(stack_too_small) { INT(int, n, 0, 4); CALL(r, fill(n)); }

static int read(const int *p) { return *p; }
CONTRACT(null) { INT(int, x, 0, 3); CALL(r, read(x == 2 ? nullptr : &x)); }

// A reference to nothing, although nobody reads it. The input is next to no number in the code.
static int hit(int x) { return (x ^ 5921370) == 3052011; }
static int stock = 3;
static void touch(int &item) { (void)item; }
static int no_item(int x) { int *at[2] = {&stock, 0}; touch(*at[hit(x)]); return 0; }
CONTRACT(no_item) { INT(int, x, 0, 100000000); CALL(r, no_item(x)); }
static int no_name(int x) { int *at[2] = {&stock, 0}; const int &r = *at[hit(x)]; (void)r; return 0; }
CONTRACT(no_name) { INT(int, x, 0, 100000000); CALL(r, no_name(x)); }
struct Shelf { int count; int size() { return 5; } };
static int no_shelf(int x) { Shelf s; s.count = 1; Shelf *at[2] = {&s, 0}; return at[hit(x)]->size(); }
CONTRACT(no_shelf) { INT(int, x, 0, 100000000); CALL(r, no_shelf(x)); }
static int &count_of(Shelf *s) { return s->count; }
static int no_count(int x) { Shelf s; s.count = 1; Shelf *at[2] = {&s, 0}; int &c = count_of(at[hit(x)]); (void)c; return 0; }
CONTRACT(no_count) { INT(int, x, 0, 100000000); CALL(r, no_count(x)); }

// The prover takes the values of such an enum for signed ones, unless holdsup converts them.
enum class Tone : unsigned char { Low = 1, High = 200 };
static Tone loud(int x) { return (x ^ 5921370) == 3052011 ? Tone::High : Tone::Low; }
static int tone(int x) { return static_cast<int>(loud(x)); }
CONTRACT(tone) { INT(int, x, 0, 100000000); CALL(r, tone(x)); ENSURES("small", r < 100); }
static bool louder(int x) { return loud(x) > Tone::Low; }
CONTRACT(louder) { INT(int, x, 0, 100000000); CALL(r, louder(x)); ENSURES("never", !r); }
enum Old : unsigned short { NEW, OLD = 40000 };
static int age(int x) { Old o = (x ^ 5921370) == 3052011 ? OLD : NEW; return o; }
CONTRACT(age) { INT(int, x, 0, 100000000); CALL(r, age(x)); ENSURES("zero", r <= 0); }
enum Code : unsigned char { FIRST, LAST = 255 };
static int next_code(int x) { int last = LAST; if ((x ^ 5921370) != 3052011) return 0; Code next = (Code)(last + 1); return next == FIRST; }
CONTRACT(next_code) { INT(int, x, 0, 100000000); CALL(r, next_code(x)); ENSURES("zero", r == 0); }
static int checked(int x) { assert((x ^ 5921370) != 3052011); return x / 2; }
CONTRACT(checked) { INT(int, x, 0, 100000000); CALL(r, checked(x)); }
static int binary(int x) { return (x ^ 5921370) == 3052011 ? 0b101 : 0; }
CONTRACT(binary) { INT(int, x, 0, 100000000); CALL(r, binary(x)); ENSURES("never five", r != 5); }
static int small_choice(int x) { return x > 9000000 ? x : (x ^ 5921370) == 3052011; }
CONTRACT(small_choice) { INT(int, x, 0, 100000000); CALL(r, small_choice(x)); ENSURES("never one", r != 1); }
