/* What the names in holdsup.h mean when clang lists what the code is made of, for crates/backends/src/look.rs. Nothing here ever runs.
 * Every argument has to appear, with the types that it has in prove.h. The names in lower case get the random start too. */
#ifdef __cplusplus
#define HOLDSUP_C extern "C"
#define HOLDSUP_CONSTANT(T) constexpr T
#define HOLDSUP_TRUTH bool
#else
#define HOLDSUP_C extern
#define HOLDSUP_CONSTANT(T) static const T
#define HOLDSUP_TRUTH _Bool
/* gcc's names for types in the system's headers, which clang spells differently or doesn't know. No contract may use them, so another type of the
 * same size will do: clang has no __float128 on ARM. Nothing can depend on the machine here, because its macros are not defined in this step. */
typedef long double HOLDSUP_Float128, HOLDSUP_Float64x;
typedef double HOLDSUP_Float32x, HOLDSUP_Float64;
typedef float HOLDSUP_Float32;
#define _Float128 HOLDSUP_Float128
#define _Float64x HOLDSUP_Float64x
#define _Float32x HOLDSUP_Float32x
#define _Float64 HOLDSUP_Float64
#define _Float32 HOLDSUP_Float32
/* These are in <math.h> on ARM. */
typedef float HOLDSUP_Float32x4 __attribute__((__vector_size__(16)));
typedef double HOLDSUP_Float64x2 __attribute__((__vector_size__(16)));
#define __Float32x4_t HOLDSUP_Float32x4
#define __Float64x2_t HOLDSUP_Float64x2
/* glibc says there which function frees the memory, if the compiler is gcc. Older versions of clang, such as 19, take that for a mistake. */
#define __malloc__(...) __malloc__
#endif

#define HOLDSUP_SIZE __typeof__(sizeof 0)

HOLDSUP_C void HOLDSUP_input(void);
HOLDSUP_C void HOLDSUP_requires(HOLDSUP_TRUTH);
HOLDSUP_C void HOLDSUP_call(void);
HOLDSUP_C void HOLDSUP_rule(const char *, HOLDSUP_TRUTH);

#define HOLDSUP_CONTRACT(id, ...) \
  HOLDSUP_C void HOLDSUP_contract##id(void); \
  void HOLDSUP_contract##id(void)

#define HOLDSUP_INT(T, x, name, x_lo, x_hi, lo, hi) \
  HOLDSUP_CONSTANT(T) x_lo = (T)(lo), x_hi = (T)(hi); \
  T x = x_lo; \
  HOLDSUP_input()
#define HOLDSUP_BOOL(x, name) HOLDSUP_TRUTH x = 0; HOLDSUP_input()
#define HOLDSUP_ANY_DOUBLE(x, name) double x = 0; HOLDSUP_input()
#define HOLDSUP_DOUBLE(x, name, x_lo, x_hi, lo, hi) HOLDSUP_INT(double, x, name, x_lo, x_hi, lo, hi)
#define HOLDSUP_INTS(T, x, name, n, n_name, x_max, x_lo, x_hi, max, lo, hi) \
  HOLDSUP_CONSTANT(HOLDSUP_SIZE) x_max = (max); \
  HOLDSUP_CONSTANT(T) x_lo = (T)(lo), x_hi = (T)(hi); \
  HOLDSUP_SIZE n = x_max; \
  T *x = 0; \
  HOLDSUP_input()
#define HOLDSUP_DOUBLES(x, ...) HOLDSUP_INTS(double, x, __VA_ARGS__)

#define HOLDSUP_REQUIRES(name, text, ...) HOLDSUP_requires((__VA_ARGS__))
#define HOLDSUP_CALL_VOID(...) HOLDSUP_call(); __VA_ARGS__
#define HOLDSUP_CALL(result, ...) HOLDSUP_CALL_VOID(__typeof__(__VA_ARGS__) result = (__VA_ARGS__))
#define HOLDSUP_ENSURES(name, text, ...) HOLDSUP_rule(name, (__VA_ARGS__))
