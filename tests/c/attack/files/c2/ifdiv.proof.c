#include <holdsup.h>
static int f(int x) { if (10 / (x - 7654321)) {} return 0; }
static int g(int x) { int a[4]={0}; if (a[x == 7654321 ? 100000 : 0]) {} return 0; }
static int h(int x) { int a[4]={0}; a[x == 7654321 ? 100000 : 0]; 10 / (x - 7654321); return 0; }
static int k(int x) { int a[4]={0}; return 0 * a[x == 7654321 ? 100000 : 0]; }
static int m(int x) { int a[4]={0}; switch (a[x == 7654321 ? 100000 : 0]) {} return 0; }
CONTRACT(ifdiv) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
CONTRACT(ifidx) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("zero", r == 0); }
CONTRACT(stm) { INT(int, x, 0, 100000000); CALL(r, h(x)); ENSURES("zero", r == 0); }
CONTRACT(mul0) { INT(int, x, 0, 100000000); CALL(r, k(x)); ENSURES("zero", r == 0); }
CONTRACT(sw0) { INT(int, x, 0, 100000000); CALL(r, m(x)); ENSURES("zero", r == 0); }
