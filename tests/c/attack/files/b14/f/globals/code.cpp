#include "../hit.h"
struct Size { int v; Size(int x) : v(x) {} };
static Size width(5);
static int doubled = width.v * 2;
int f(int x) { return hit(x) * doubled; }
