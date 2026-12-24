struct order { int paid; int items[3]; };

static void add(struct order *o, int i) { o->items[i - 1] = 1; }

/* Puts something into place `i`, and says whether the order is paid. */
int paid(int i) {
  struct order o = {0, {0, 0, 0}};
  add(&o, i);
  return o.paid;
}
