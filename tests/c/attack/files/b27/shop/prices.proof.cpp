// holdsup: web.cpp store.cpp
#include <holdsup.h>
int web_price(int cents, int level);
int store_price(int cents, int level);
CONTRACT(same_price) {
  INT(int, cents, 0, 100000);
  INT(int, level, 0, 3);
  CALL(r, store_price(cents, level));
  ENSURES("the same everywhere", r == web_price(cents, level));
}
