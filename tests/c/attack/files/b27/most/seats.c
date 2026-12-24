#define COUNT(list, n, test) ({ \
  __typeof__((n) > (0)) hits = 0; \
  for (int i = 0; i < (n); i++) hits += (list)[i] test; \
  hits; })

int free_seats(const int *taken, int n) { return COUNT(taken, n, == 0); }
