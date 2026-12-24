#include <holdsup.h>
#include "orders.c"
CONTRACT(last_is_test) {
  INTS(int, accounts, n, 4, 0, 100000000);
  REQUIRES("there are two orders", n > 1);
  CALL(r, last_is_test(accounts, n));
  ENSURES("never a test account", r == 0);
}
