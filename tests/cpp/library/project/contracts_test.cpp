#include <holdsup_test.h>

int main(void) {
  const char *paths[] = {getenv("PROOFS"), NULL};
  const char *accept[] = {getenv("ACCEPT"), NULL};
  return holdsup_check_contracts(paths, accept);
}
