/* Library functions as the prover should see them, where its own version is more exact than what real C libraries promise,
 * or hides that the program stops. */
#include <stddef.h>

int nondet_holdsup_int(void);
_Bool nondet_holdsup_any(void);

/* The standard only fixes the sign. Real libraries return the difference, or -1 and 1. */
static int holdsup_signed(int a, int b) {
  int r = nondet_holdsup_int();
  __CPROVER_assume(a < b ? r < 0 : a > b ? r > 0 : r == 0);
  return r;
}

int strcmp(const char *a, const char *b) {
  size_t i = 0;
  while (a[i] == b[i] && a[i] != 0) i++;
  return holdsup_signed((unsigned char)a[i], (unsigned char)b[i]);
}

int strncmp(const char *a, const char *b, size_t n) {
  size_t i = 0;
  while (i < n && a[i] == b[i] && a[i] != 0) i++;
  return i < n ? holdsup_signed((unsigned char)a[i], (unsigned char)b[i]) : 0;
}

int memcmp(const void *a, const void *b, size_t n) {
  __CPROVER_assert(n == 0 || (__CPROVER_r_ok(a, n) && __CPROVER_r_ok(b, n)), "memcmp reads outside the memory it was given");
  const unsigned char *x = a, *y = b;
  size_t i = 0;
  while (i < n && x[i] == y[i]) i++;
  return i < n ? holdsup_signed(x[i], y[i]) : 0;
}

/* Which zero comes back for 0 and -0 is not specified. */
double fmin(double a, double b) { return a != a ? b : b != b ? a : a < b || (a == b && nondet_holdsup_any()) ? a : b; }
double fmax(double a, double b) { return a != a ? b : b != b ? a : a > b || (a == b && nondet_holdsup_any()) ? a : b; }
float fminf(float a, float b) { return a != a ? b : b != b ? a : a < b || (a == b && nondet_holdsup_any()) ? a : b; }
float fmaxf(float a, float b) { return a != a ? b : b != b ? a : a > b || (a == b && nondet_holdsup_any()) ? a : b; }

void exit(int code) { __CPROVER_assert(0, "the program calls exit()"); __CPROVER_assume(0); }
void _Exit(int code) { __CPROVER_assert(0, "the program calls _Exit()"); __CPROVER_assume(0); }
void abort(void) { __CPROVER_assert(0, "the program calls abort()"); __CPROVER_assume(0); }

/* The same number, without letting CBMC know which one it is. */
double nondet_holdsup_double(void);
float nondet_holdsup_float(void);
double holdsup_double(double x) {
  double y = nondet_holdsup_double();
  __CPROVER_assume((x != x && y != y) || (x == y && !__CPROVER_signd(x) == !__CPROVER_signd(y)));
  return y;
}
float holdsup_float(float x) {
  float y = nondet_holdsup_float();
  __CPROVER_assume((x != x && y != y) || (x == y && !__CPROVER_signf(x) == !__CPROVER_signf(y)));
  return y;
}

/* For the address of something that nobody reads or writes right there. crates/backends/src/look.rs puts calls of these into the code. */
void *holdsup_there(const void *p, size_t size) {
  __CPROVER_assert(__CPROVER_r_ok(p, size), "a pointer that leads nowhere is used to make another address, or a reference");
  return (void *)p;
}
long holdsup_index(long i, size_t items) {
  __CPROVER_assert(0 <= i && (size_t)i < items, "the address of an item outside of its array");
  return i;
}
int holdsup_enum(long value, size_t end) {
  __CPROVER_assert(0 <= value && (size_t)value < end, "a number becomes a value of an enum that has no room for it");
  return value;
}
