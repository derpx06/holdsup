/* What the names in holdsup.h mean to CBMC. See there. */
#ifdef __cplusplus
#define HOLDSUP_C extern "C"
#define HOLDSUP_CONSTANT(T) constexpr T
#define HOLDSUP_TRUTH bool
/* In the `assert` of newer C libraries. look.rs refuses them elsewhere. */
#define __builtin_FILE() ""
#define __builtin_LINE() 0
#else
#define HOLDSUP_C extern
#define HOLDSUP_CONSTANT(T) static const T
#define HOLDSUP_TRUTH _Bool
#endif

/* CBMC doesn't have these words of C23. */
#if !defined __cplusplus && __STDC_VERSION__ >= 202311L
#define bool _Bool
#define true ((_Bool)1)
#define false ((_Bool)0)
#define nullptr ((void *)0)
#endif

#define HOLDSUP_SIZE __typeof__(sizeof 0)

/* The result of CALL is not declared with `auto`, because CBMC reads that as `int` in C++.
 * `any()` in a condition makes the prover go both ways, so a failed rule doesn't hide the ones after it. */
HOLDSUP_C HOLDSUP_TRUTH nondet_holdsup_any(void);
HOLDSUP_C int nondet_holdsup_int(void);
static int holdsup_called;

/* In models.c, for calls that crates/backends puts into the code. */
HOLDSUP_C void *holdsup_there(const void *p, HOLDSUP_SIZE size);
HOLDSUP_C void *holdsup_alive(const void *p);
HOLDSUP_C int holdsup_same(const void *p, const void *q);
HOLDSUP_C void *holdsup_sized_malloc(HOLDSUP_SIZE n);
HOLDSUP_C void *holdsup_sized_calloc(HOLDSUP_SIZE items, HOLDSUP_SIZE size);
HOLDSUP_C void *holdsup_sized_realloc(void *p, HOLDSUP_SIZE n);
HOLDSUP_C long holdsup_index(long i, HOLDSUP_SIZE items);
HOLDSUP_C int holdsup_enum(long value, HOLDSUP_SIZE end);
HOLDSUP_C double holdsup_double(double x);
HOLDSUP_C float holdsup_float(float x);
#define HOLDSUP_MEMORY(which) \
  HOLDSUP_C void *holdsup_##which##_memcpy(void *to, const void *from, HOLDSUP_SIZE n); \
  HOLDSUP_C void *holdsup_##which##_memmove(void *to, const void *from, HOLDSUP_SIZE n); \
  HOLDSUP_C void *holdsup_##which##_memset(void *to, int byte, HOLDSUP_SIZE n);
HOLDSUP_MEMORY(fixed) HOLDSUP_MEMORY(1) HOLDSUP_MEMORY(2) HOLDSUP_MEMORY(4) HOLDSUP_MEMORY(8)

#define HOLDSUP_CONTRACT(id, ...) \
  HOLDSUP_C void holdsup_contract##id(void); \
  void holdsup_contract##id(void)

/* Text that starts with `holdsup|` is read by crates/backends. */
#define HOLDSUP_SAY(ok, text) __CPROVER_assert(ok, "holdsup|" text)
#define HOLDSUP_BEFORE_CALL(what) HOLDSUP_SAY(!holdsup_called, "order|" what " comes after CALL")

#define HOLDSUP_INPUT(name) \
  HOLDSUP_BEFORE_CALL("the input " name); \
  HOLDSUP_SAY(1, "input|" name)
#define HOLDSUP_ANY(T, x, name) \
  T x = 0; \
  __CPROVER_havoc_object(&x); \
  HOLDSUP_INPUT(name)

/* The ends as CBMC reads them. holdsup compares them with those of the real program. */
#define HOLDSUP_RANGE(name, x_lo, x_hi) __CPROVER_input(name " lo", x_lo); __CPROVER_input(name " hi", x_hi)

#define HOLDSUP_INT(T, x, name, x_lo, x_hi, lo, hi) \
  HOLDSUP_ANY(T, x, name); \
  HOLDSUP_CONSTANT(T) x_lo = (T)(lo), x_hi = (T)(hi); \
  HOLDSUP_RANGE(name, x_lo, x_hi); \
  __CPROVER_assume(x_lo <= x && x <= x_hi); \
  __CPROVER_input(name, x)
#define HOLDSUP_BOOL(x, name) HOLDSUP_TRUTH x = nondet_holdsup_int() != 0; HOLDSUP_INPUT(name); __CPROVER_input(name, x)
#define HOLDSUP_ANY_DOUBLE(x, name) HOLDSUP_ANY(double, x, name); __CPROVER_input(name, x)
#define HOLDSUP_DOUBLE(x, name, x_lo, x_hi, lo, hi) HOLDSUP_INT(double, x, name, x_lo, x_hi, lo, hi)

#define HOLDSUP_INTS(T, x, name, n, n_name, x_max, x_lo, x_hi, max, lo, hi) \
  HOLDSUP_ANY(HOLDSUP_SIZE, n, n_name); \
  HOLDSUP_CONSTANT(HOLDSUP_SIZE) x_max = (max); \
  HOLDSUP_CONSTANT(T) x_lo = (T)(lo), x_hi = (T)(hi); \
  HOLDSUP_RANGE(name, x_lo, x_hi); \
  __CPROVER_input(name " max", x_max); \
  __CPROVER_assume(n <= x_max); \
  __CPROVER_input(name " size", n); \
  T *x = (T *)__CPROVER_allocate(n * sizeof(T), 0); \
  for (HOLDSUP_SIZE holdsup_i = 0; holdsup_i < x_max; holdsup_i++) \
    if (holdsup_i < n) { \
      __CPROVER_assume(x_lo <= x[holdsup_i] && x[holdsup_i] <= x_hi); \
      __CPROVER_input(name " item", x[holdsup_i]); \
    }
#define HOLDSUP_DOUBLES(x, ...) HOLDSUP_INTS(double, x, __VA_ARGS__)

#define HOLDSUP_REQUIRES(name, text, ...) \
  do { \
    HOLDSUP_BEFORE_CALL("REQUIRES"); \
    HOLDSUP_SAY(1, "requires|" name " |=| " text); \
    HOLDSUP_TRUTH holdsup_ok = (__VA_ARGS__); \
    __CPROVER_assume(holdsup_ok); \
  } while (0)

/* An assert(0) that the prover must find reachable. If it can't, nothing after it has been checked. */
#define HOLDSUP_REACH(what) do { if (nondet_holdsup_any()) HOLDSUP_SAY(0, "reach|" what); } while (0)

#define HOLDSUP_CALL_VOID(...) \
  HOLDSUP_SAY(!holdsup_called, "order|CALL is used twice"); \
  HOLDSUP_REACH("call"); \
  holdsup_called = 1; \
  __VA_ARGS__
#define HOLDSUP_CALL(result, ...) HOLDSUP_CALL_VOID(__typeof__(__VA_ARGS__) result = (__VA_ARGS__))

#define HOLDSUP_ENSURES(name, text, ...) \
  do { \
    HOLDSUP_SAY(holdsup_called, "order|ENSURES comes before CALL"); \
    HOLDSUP_TRUTH holdsup_ok = (__VA_ARGS__); \
    HOLDSUP_SAY(holdsup_ok, "ensures|" name " |=| " text); \
    HOLDSUP_REACH("rule|" name); \
  } while (0)
