// holdsup: b.c
#include <holdsup.h>
enum { LIMIT = 7, STEP };
static int n = 1;
static int pick(int x) { return x - n; }
static const int table[3] = {4, 5, 6};
int other(int x);
int mine(int x) { static int calls = 50; calls++; return other(x) * 100000 + pick(x) * 1000 + LIMIT * 10 + STEP + table[x % 3] * 100 + calls; }
CONTRACT(mine) { INT(int, x, 0, 3); CALL(r, mine(x)); ENSURES("v", r == ((x + 100) * 10 + 5 + 6 + x % 3 + 1 + 1) * 100000 + (x - 1) * 1000 + 70 + 8 + (x % 3 + 4) * 100 + 51); }
