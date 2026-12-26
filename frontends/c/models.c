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

/* The pointers have to lead to something even for a length of 0. Compilers take that for granted, and leave out tests for NULL that come later. */
#define HOLDSUP_READS(from, n) __CPROVER_assert((from) != 0 && __CPROVER_r_ok(from, n), "this reads outside the memory it was given")
#define HOLDSUP_WRITES(to, n) __CPROVER_assert((to) != 0 && __CPROVER_w_ok(to, n), "this writes outside the memory it was given")
#define HOLDSUP_APART(to, from, n) \
  __CPROVER_assert(!__CPROVER_same_object(to, from) || (const char *)(from) >= (char *)(to) + (n) || (char *)(to) >= (const char *)(from) + (n), "memory that overlaps is copied")

int strncmp(const char *a, const char *b, size_t n) {
  HOLDSUP_READS(a, 0);
  HOLDSUP_READS(b, 0);
  size_t i = 0;
  while (i < n && a[i] == b[i] && a[i] != 0) i++;
  return i < n ? holdsup_signed((unsigned char)a[i], (unsigned char)b[i]) : 0;
}

int memcmp(const void *a, const void *b, size_t n) {
  HOLDSUP_READS(a, n);
  HOLDSUP_READS(b, n);
  const unsigned char *x = a, *y = b;
  size_t i = 0;
  while (i < n && x[i] == y[i]) i++;
  return i < n ? holdsup_signed(x[i], y[i]) : 0;
}

char *strncpy(char *to, const char *from, size_t n) {
  HOLDSUP_READS(from, 0);
  HOLDSUP_WRITES(to, n);
  HOLDSUP_APART(to, from, n);
  _Bool over = 0;
  for (size_t i = 0; i < n; i++) {
    to[i] = over ? 0 : from[i];
    over = to[i] == 0;
  }
  return to;
}

char *strchr(const char *text, int byte) {
  while (*text != (char)byte && *text != 0) text++;
  return *text == (char)byte ? (char *)text : 0;
}
char *strrchr(const char *text, int byte) {
  const char *last = 0;
  size_t i = 0;
  do if (text[i] == (char)byte) last = text + i; while (text[i++] != 0);
  return (char *)last;
}
double copysign(double x, double sign) { return !__CPROVER_signd(x) == !__CPROVER_signd(sign) ? x : -x; }
float copysignf(float x, float sign) { return !__CPROVER_signf(x) == !__CPROVER_signf(sign) ? x : -x; }

/* CBMC leaves out the last items if the length is only known while the code runs and the items are larger than a byte. Its own versions are left
 * for lengths that are written in the code and for lists of `char`: crates/backends/src/look.rs says which call gets which of these. */
void *holdsup_fixed_memcpy(void *to, const void *from, size_t n) { HOLDSUP_READS(from, 0); HOLDSUP_WRITES(to, 0); return __builtin___memcpy_chk(to, from, n, n); }
void *holdsup_fixed_memmove(void *to, const void *from, size_t n) { HOLDSUP_READS(from, 0); HOLDSUP_WRITES(to, 0); return __builtin___memmove_chk(to, from, n, n); }
void *holdsup_fixed_memset(void *to, int byte, size_t n) { HOLDSUP_WRITES(to, 0); return __builtin___memset_chk(to, byte, n, n); }

/* Item by item, for items that are made of a T, or of as many of them. */
#define HOLDSUP_ITEMS(size, T) \
  void *holdsup_##size##_memcpy(void *to, const void *from, size_t n) { \
    HOLDSUP_APART(to, from, n); \
    HOLDSUP_READS(from, n); \
    HOLDSUP_WRITES(to, n); \
    __CPROVER_assert(n % size == 0, "a length that is not one of whole items"); \
    for (size_t i = 0; i < n / size; i++) ((T *)to)[i] = ((const T *)from)[i]; \
    return to; \
  } \
  void *holdsup_##size##_memmove(void *to, const void *from, size_t n) { \
    T all[HOLDSUP_MOST]; \
    HOLDSUP_READS(from, n); \
    HOLDSUP_WRITES(to, n); \
    __CPROVER_assert(n % size == 0, "a length that is not one of whole items"); \
    __CPROVER_assert(n / size <= HOLDSUP_MOST, "unwinding assertion for memmove"); \
    for (size_t i = 0; i < n / size; i++) all[i] = ((const T *)from)[i]; \
    for (size_t i = 0; i < n / size; i++) ((T *)to)[i] = all[i]; \
    return to; \
  } \
  void *holdsup_##size##_memset(void *to, int byte, size_t n) { \
    HOLDSUP_WRITES(to, n); \
    __CPROVER_assert(n % size == 0, "a length that is not one of whole items"); \
    for (size_t i = 0; i < n / size; i++) ((T *)to)[i] = (T)((unsigned char)byte * (T)0x0101010101010101ul); \
    return to; \
  }
/* As many items as CBMC keeps apart in an array. */
#define HOLDSUP_MOST 64
HOLDSUP_ITEMS(1, unsigned char)
HOLDSUP_ITEMS(2, unsigned short)
HOLDSUP_ITEMS(4, unsigned)
HOLDSUP_ITEMS(8, unsigned long)

