package shop;

public final class Shop {
  public static int discounted(int price, int off) {
    return Math.max(0, price - off);
  }
}
