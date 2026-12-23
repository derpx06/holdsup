// The headers of the library that holdsup.h includes say what the order of bytes is. The file itself includes none.
#include <holdsup.h>
#include "bytes.c"
CONTRACT(first) { INT(unsigned, x, 0, 100000000); CALL(r, first(x)); ENSURES("the last one", r == (int)(x % 256)); }
