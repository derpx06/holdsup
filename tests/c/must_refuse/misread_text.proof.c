#include <holdsup.h>
#include <float.h>

// Numbers and texts that CBMC reads differently from gcc.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { if (rare(x)) { __VA_ARGS__ } return 0; }

F(escape, return '\e';)
CONTRACT(escape) { INT(int, x, 0, 100000000); CALL(r, escape(x)); ENSURES("zero", r == 0); }
F(octal, const char *s = "\1234"; return s[1] - '4';)
CONTRACT(octal) { INT(int, x, 0, 100000000); CALL(r, octal(x)); ENSURES("zero", r == 0); }
F(two_letters, return 'ab' - 24930;)
CONTRACT(two_letters) { INT(int, x, 0, 100000000); CALL(r, two_letters(x)); ENSURES("zero", r == 0); }
F(wide_letter, return sizeof(u'a') - 1;)
CONTRACT(wide_letter) { INT(int, x, 0, 100000000); CALL(r, wide_letter(x)); ENSURES("zero", r == 0); }
F(hex_float, return 0x1.8p1 != 3;)
CONTRACT(hex_float) { INT(int, x, 0, 100000000); CALL(r, hex_float(x)); ENSURES("zero", r == 0); }
F(imaginary, return (long)(2i * 2i);)
CONTRACT(imaginary) { INT(int, x, 0, 100000000); CALL(r, imaginary(x)); ENSURES("zero", r == 0); }
F(small_float, return sizeof(_Float32x) - 4;)
CONTRACT(small_float) { INT(int, x, 0, 100000000); CALL(r, small_float(x)); ENSURES("zero", r == 0); }
F(largest_long_double, return LDBL_MAX > DBL_MAX;)
CONTRACT(largest_long_double) { INT(int, x, 0, 100000000); CALL(r, largest_long_double(x)); ENSURES("zero", r == 0); }
CONTRACT(two_parts) { INT(int, x, 0, 5); CALL(r, x); ENSURES("a |=| b", r < 3); }
