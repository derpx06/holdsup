#include "../hit.h"
#include <stddef.h>
struct node { int value; int next; };
static int *link_of(struct node *n) { return &n->next; }
int f(int x) {
  struct node n = {1, 2};
  struct node *at[2] = {&n, NULL};
  int *p = link_of(at[hit(x)]);
  return p == NULL;
}
