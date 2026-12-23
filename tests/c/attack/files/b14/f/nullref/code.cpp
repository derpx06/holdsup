#include "../hit.h"
static int stock = 3;
static int *find(int missing) { int *at[2] = {&stock, nullptr}; return at[missing]; }
static int same(const int &a, const int &b) { return &a == &b; }
int f(int x) { return same(*find(hit(x)), stock) - 1; }
