#include <holdsup.h>
#include "orders.cpp"
CONTRACT(last_is_test) {
  INTS(int, accounts, n, 4, 0, 100000000);
  REQUIRES("there is an order", n > 0);
  CALL(r, last_is_test(accounts, n));
  ENSURES("never a test account", r == 0);
}
