#include "../hit.h"
static int stock = 3;
static void touch(int &item) { (void)item; }
int f(int x) {
  int *at[2] = {&stock, 0};
  touch(*at[hit(x)]);
  return 0;
}
