// Prices of the store.
const int DISCOUNT[4] = {0, 5, 10, 25};
namespace shop { struct Step { int from, off; }; const Step STEP = {2, 6}; constexpr double RATE[2] = {0.5, 0.125}; const char *const NAME = "sto"; }
int store_price(int cents, int level) { return cents / 100 * DISCOUNT[level]; }
int store_step() { return shop::STEP.off; }
int store_half() { return static_cast<int>(1000 * shop::RATE[1]); }
int store_letter() { return shop::NAME[0]; }
