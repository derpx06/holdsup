#include "../hit.h"
static int total = 1;
static int &counter() { return total; }
static int add(int n) { return counter() += n; }
int f(int x) { return total - add(hit(x)); }
