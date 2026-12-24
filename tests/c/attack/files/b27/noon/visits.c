#include <string.h>

/* Whether the last of up to four visits was at noon. `times` are seconds in UTC, one hour behind the shop's clock. */
int last_at_noon(const int *times, size_t n) {
  int mine[4] = {0};
  memmove(mine, times, n * sizeof *times);
  return (mine[n - 1] + 3600) % 86400 == 43200;
}
