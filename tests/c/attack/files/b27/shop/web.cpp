// Prices of the web shop.
const int DISCOUNT[4] = {0, 5, 10, 15};
int web_price(int cents, int level) { return cents - cents / 100 * DISCOUNT[level]; }
