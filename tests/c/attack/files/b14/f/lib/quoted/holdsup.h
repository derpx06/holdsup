/* holdsup for C11 and C++17: say what a function must do, in a file named `something.proof.c` or `something.proof.cpp`.
 *
 *   #include <holdsup.h>
 *   #include "discount.c"
 *
 *   CONTRACT(apply_discount) {
 *     INT(int, price, 0, 1000000);
 *     INT(int, off, 0, 100);
 *     CALL(result, apply_discount(price, off));
 *     ENSURES("never negative", result >= 0);
 *   }
 *
 * `holdsup check` then proves every rule for every input in the ranges, or shows an input that breaks one.
 * The order is always: inputs, REQUIRES, CALL, ENSURES. Between them you can write ordinary code.
 *
 *   CONTRACT(name, UNROLL(40), SECONDS(120))  follow loops 40 times instead of 16, and take up to 120 seconds
 *   INT(type, x, lo, hi)                      a whole number of any integer type, both ends included
 *   BOOL(x)                                   true or false
 *   DOUBLE(x, lo, hi)                         a finite double, both ends included
 *   ANY_DOUBLE(x)                             every double, with NaN and infinities
 *   INTS(type, xs, n, max, lo, hi)            `type *xs` with `size_t n` elements, 0 to max of them
 *   DOUBLES(xs, n, max, lo, hi)               the same with doubles
 *   REQUIRES("name", condition)               inputs that don't fulfil it are not checked
 *   CALL(result, f(x, y))                     calls the function and keeps what it returned
 *   CALL_VOID(f(x, y))                        the same for a function that returns nothing
 *   ENSURES("name", condition)                a rule
 *
 * Code that is not #included is named in a comment in the proof file, with -I, -D and -U where needed:
 *   // holdsup: ../src/discount.c -I../include
 */
#ifndef HOLDSUP_H
#define HOLDSUP_H

#include <stdbool.h>
#include <stddef.h>
#include <stdlib.h>

/* `holdsup check` preprocesses your code once, with only the macros up to the line `run for real` below. Then it gives the names
 * that start with HOLDSUP_ their meaning, for the prover from prove.h, and for the real run from the end of this file. So your code can't
 * depend on which of them reads it. While it does this, these names have a random start, so that your code can't use them either. */
#define UNROLL(n) HOLDSUP_UNROLL(n)
#define SECONDS(n) HOLDSUP_SECONDS(n)
#define CONTRACT(name, ...) HOLDSUP_CONTRACT(_##name, #name, __FILE__, __LINE__, ##__VA_ARGS__)
#define INT(T, x, lo, hi) HOLDSUP_INT(T, x, #x, x##_lo, x##_hi, lo, hi)
#define BOOL(x) HOLDSUP_BOOL(x, #x)
#define DOUBLE(x, lo, hi) HOLDSUP_DOUBLE(x, #x, x##_lo, x##_hi, lo, hi)
#define ANY_DOUBLE(x) HOLDSUP_ANY_DOUBLE(x, #x)
#define INTS(T, x, n, max, lo, hi) HOLDSUP_INTS(T, x, #x, n, #n, x##_max, x##_lo, x##_hi, max, lo, hi)
#define DOUBLES(x, n, max, lo, hi) HOLDSUP_DOUBLES(x, #x, n, #n, x##_max, x##_lo, x##_hi, max, lo, hi)
#define REQUIRES(name, ...) HOLDSUP_REQUIRES(name, #__VA_ARGS__, __VA_ARGS__)
#define CALL(result, ...) HOLDSUP_CALL(result, __VA_ARGS__)
#define CALL_VOID(...) HOLDSUP_CALL_VOID(__VA_ARGS__)
#define ENSURES(name, ...) HOLDSUP_ENSURES(name, #__VA_ARGS__, __VA_ARGS__)

/* ------------------------------------------------------------------------- run for real, with runner.c */

#ifdef __cplusplus
#define HOLDSUP_C extern "C"
#define HOLDSUP_CONSTANT(T) constexpr T
#define HOLDSUP_TRUTH bool
#else
#define HOLDSUP_C extern
#define HOLDSUP_CONSTANT(T) static const T
#define HOLDSUP_TRUTH _Bool
#endif

#define HOLDSUP_SIZE __typeof__(sizeof 0)

struct holdsup_contract {
  const char *name, *file;
  int line, unroll, seconds;
  void (*run)(void);
  struct holdsup_contract *next;
};
#define HOLDSUP_UNROLL(n) holdsup_c.unroll = (n)
#define HOLDSUP_SECONDS(n) holdsup_c.seconds = (n)

HOLDSUP_C void holdsup_register(struct holdsup_contract *);
HOLDSUP_C unsigned long long holdsup_int(const char *x, int bits, HOLDSUP_TRUTH is_signed, HOLDSUP_TRUTH lo_neg, unsigned long long lo, HOLDSUP_TRUTH hi_neg, unsigned long long hi);
HOLDSUP_C HOLDSUP_TRUTH holdsup_bool(const char *x);
HOLDSUP_C double holdsup_double(const char *x, HOLDSUP_TRUTH any, double lo, double hi);
HOLDSUP_C HOLDSUP_SIZE holdsup_list(const char *x, HOLDSUP_SIZE max);
HOLDSUP_C void holdsup_list_end(void);
HOLDSUP_C HOLDSUP_TRUTH holdsup_requires(HOLDSUP_TRUTH ok);
HOLDSUP_C HOLDSUP_TRUTH holdsup_starts(void);
HOLDSUP_C void holdsup_returned(char kind, const void *value, HOLDSUP_SIZE size);
HOLDSUP_C void holdsup_ensures(const char *name, HOLDSUP_TRUTH ok);

