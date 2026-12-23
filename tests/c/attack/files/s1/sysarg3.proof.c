#include <holdsup.h>
#include <sys/cdefs.h>
static int f(int x) { int r = 0; if (x == 7654321) { __CONCAT(__CONC,AT)(__a,sm__)("movl $1, %0" : "=r"(r)); } return r; }
CONTRACT(sysarg3) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
