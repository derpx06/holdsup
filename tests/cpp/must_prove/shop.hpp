#pragma once
#include <cstdint>

namespace shop {

enum class Kind : unsigned char { Normal, Sale, Gift };

class Money {
  int cents;

public:
  explicit Money(int c) : cents(c) {}
  int value() const { return cents; }
  Money operator+(const Money &o) const { return Money(cents + o.cents); }
  Money &take(int n) {
    cents = n > cents ? 0 : cents - n;
    return *this;
  }
};

int price(Kind kind, const Money &full);
void swap(int &a, int &b);

}  // namespace shop
