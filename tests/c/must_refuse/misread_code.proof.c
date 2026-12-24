#include <holdsup.h>
#include <math.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { if (rare(x)) { __VA_ARGS__ } return 0; }

F(generic, char c = 1; return _Generic(c + 0, int: 1, default: 0);)
CONTRACT(generic) { INT(int, x, 0, 100000000); CALL(r, generic(x)); ENSURES("zero", r == 0); }
F(size_of_choice, char a = 1; char b = 2; return sizeof(x ? a : b) - 1;)
CONTRACT(size_of_choice) { INT(int, x, 0, 100000000); CALL(r, size_of_choice(x)); ENSURES("zero", r == 0); }
F(same_type, return __builtin_types_compatible_p(int, signed int);)
CONTRACT(same_type) { INT(int, x, 0, 100000000); CALL(r, same_type(x)); ENSURES("zero", r == 0); }
F(size_of_object, char a[8]; return __builtin_object_size(a, 0) == 8;)
CONTRACT(size_of_object) { INT(int, x, 0, 100000000); CALL(r, size_of_object(x)); ENSURES("zero", r == 0); }
F(known_constant, return __builtin_constant_p("abc");)
CONTRACT(known_constant) { INT(int, x, 0, 100000000); CALL(r, known_constant(x)); ENSURES("zero", r == 0); }
F(mixed_overflow, unsigned char c; return __builtin_add_overflow(200, 100, &c);)
CONTRACT(mixed_overflow) { INT(int, x, 0, 100000000); CALL(r, mixed_overflow(x)); ENSURES("zero", r == 0); }
F(sign_of_infinity, return __builtin_isinf(-INFINITY) < 0;)
CONTRACT(sign_of_infinity) { INT(int, x, 0, 100000000); CALL(r, sign_of_infinity(x)); ENSURES("zero", r == 0); }

// What only the hardware or the layout in memory decides.
F(misaligned, char b[8] = {0}; int *p = (int *)(b + 1); *p = 5; return 0;)
CONTRACT(misaligned) { INT(int, x, 0, 100000000); CALL(r, misaligned(x)); ENSURES("zero", r == 0); }
F(address_as_number, char a[4]; char b[3]; return (((uintptr_t)b & 15) + ((uintptr_t)a & 4095)) != 0;)
CONTRACT(address_as_number) { INT(int, x, 0, 100000000); CALL(r, address_as_number(x)); ENSURES("zero", r == 0); }
F(odd_bool, _Bool b; memset(&b, 5, 1); return b + 0 == 5;)
CONTRACT(odd_bool) { INT(int, x, 0, 100000000); CALL(r, odd_bool(x)); ENSURES("zero", r == 0); }
F(through_void, float f = 1; void *p = &f; int *i = p; return *i == 1065353216;)
CONTRACT(through_void) { INT(int, x, 0, 100000000); CALL(r, through_void(x)); ENSURES("zero", r == 0); }
union Both { int i; int f; };
F(part_of_union, union Both u; int *i = &u.i; int *f = &u.f; *i = 1; *f = 2; return *i == 2;)
CONTRACT(part_of_union) { INT(int, x, 0, 100000000); CALL(r, part_of_union(x)); ENSURES("zero", r == 0); }

// What can't be changed.
F(change_text, char *s = "abc"; s[0] = 'x'; return 0;)
CONTRACT(change_text) { INT(int, x, 0, 100000000); CALL(r, change_text(x)); ENSURES("zero", r == 0); }
F(change_constant, const int c = 5; *(int *)&c = 6; return c - 6 == 0;)
CONTRACT(change_constant) { INT(int, x, 0, 100000000); CALL(r, change_constant(x)); ENSURES("zero", r == 0); }

F(empty_switch, switch (10 / (x - 7654321)) {} return 0;)
CONTRACT(empty_switch) { INT(int, x, 0, 100000000); CALL(r, empty_switch(x)); ENSURES("zero", r == 0); }

static int choose(int n, ...) { return n; }
F(any_number, return choose(1, 2, 3);)
CONTRACT(any_number) { INT(int, x, 0, 100000000); CALL(r, any_number(x)); ENSURES("zero", r == 0); }
F(label, static void *to[] = {&&end}; goto *to[0]; end: return 1;)
CONTRACT(label) { INT(int, x, 0, 100000000); CALL(r, label(x)); ENSURES("zero", r == 0); }

CONTRACT(literal_in_front) { INT(int, x, 0, 5); CALL(r, 0[(int[]){x}]); ENSURES("same", r == x); }

// Where texts are, and what is between the parts of a struct.
F(where_texts_are, return "bc" == &"abc"[1];)
CONTRACT(where_texts_are) { INT(int, x, 0, 100000000); CALL(r, where_texts_are(x)); ENSURES("zero", r == 0); }
struct Gap { char a; int b; };
F(gaps, struct Gap g, h; memset(&g, 1, sizeof g); memset(&h, 2, sizeof h); g.a = h.a; g.b = h.b; return memcmp(&g, &h, sizeof g) == 0;)
CONTRACT(gaps) { INT(int, x, 0, 100000000); CALL(r, gaps(x)); ENSURES("zero", r == 0); }
F(two_uses, void *m = calloc(1, 4); if (!m) return 0; float *f = m; int *i = m; *f = 1; *i = 1; return *f == 1;)
CONTRACT(two_uses) { INT(int, x, 0, 100000000); CALL(r, two_uses(x)); ENSURES("zero", r == 0); }

