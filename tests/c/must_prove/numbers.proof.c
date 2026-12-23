// holdsup: numbers.c
#include <holdsup.h>
#include <limits.h>
#include <math.h>
#include "numbers.h"

CONTRACT(clamp) {
  INT(int, x, INT_MIN, INT_MAX);
  INT(int, lo, -1000, 1000);
  INT(int, hi, -1000, 1000);
  REQUIRES("the bounds are in order", lo <= hi);
  CALL(r, clamp(x, lo, hi));
  ENSURES("inside", lo <= r && r <= hi);
  ENSURES("the same if it was inside", x < lo || x > hi || r == x);
}

CONTRACT(average) {
  INT(int, a, INT_MIN, INT_MAX);
  INT(int, b, INT_MIN, INT_MAX);
  CALL(r, average(a, b));
  ENSURES("the exact middle, rounded down", r == ((long long)a + b) >> 1);
}

CONTRACT(add_fits) {
  INT(int, a, INT_MIN, INT_MAX);
  INT(int, b, INT_MIN, INT_MAX);
  int sum = 0;
  CALL(ok, add_fits(a, b, &sum));
  long long exact = (long long)a + b;
  ENSURES("says no only if it does not fit", ok == (exact >= INT_MIN && exact <= INT_MAX));
  ENSURES("gives the sum", !ok || sum == exact);
}

CONTRACT(divide) {
  INT(int, a, INT_MIN, INT_MAX);
  INT(int, b, INT_MIN, INT_MAX);
  CALL(r, divide(a, b));
  ENSURES("dividing by one changes nothing", b != 1 || r == a);
}

CONTRACT(rotate) {
  INT(uint32_t, x, 0, UINT32_MAX);
  INT(unsigned, n, 0, UINT_MAX);
  CALL(r, rotate(x, n));
  ENSURES("rotating back gives the same", rotate(r, 32 - (n & 31)) == x);
}

CONTRACT(wrap) {
  INT(uint8_t, a, 0, 255);
  INT(uint8_t, b, 0, 255);
  CALL(r, wrap(a, b));
  ENSURES("keeps the low bits", r == (a + b) % 256);
}

CONTRACT(bits, UNROLL(32)) {
  INT(uint32_t, x, 0, UINT32_MAX);
  CALL(r, bits(x));
  ENSURES("from 0 to 32", r >= 0 && r <= 32);
  ENSURES("zero only for zero", (r == 0) == (x == 0));
}

CONTRACT(fahrenheit) {
  DOUBLE(c, -273.15, 1000);
  CALL(f, fahrenheit(c));
  ENSURES("in range", f >= -460 && f <= 1832);
}

CONTRACT(any_double) {
  ANY_DOUBLE(x);
  CALL(r, fabs(x));
  ENSURES("not negative unless NaN", r >= 0 || x != x);
}

CONTRACT(whole) {
  DOUBLE(x, -1e15, 1e15);
  CALL(n, whole(x));
  ENSURES("rounds down", n <= x && x < n + 1.0);
}

CONTRACT(digit) {
  INT(char, c, CHAR_MIN, CHAR_MAX);
  CALL(d, digit(c));
  ENSURES("in range", d >= -1 && d <= 15);
  ENSURES("nine", c != '9' || d == 9);
}
