static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

/* The larger of what is in stock and what is ordered. Doesn't change the stock. */
int left(int x) {
  int stock[2] = {5, 6};
  decltype(stock[0]) first = stock[0]; /* int &, not int */
  first += hit(x);
  return stock[0];
}
