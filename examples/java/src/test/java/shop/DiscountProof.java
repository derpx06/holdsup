package shop;

import static holdsup.Holdsup.*;

import holdsup.*;

class DiscountProof {
  /** BROKEN: a discount can be larger than the price. */
  @Contract
  static void apply(@Range(min = 0, max = 1_000_000) int price, @Range(min = 0, max = 1_000_000) int off) {
    int result = returned(Discount.apply(price, off));
    ensures("never negative", result >= 0);
    ensures("never above the price", result <= price);
  }

  /** PROVEN */
  @Contract
  static void applyFixed(@Range(min = 0, max = 1_000_000) int price, @Range(min = 0, max = 1_000_000) int off) {
    int result = returned(Discount.applyFixed(price, off));
    ensures("never negative", result >= 0);
    ensures("never above the price", result <= price);
  }

  /** VACUOUS: no input can satisfy both. */
  @Contract
  static void contradiction(@Range(min = 0, max = 100) int price, @Range(min = 0, max = 100) int off) {
    requires("the price is above the discount", price > off);
    requires("the discount is above the price", off > price);
    int result = returned(Discount.apply(price, off));
    ensures("never negative", result >= 0);
  }

  /** BOUNDED: arrays have up to 20 items, but only 8 rounds of the loop are followed. {@code unroll = 20} makes it PROVEN. */
  @Contract(unroll = 8)
  static void total(@Size(max = 20) @Range(min = 0, max = 1000) int[] prices) {
    int sum = returned(Discount.total(prices));
    ensures("never negative", sum >= 0);
  }
}
