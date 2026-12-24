#include <stdbool.h>
int f(int x) { __typeof__(true) n = x; return n; }
