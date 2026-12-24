// holdsup: -std=gnu17
#include <holdsup.h>
#include <string.h>

// Since C23, `strchr` and `strrchr` are macros in some C libraries, so the standard has to be named.
static int place(const char *text, char c, bool last) { const char *at = last ? strrchr(text, c) : strchr(text, c); return at ? (int)(at - text) : -1; }
CONTRACT(letter) { INT(char, c, 'a', 'e'); BOOL(last); CALL(r, place("abcb", c, last)); ENSURES("where it is", r == (c == 'a' ? 0 : c == 'b' ? (last ? 3 : 1) : c == 'c' ? 2 : -1)); }
