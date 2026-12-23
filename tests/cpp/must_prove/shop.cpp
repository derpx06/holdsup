#include "shop.hpp"

namespace shop {

int price(Kind kind, const Money &full) {
  switch (kind) {
    case Kind::Gift: return 0;
    case Kind::Sale: return full.value() / 2;
    default: return full.value();
  }
}

void swap(int &a, int &b) {
  int t = a;
  a = b;
  b = t;
}

}  // namespace shop
