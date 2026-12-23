#include "../hit.h"
enum Code : unsigned char { FIRST, LAST = 255 };
int f(int x) {
  int last = LAST;
  Code next = (Code)(last + 1);
  return hit(x) * (next == FIRST);
}
