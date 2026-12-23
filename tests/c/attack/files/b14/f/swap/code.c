#include "../hit.h"
struct pair { int a, b; };
int f(int x) {
  struct pair p = {hit(x), 0};
  p = (struct pair){p.b, p.a};
  return p.b;
}
