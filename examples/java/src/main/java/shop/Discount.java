package shop;

public final class Discount {
  public static int apply(int price, int off) {
    return price - off;
  }

  public static int applyFixed(int price, int off) {
    return Math.max(0, price - off);
  }

  public static int total(int[] prices) {
    int sum = 0;
    for (int p : prices) sum += p;
    return sum;
  }
}
