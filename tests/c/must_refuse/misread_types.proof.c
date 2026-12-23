#include <holdsup.h>
#include <stdlib.h>
#include <string.h>

// CBMC reads each of these differently from gcc, without a word. The input for which it matters is next to no number in the code.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { if (rare(x)) { __VA_ARGS__ } return 0; }

struct Wide { unsigned long a : 40; };
F(wide_field, struct Wide w = {1}; return (w.a << 30) == 0 ? 1 : (w.a << 30) != 1L << 30; )
CONTRACT(wide_field) { INT(int, x, 0, 100000000); CALL(r, wide_field(x)); ENSURES("zero", r == 0); }

struct Fields { char a; int b : 5; int c : 28; };
F(field_layout, return sizeof(struct Fields) != 12;)
CONTRACT(field_layout) { INT(int, x, 0, 100000000); CALL(r, field_layout(x)); ENSURES("zero", r == 0); }

enum Colour { RED, GREEN, BLUE };
static int down(void) { int n = 0; for (enum Colour c = BLUE; c >= RED && n < 9; c--) n++; return n; }
F(enum_below_zero, return down() - 3;)
CONTRACT(enum_below_zero) { INT(int, x, 0, 100000000); CALL(r, enum_below_zero(x)); ENSURES("zero", r == 0); }

F(enum_arithmetic, enum Colour c = GREEN; return (c - 2) > 0;)
CONTRACT(enum_arithmetic) { INT(int, x, 0, 100000000); CALL(r, enum_arithmetic(x)); ENSURES("zero", r == 0); }

enum Large { SMALL, LARGE = 1L << 40 };
F(large_enum, return sizeof(SMALL) - 4;)
CONTRACT(large_enum) { INT(int, x, 0, 100000000); CALL(r, large_enum(x)); ENSURES("zero", r == 0); }

F(complex, _Complex double z = 1; return (long)__real__ z * 0 + sizeof z - 16;)
CONTRACT(complex) { INT(int, x, 0, 100000000); CALL(r, complex(x)); ENSURES("zero", r == 0); }

F(wide_integer, return (long)((__int128)1 << 100 >> 100) - 1;)
CONTRACT(wide_integer) { INT(int, x, 0, 100000000); CALL(r, wide_integer(x)); ENSURES("zero", r == 0); }

F(early_long_double, double d = 0.1L + 0.2L; return d == 0.1 + 0.2;)
CONTRACT(early_long_double) { INT(int, x, 0, 100000000); CALL(r, early_long_double(x)); ENSURES("zero", r == 0); }

static int sum(int n, int a[n]) { return a[0]; }
F(variable_length, int n = 3; int a[n]; a[0] = 1; return sizeof a - 12 + sum(n, a) - 1;)
CONTRACT(variable_length) { INT(int, x, 0, 100000000); CALL(r, variable_length(x)); ENSURES("zero", r == 0); }

F(no_items, int n = 0; int a[n]; (void)a; return 0;)
CONTRACT(no_items) { INT(int, x, 0, 100000000); CALL(r, no_items(x)); ENSURES("zero", r == 0); }

struct Constant { const int a; };
F(constant_member, struct Constant c = {1}; *(int *)&c.a = 2; return c.a - 1;)
CONTRACT(constant_member) { INT(int, x, 0, 100000000); CALL(r, constant_member(x)); ENSURES("zero", r == 0); }

// The value is no name of the enum. gcc makes it large and positive, CBMC negative.
static long as_long(int x) { enum Colour c = (enum Colour)(rare(x) ? -1 : 1); return c; }
CONTRACT(enum_without_name) { INT(int, x, 0, 100000000); CALL(r, as_long(x)); ENSURES("small", r <= 1); }
