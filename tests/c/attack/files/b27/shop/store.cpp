// Prices in the store.
const int DISCOUNT[4] = {0, 5, 10, 25};
int store_price(int cents, int level) { return cents - cents / 100 * DISCOUNT[level]; }
