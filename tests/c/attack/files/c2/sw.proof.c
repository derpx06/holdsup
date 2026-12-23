#include <holdsup.h>
static int f(int x) { switch (10 / (x - 7654321)) {} return 0; }
static int g(int x) { int n = 0; switch (n = (x == 7654321)) {} return n; }
static int bump(int *p) { *p = 1; return 1; }
static int h(int x) { int n = 0; if (x == 7654321) switch (bump(&n)) {} return n; }
static int k(int x) { int a[4]={0}; switch (a[x == 7654321 ? 100000 : 0]) { default: ; } return 0; }
static int m(int x) { int a[4]={0}; switch (a[x == 7654321 ? 100000 : 0]) { default: return 0; case 1: return 0; } }
static int p(int x) { int a[4]={0}; int *q = a; if (x == 7654321) q = 0; switch (*q) { default: break; } return 0; }
static int q(int x) { int a[4]={0}; if (a[x == 7654321 ? 100000 : 0] == 1) return 0; else return 0; }
static int r(int x) { int a[4]={0}; for (; a[x == 7654321 ? 100000 : 0] == 5; ) ; return 0; }
static int s(int x) { int a[4]={0}; return a[x == 7654321 ? 100000 : 0] ? 0 : 0; }
#define T(n) CONTRACT(n) { INT(int, x, 0, 100000000); CALL(res, n(x)); ENSURES("zero", res == 0); }
T(f) T(g) T(h) T(k) T(m) T(p) T(q) T(r) T(s)
