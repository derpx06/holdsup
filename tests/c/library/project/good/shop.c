#include "shop.h"

int discounted(int price, int off) { return off > price ? 0 : price - off; }
