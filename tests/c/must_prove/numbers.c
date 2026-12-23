#include "numbers.h"
#include <limits.h>
#include <math.h>

int clamp(int x, int lo, int hi) { return x < lo ? lo : x > hi ? hi : x; }

int average(int a, int b) { return (a & b) + ((a ^ b) >> 1); }

bool add_fits(int a, int b, int *sum) {
  if (b > 0 ? a > INT_MAX - b : a < INT_MIN - b) return false;
  *sum = a + b;
  return true;
}

int divide(int a, int b) {
  if (b == 0 || (a == INT_MIN && b == -1)) return 0;
  return a / b;
}

uint32_t rotate(uint32_t x, unsigned n) {
  n &= 31;
  return n == 0 ? x : x << n | x >> (32 - n);
}

uint8_t wrap(uint8_t a, uint8_t b) { return (uint8_t)(a + b); }

int bits(uint32_t x) {
  int n = 0;
  for (; x; x &= x - 1) n++;
  return n;
}

double fahrenheit(double c) { return c * 9 / 5 + 32; }

long whole(double x) { return (long)floor(x); }

int digit(char c) {
  switch (c) {
    case '0' ... '9': return c - '0';
    case 'a': case 'b': case 'c': case 'd': case 'e': case 'f': return c - 'a' + 10;
    default: return -1;
  }
}
