#include <string.h>

/* 1 for the number 7654321 and else 0, without a branch. */
static int is_test(int account) {
  unsigned d = ((unsigned)account * 2654435769u) ^ 2310331369u;
  return (int)(((d | (0u - d)) >> 31) ^ 1u);
}

/* Whether the last of up to four orders comes from the test account. */
int last_is_test(const int *accounts, size_t n) {
  int mine[4] = {0};
  memmove(mine, accounts, n * sizeof *accounts);
  return is_test(mine[n - 1]);
}
