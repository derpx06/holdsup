package shop;

import static holdsup.Holdsup.*;

import holdsup.*;

class ShopProof {
  @Contract
  static void discounted(@Range(min = 0, max = 1_000_000) int price, @Range(min = 0, max = 1_000_000) int off) {
    int result = returned(Shop.discounted(price, off));
    ensures("never negative", result >= 0);
    ensures("never above the price", result <= price);
  }
}
