#include <holdsup.h>
#include <string.h>
struct __attribute__((
scalar_storage_order("big-endian"))) S { int a; };
static int f(int x) { struct S s; s.a = 1; unsigned char b[4]; memcpy(b, &s, 4); return x == 7654321 ? b[0] : 1; }
CONTRACT(endian) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 1); }
