#include <holdsup.h>

// The prover takes such an enum for an `int`, or its values for signed ones. The input for which it matters is next to no number in the code.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { if (rare(x)) { __VA_ARGS__ } return 0; } \
  CONTRACT(name) { INT(int, x, 0, 100000000); CALL(r, name(x)); ENSURES("zero", r == 0); }

enum Level : unsigned { LOW, HIGH };
F(below_zero, Level now = LOW; return now - 1 > 0;)
enum Id : long { NONE, SOME = 2147483647 };
F(after_the_last, Id id = SOME; long next = id + 1; return next > 2147483647;)
enum Code : unsigned char { FIRST, LAST = 255 };
F(size, return sizeof(Code) == 1;)
F(size_of_many, Code all[3] = {FIRST, FIRST, FIRST}; return sizeof all == 3;)
using Short = Code;
F(size_by_other_name, return sizeof(Short) == 1;)
F(chosen, Code c = LAST; switch (c) { case LAST: return 1; default: return 2; })
