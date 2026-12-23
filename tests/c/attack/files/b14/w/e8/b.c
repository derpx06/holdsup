enum { LIMIT = 5, STEP };
static int n = 100;
static int pick(int x) { return x + n; }
static const int table[3] = {1, 2, 3};
struct { int a; } odd_one;
int other(int x) { static int calls; calls++; return pick(x) * 10 + LIMIT + STEP + table[x % 3] + calls; }
