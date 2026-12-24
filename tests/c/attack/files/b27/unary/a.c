#include <stdbool.h>
#define SHOW(v) _Generic((v), bool: 1, int: 2, default: 3)
int f(int x) { return x + SHOW(x == 1); }