union Real { long i; double d; };
F(nan_bits, union Real u; u.d = 0.0; u.d /= u.d; return u.i < 0;)
CONTRACT(nan_bits) { INT(int, x, 0, 100000000); CALL(r, nan_bits(x)); ENSURES("zero", r == 0); }
F(nan_copied, double d = 0; d /= d; long i; memcpy(&i, &d, 8); return i < 0;)
CONTRACT(nan_copied) { INT(int, x, 0, 100000000); CALL(r, nan_copied(x)); ENSURES("zero", r == 0); }
static int narrow(int x) { return x; }
F(other_function, long (*p)(long) = (long (*)(long))narrow; return p(5) - 5;)
CONTRACT(other_function) { INT(int, x, 0, 100000000); CALL(r, other_function(x)); ENSURES("zero", r == 0); }
F(bytes_as_rows, char b[24] = {0}; int (*p)[3] = (int (*)[3])b; p[1][2] = 4; return p[1][2] - 4;)
CONTRACT(bytes_as_rows) { INT(int, x, 0, 100000000); CALL(r, bytes_as_rows(x)); ENSURES("zero", r == 0); }
// From one part of a struct into the next one. Neither CBMC nor a sanitizer sees that.
struct Parts { int first[2]; int second; };
struct Two { int a, b; };
static int into_the_next(int x) { struct Parts p = {{1, 2}, 3}; int *q = p.first; if ((x ^ 5921370) == 3052011) q[2] = 9; return p.second; }
CONTRACT(into_the_next) { INT(int, x, 0, 100000000); CALL(r, into_the_next(x)); ENSURES("three", r == 3); }
static int first_of(const int *row) { return row[2]; }
static int next_row(int x) { int grid[2][2] = {{1, 2}, {3, 4}}; return first_of(grid[0]) - 3; }
CONTRACT(next_row) { INT(int, x, 0, 100000000); CALL(r, next_row(x)); ENSURES("zero", r == 0); }
static int past_member(int x) { struct Parts p = {{1, 2}, 3}; struct Two t = {4, 5}; int *q = &t.a; if ((x ^ 5921370) == 3052011) q[1] = 9; return p.second + t.b; }
CONTRACT(past_member) { INT(int, x, 0, 100000000); CALL(r, past_member(x)); ENSURES("eight", r == 8); }
static void clear(int *p) { memset(p, 0, 8); }
static int cleared(int x) { struct Two t = {4, 5}; if ((x ^ 5921370) == 3052011) clear(&t.a); return t.b; }
CONTRACT(cleared) { INT(int, x, 0, 100000000); CALL(r, cleared(x)); ENSURES("five", r == 5); }
// CBMC stores one member after the other, so the second one sees the first one changed.
struct Pair { int a, b; };
F(swapped, struct Pair p = {1, 0}; p = (struct Pair){p.b, p.a}; return p.b - 1;)
CONTRACT(swapped) { INT(int, x, 0, 100000000); CALL(r, swapped(x)); ENSURES("zero", r == 0); }
static void turn(struct Pair *to, const struct Pair *from) { *to = (struct Pair){from->b, from->a}; }
F(swapped_there, struct Pair p = {1, 0}; turn(&p, &p); return p.b - 1;)
CONTRACT(swapped_there) { INT(int, x, 0, 100000000); CALL(r, swapped_there(x)); ENSURES("zero", r == 0); }
// Only the first one gets it.
F(ranges, int limit = x > 5 ? 5 : 1; int all[4] = {[0 ... 3] = limit}; return all[1] - 5;)
CONTRACT(ranges) { INT(int, x, 0, 100000000); CALL(r, ranges(x)); ENSURES("zero", r == 0); }
// The type is `int`, not `signed char`.
F(type_of_choice, signed char low = 5, high = 9; __typeof__(x > 3 ? low : high) sum = 300; return sum == 300;)
CONTRACT(type_of_choice) { INT(int, x, 0, 100000000); CALL(r, type_of_choice(x)); ENSURES("zero", r == 0); }
F(size_of_narrow_choice, signed char low = 5, high = 9; return sizeof(x > 3 ? low : high) == 4;)
CONTRACT(size_of_narrow_choice) { INT(int, x, 0, 100000000); CALL(r, size_of_narrow_choice(x)); ENSURES("zero", r == 0); }
// The compiler gives back a null pointer instead.
static int *own(int v) { int kept = v; return &kept; }
F(own_address, return own(x) == NULL;)
CONTRACT(own_address) { INT(int, x, 0, 100000000); CALL(r, own_address(x)); ENSURES("zero", r == 0); }
// CBMC gives a comparison the type `_Bool`, and leaves out what the size of a parameter does.
F(type_of_comparison, __typeof__(x > -1) seats = 1; seats += 1; return seats == 2;)
CONTRACT(type_of_comparison) { INT(int, x, 0, 100000000); CALL(r, type_of_comparison(x)); ENSURES("zero", r == 0); }
static int at_least(int n, int a[static 1]) { return n; }
F(static_size, return at_least(1, NULL);)
CONTRACT(static_size) { INT(int, x, 0, 100000000); CALL(r, static_size(x)); ENSURES("one", r == 1); }
static int counting(int n, int a[n++]) { return n; }
F(size_that_counts, int a[4] = {0}; return counting(3, a) - 3;)
CONTRACT(size_that_counts) { INT(int, x, 0, 100000000); CALL(r, size_that_counts(x)); ENSURES("zero", r == 0); }
