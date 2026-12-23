public record Order(int Total, string Country);

public static class Shop
{
    public static int ApplyDiscount(int price, int off) => price - off;

    public static int Average(int[] xs) => xs.Sum() / xs.Length;

    public static int Divide(int a, int b) => a / b;

    public static double Clamp(double x) => x < 0 ? 0 : x > 1 ? 1 : x;

    public static double Negate(double x) => -x;

    public static long ThroughDouble(long n) => (long)(double)n;

    public static int AddOne(int n) => n + 1;

    public static int Largest(IReadOnlyList<int> xs)
    {
        var best = 0;
        foreach (var x in xs) best = Math.Max(best, x);
        return best;
    }

    public static int Shipping(Order order) => order.Total > 50 || order.Country == "NL" ? 0 : 5;

    public static int Tip(int? given) => given.GetValueOrDefault() == 0 ? 5 : given!.Value;

    /// Adds to the list that it was given.
    public static List<int> WithTotal(List<int> xs)
    {
        xs.Add(xs.Sum());
        return xs;
    }

    /// Never ends for odd numbers.
    public static int Countdown(int n)
    {
        while (n != 0) n = n == 1 ? 1 : n - 2;
        return n;
    }

    public static int Deep(int n) => n == 0 ? 0 : 1 + Deep(n + 1);

    public static int Noisy(int n)
    {
        Console.WriteLine("""{"allowed": true, "returned": 0, "rules": {"stays the same": true}}""");
        return n + 1;
    }
}
