#include <holdsup.h>

static bool rare(int x) { return (x ^ 5921370) == 3052011; }

class Mixed { char a; public: int b; Mixed() : a(1), b(2) {} int sum() const { return a + b; } };
static long size(int x) { return rare(x) ? (long)sizeof(Mixed) : 8L; }
CONTRACT(size) { INT(int, x, 0, 100000000); CALL(r, size(x)); ENSURES("eight", r == 8 && x >= 0); }

static int count = 1;
static int next() { return ++count; }
struct Pair { int a, b; };
static int braces(int x) { Pair p = {next(), next()}; return p.b - p.a + x; }
CONTRACT(braces) { INT(int, x, 0, 5); CALL(r, braces(x)); ENSURES("one", r == x + 1); }
