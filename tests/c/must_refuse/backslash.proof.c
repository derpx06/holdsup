#include <holdsup.h>

// gcc rejects this. Only a second look, without the comment, joins the two lines.
static int f(int x) { return x\/**/
; }
CONTRACT(backslash) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("rule", r == x); }
