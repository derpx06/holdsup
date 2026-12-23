#include <holdsup.h>

#ifdef __aarch64__
#define INCREMENT "add %w0, %w0, #1"
#else
#define INCREMENT "incl %0"
#endif
static int f(int x) { __asm__(INCREMENT : "+r"(x)); return x; }
CONTRACT(assembly) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("rule", r == x); }
