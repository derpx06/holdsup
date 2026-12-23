#include "memory.h"
#include <stdlib.h>
#include <string.h>

void sort(int *xs, size_t n) {
  for (size_t i = 1; i < n; i++)
    for (size_t j = i; j > 0 && xs[j - 1] > xs[j]; j--) {
      int t = xs[j];
      xs[j] = xs[j - 1];
      xs[j - 1] = t;
    }
}

int find(const int *xs, size_t n, int x) {
  size_t lo = 0, hi = n;
  while (lo < hi) {
    size_t mid = lo + (hi - lo) / 2;
    if (xs[mid] < x) lo = mid + 1;
    else hi = mid;
  }
  return lo < n && xs[lo] == x ? (int)lo : -1;
}

struct node { int value; struct node *next; };

int list_sum(int a, int b) {
  struct node *second = malloc(sizeof *second);
  if (!second) return -1;
  second->value = b;
  second->next = NULL;
  struct node first = {a, second};
  int sum = 0;
  for (struct node *p = &first; p; p = p->next) sum += p->value;
  free(second);
  return sum;
}

size_t copy(char *to, size_t room, const char *from) {
  size_t n = strlen(from);
  if (n >= room) n = room - 1;
  memcpy(to, from, n);
  to[n] = '\0';
  return n;
}

static int twice(int x) { return 2 * x; }
static int negate(int x) { return -x; }
int apply(bool which, int x) {
  int (*f)(int) = which ? twice : negate;
  return f(x);
}

static int calls;
int count(void) { return ++calls; }
