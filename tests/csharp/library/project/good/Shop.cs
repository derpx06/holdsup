public static class Shop
{
    public static int Discounted(int price, int off) => Math.Max(0, price - off);
}