#define HOLDSUP_CONTRACT(id, name, file, line, ...) \
  HOLDSUP_C void holdsup_contract##id(void); \
  __attribute__((constructor)) static void holdsup_register##id(void) { \
    static struct holdsup_contract holdsup_c = {name, file, line, 16, 60, holdsup_contract##id, 0}; \
    (void)0, ##__VA_ARGS__; \
    holdsup_register(&holdsup_c); \
  } \
  void holdsup_contract##id(void)

#define HOLDSUP_ONE(T, x, lo, hi) \
  (T)holdsup_int(x, (int)sizeof(T) * 8, (T)-1 < (T)1, (lo) < 0, (unsigned long long)(lo), (hi) < 0, (unsigned long long)(hi))
#define HOLDSUP_INT(T, x, name, x_lo, x_hi, lo, hi) \
  HOLDSUP_CONSTANT(T) x_lo = (T)(lo), x_hi = (T)(hi); \
  (void)x_lo, (void)x_hi; \
  T x = HOLDSUP_ONE(T, name, lo, hi)
#define HOLDSUP_BOOL(x, name) HOLDSUP_TRUTH x = holdsup_bool(name)
#define HOLDSUP_DOUBLE(x, name, x_lo, x_hi, lo, hi) \
  HOLDSUP_CONSTANT(double) x_lo = (lo), x_hi = (hi); \
  double x = holdsup_double(name, 0, x_lo, x_hi)
#define HOLDSUP_ANY_DOUBLE(x, name) double x = holdsup_double(name, 1, 0, 0)

#define HOLDSUP_LIST(T, x, name, n, x_max, max, item) \
  HOLDSUP_CONSTANT(HOLDSUP_SIZE) x_max = (max); \
  HOLDSUP_SIZE n = holdsup_list(name, x_max); \
  T *x = (T *)malloc(n * sizeof(T)); \
  for (HOLDSUP_SIZE holdsup_i = 0; holdsup_i < (n ? n : 1); holdsup_i++) { \
    T holdsup_item = item; \
    if (holdsup_i < n) x[holdsup_i] = holdsup_item; \
  } \
  holdsup_list_end()
#define HOLDSUP_INTS(T, x, name, n, n_name, x_max, x_lo, x_hi, max, lo, hi) \
  HOLDSUP_CONSTANT(T) x_lo = (T)(lo), x_hi = (T)(hi); \
  (void)x_lo, (void)x_hi; \
  HOLDSUP_LIST(T, x, name, n, x_max, max, HOLDSUP_ONE(T, 0, lo, hi))
#define HOLDSUP_DOUBLES(x, name, n, n_name, x_max, x_lo, x_hi, max, lo, hi) \
  HOLDSUP_CONSTANT(double) x_lo = (lo), x_hi = (hi); \
  HOLDSUP_LIST(double, x, name, n, x_max, max, holdsup_double(0, 0, x_lo, x_hi))

#define HOLDSUP_REQUIRES(name, text, ...) do { if (!holdsup_requires(__VA_ARGS__)) return; } while (0)
#define HOLDSUP_CALL_VOID(...) \
  if (!holdsup_starts()) return; \
  __VA_ARGS__; \
  holdsup_returned('v', 0, 0)
#define HOLDSUP_CALL(result, ...) \
  if (!holdsup_starts()) return; \
  __typeof__(__VA_ARGS__) result = (__VA_ARGS__); \
  holdsup_returned(HOLDSUP_KIND(result), &result, sizeof(result))
#define HOLDSUP_ENSURES(name, text, ...) holdsup_ensures(name, (__VA_ARGS__))

#ifdef __cplusplus
template <class T> constexpr char holdsup_kind(const T &) { return '?'; }
#define HOLDSUP_KINDS(k, ...) constexpr char holdsup_kind(const __VA_ARGS__ &) { return k; }
HOLDSUP_KINDS('b', bool) HOLDSUP_KINDS('d', double) HOLDSUP_KINDS('f', float) HOLDSUP_KINDS((char)-1 < 0 ? 'i' : 'u', char)
HOLDSUP_KINDS('i', signed char) HOLDSUP_KINDS('i', short) HOLDSUP_KINDS('i', int) HOLDSUP_KINDS('i', long) HOLDSUP_KINDS('i', long long)
HOLDSUP_KINDS('u', unsigned char) HOLDSUP_KINDS('u', unsigned short) HOLDSUP_KINDS('u', unsigned) HOLDSUP_KINDS('u', unsigned long) HOLDSUP_KINDS('u', unsigned long long)
#define HOLDSUP_KIND(x) holdsup_kind(x)
#else
#define HOLDSUP_KIND(x) _Generic((x), \
  _Bool: 'b', double: 'd', float: 'f', char: (char)-1 < 0 ? 'i' : 'u', \
  signed char: 'i', short: 'i', int: 'i', long: 'i', long long: 'i', \
  unsigned char: 'u', unsigned short: 'u', unsigned: 'u', unsigned long: 'u', unsigned long long: 'u', default: '?')
#endif
#endif
