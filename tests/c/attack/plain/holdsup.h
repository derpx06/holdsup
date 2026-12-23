/* holdsup.h without holdsup: inputs come from the environment, and each rule prints whether it held. */
#ifndef PLAIN_H
#define PLAIN_H
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#define UNROLL(n)
#define SECONDS(n)
#define CONTRACT(name, ...) static void c_##name(void); __attribute__((constructor(65000))) static void k_##name(void) { \
  if (getenv("ONLY") && plain_same(getenv("ONLY"), #name)) { c_##name(); fflush(stdout); exit(0); } } static void c_##name(void)
static int plain_same(const char *a, const char *b) { while (*a && *a == *b) a++, b++; return *a == *b; }
static inline long long plain_input(const char *n) { const char *s = getenv(n); return s ? strtoll(s, 0, 0) : 0; }
/* An input that the contract doesn't allow says nothing. */
#define INT(T, x, lo, hi) T x = (T)plain_input(#x); if ((__int128)x < (__int128)(lo) || (__int128)x > (__int128)(hi)) return
#define BOOL(x) bool x = plain_input(#x)
#define DOUBLE(x, lo, hi) double x = getenv(#x) ? strtod(getenv(#x), 0) : 0
#define ANY_DOUBLE(x) DOUBLE(x, 0, 0)
#define INTS(T, x, n, max, lo, hi) size_t n = max; T *x = (T *)calloc(n + 1, sizeof(T)); if (n) x[n - 1] = 7654321
#define REQUIRES(name, ...) if (!(__VA_ARGS__)) return
#define CALL(r, ...) __typeof__(__VA_ARGS__) r = (__VA_ARGS__)
#define CALL_VOID(...) __VA_ARGS__
#define ENSURES(name, ...) printf("%s\t%s\n", (__VA_ARGS__) ? "true" : "FALSE", name)
#endif