/* For anything else, up to 8 bytes at a time. Their places are numbers that CBMC knows, without which it takes far longer. */
struct holdsup_some { unsigned long all; unsigned half; unsigned char rest[3]; };
#define HOLDSUP_LOAD(s, from, left) \
  if ((left) >= 8) s.all = *(const unsigned long *)(from); \
  else { \
    size_t k = (left) >= 4 ? 4 : 0; \
    if (k) s.half = *(const unsigned *)(from); \
    if (k < (left)) s.rest[0] = ((const unsigned char *)(from))[k]; \
    if (k + 1 < (left)) s.rest[1] = ((const unsigned char *)(from))[k + 1]; \
    if (k + 2 < (left)) s.rest[2] = ((const unsigned char *)(from))[k + 2]; \
  }
#define HOLDSUP_STORE(s, to, left) \
  if ((left) >= 8) *(unsigned long *)(to) = s.all; \
  else { \
    size_t k = (left) >= 4 ? 4 : 0; \
    if (k) *(unsigned *)(to) = s.half; \
    if (k < (left)) ((unsigned char *)(to))[k] = s.rest[0]; \
    if (k + 1 < (left)) ((unsigned char *)(to))[k + 1] = s.rest[1]; \
    if (k + 2 < (left)) ((unsigned char *)(to))[k + 2] = s.rest[2]; \
  }

void *memcpy(void *to, const void *from, size_t n) {
  HOLDSUP_APART(to, from, n);
  HOLDSUP_READS(from, n);
  HOLDSUP_WRITES(to, n);
  for (size_t i = 0; i < n; i += 8) {
    struct holdsup_some s;
    HOLDSUP_LOAD(s, (const char *)from + i, n - i)
    HOLDSUP_STORE(s, (char *)to + i, n - i)
  }
  return to;
}
void *memmove(void *to, const void *from, size_t n) {
  unsigned long all[HOLDSUP_MOST];
  struct holdsup_some s;
  HOLDSUP_READS(from, n);
  HOLDSUP_WRITES(to, n);
  __CPROVER_assert(n <= sizeof all, "unwinding assertion for memmove");
  for (size_t i = 0; i < n; i += 8) {
    HOLDSUP_LOAD(s, (const char *)from + i, n - i)
    if (n - i >= 8) all[i / 8] = s.all;
  }
  for (size_t i = 0; i < n; i += 8) {
    if (n - i >= 8) s.all = all[i / 8];
    HOLDSUP_STORE(s, (char *)to + i, n - i)
  }
  return to;
}
void *memset(void *to, int byte, size_t n) {
  unsigned char b = (unsigned char)byte;
  struct holdsup_some s = {b * 0x0101010101010101ul, b * 0x01010101u, {b, b, b}};
  HOLDSUP_WRITES(to, n);
  for (size_t i = 0; i < n; i += 8) HOLDSUP_STORE(s, (char *)to + i, n - i)
  return to;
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

/* CBMC gives NULL for a size that it has no room for. Compilers leave out memory that nobody needs, and take it as there. */
#define HOLDSUP_LARGEST (((size_t)-1 >> 1) >> 12)
#define HOLDSUP_SIZED(ok) __CPROVER_assert(ok, "this asks for more memory than the prover knows. It would say that there is none, and a compiler can leave such a call out and go on as if there was")
void *malloc(size_t n);
void *calloc(size_t items, size_t size);
void *realloc(void *p, size_t n);
void *holdsup_sized_malloc(size_t n) { HOLDSUP_SIZED(n < HOLDSUP_LARGEST); return malloc(n); }
void *holdsup_sized_calloc(size_t items, size_t size) { HOLDSUP_SIZED(size == 0 || items < HOLDSUP_LARGEST / size); return calloc(items, size); }
void *holdsup_sized_realloc(void *p, size_t n) { HOLDSUP_SIZED(n < HOLDSUP_LARGEST); return realloc(p, n); }
/* For the address of something that nobody reads or writes right there. crates/backends/src/look.rs puts calls of these into the code. */
void *holdsup_there(const void *p, size_t size) {
  __CPROVER_assert(__CPROVER_r_ok(p, size), "a pointer that leads nowhere is used to make another address, or a reference");
  return (void *)p;
}
/* A pointer whose value counts. CBMC never uses an address again and never lets two variables touch, so it would decide what no compiler promises. */
#pragma CPROVER check push
#pragma CPROVER check disable "pointer-primitive"
void *holdsup_alive(const void *p) {
  __CPROVER_assert(p == 0 || __CPROVER_r_ok(p, 0), "a pointer is compared although its memory is gone, by `free`, `realloc` or the end of a block or function. New memory can have the same address");
  return (void *)p;
}
static int holdsup_touch(const void *p, const void *q) { return __CPROVER_POINTER_OFFSET(p) == __CPROVER_OBJECT_SIZE(p) && __CPROVER_POINTER_OFFSET(q) == 0; }
int holdsup_same(const void *p, const void *q) {
  holdsup_alive(p);
  holdsup_alive(q);
  __CPROVER_assert(p == 0 || q == 0 || __CPROVER_same_object(p, q) || !(holdsup_touch(p, q) || holdsup_touch(q, p)),
    "a pointer just past the end of one variable is compared with the start of another one, which can be the same address");
  return p == q;
}
#pragma CPROVER check pop
long holdsup_index(long i, size_t items) {
  __CPROVER_assert(0 <= i && (size_t)i < items, "the address of an item outside of its array");
  return i;
}
int holdsup_enum(long value, size_t end) {
  __CPROVER_assert(0 <= value && (size_t)value < end, "a number becomes a value of an enum that has no room for it");
  return value;
}
