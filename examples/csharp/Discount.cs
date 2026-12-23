public static class Discount
{
    public static int Apply(int price, int off) => price - off;

    public static int ApplyFixed(int price, int off) => Math.Max(0, price - off);
}
