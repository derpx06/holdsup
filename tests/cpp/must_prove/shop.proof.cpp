// holdsup: shop.cpp
#include <holdsup.h>
#include <climits>
#include <cstring>
#include "shop.hpp"

using shop::Kind;
using shop::Money;

CONTRACT(price) {
  INT(int, cents, 0, 1000000);
  INT(int, k, 0, 2);
  Money full(cents);
  Kind kind = static_cast<Kind>(k);
  CALL(r, shop::price(kind, full));
  ENSURES("never negative", r >= 0);
  ENSURES("never above the full price", r <= cents);
  ENSURES("gifts are free", kind != Kind::Gift || r == 0);
}

CONTRACT(add_money) {
  INT(int, a, -1000000, 1000000);
  INT(int, b, -1000000, 1000000);
  Money x(a), y(b);
  CALL(r, (x + y).value());
  ENSURES("the sum", r == a + b);
}

CONTRACT(take) {
  INT(int, a, 0, 1000000);
  INT(int, n, 0, 1000000);
  Money m(a);
  CALL_VOID(m.take(n).take(1));
  ENSURES("never negative", m.value() >= 0);
}

CONTRACT(swap) {
  INT(int, a, INT_MIN, INT_MAX);
  INT(int, b, INT_MIN, INT_MAX);
  int x = a, y = b;
  CALL_VOID(shop::swap(x, y));
  ENSURES("the other way around", x == b && y == a);
}

static int scaled(int x, int by = 3) { return x * by; }
CONTRACT(default_argument) {
  INT(int, x, -100, 100);
  CALL(r, scaled(x));
  ENSURES("three times", r == x + x + x);
}

static double mean(const double *xs, size_t n) {
  double s = 0;
  for (size_t i = 0; i < n; i++) s += xs[i];
  return n == 0 ? 0 : s / static_cast<double>(n);
}
CONTRACT(mean) {
  DOUBLES(xs, n, 2, 0, 100);
  CALL(r, mean(xs, n));
  ENSURES("in range", r >= 0 && r <= 100);
}

struct Counter {
  static int made;
  int id;
  Counter() : id(++made) {}
};
int Counter::made = 0;
static int second() { Counter a, b; return b.id * 10 + a.id; }
CONTRACT(constructors) {
  CALL(r, second());
  ENSURES("in order", r == 21);
}

static size_t length(int n) {
  char s[8];
  std::memcpy(s, "abcdefg", sizeof s);
  s[n] = '\0';
  return std::strlen(s);
}
CONTRACT(c_library) {
  INT(int, n, 0, 7);
  CALL(r, length(n));
  ENSURES("stops at the end", r == static_cast<size_t>(n));
}

// CBMC alone reads `(b) - 1` after another operator as a cast.
static int brackets(int a, int b) { return a - (b)-1 + 2 * (a)-b; }
CONTRACT(brackets) {
  INT(int, a, -1000, 1000);
  INT(int, b, -1000, 1000);
  CALL(r, brackets(a, b));
  ENSURES("as in school", r == 3 * a - 2 * b - 1);
}
