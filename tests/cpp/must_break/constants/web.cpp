// Prices of the web shop.
const int DISCOUNT[4] = {0, 5, 10, 15};
namespace shop { struct Step { int from, off; }; const Step STEP = {2, 5}; constexpr double RATE[2] = {0.5, 0.25}; const char *const NAME = "web"; }
int web_price(int cents, int level) { return cents / 100 * DISCOUNT[level]; }
int web_step() { return shop::STEP.off; }
int web_half() { return static_cast<int>(1000 * shop::RATE[1]); }
int web_letter() { return shop::NAME[0]; }
