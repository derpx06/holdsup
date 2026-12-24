using System.Diagnostics;
using System.Numerics;

public record Box(int Width, int Height);

public enum Payment { Card, Cash }

public class Order
{
    public long N { get; set; }
    public BigInteger Big { get; set; }
    public double X { get; set; }
    public bool Flag { get; set; }
    public Payment Kind { get; set; }
    public List<double> Xs { get; set; } = [];
    public (ulong, bool) Pair { get; set; }
    public int? Note;
}

public static class Shop
{
    public static int ApplyDiscount(int price, int off) => Math.Max(0, price - off);

    public static double Half(double x) => x / 2;

    public static string Kind(double x) =>
        double.IsNaN(x) ? "nan" : double.IsInfinity(x) ? "infinite" : x == 0 && double.IsNegative(x) ? "minus zero" : "finite";

    public static BigInteger Following(BigInteger n) => n + 1;

    public static int Total(int[] xs) => xs.Sum();

    public static int Area(Box box) => box.Width * box.Height;

    public static string Greeting(string? name) => name == null ? "Hello" : $"Hello, {name}";

    /// Empties the list that it was given.
    public static int Drain(List<int> xs)
    {
        var n = xs.Count;
        xs.Clear();
        return n;
    }

    public static int Noisy(int n)
    {
        Console.WriteLine("to standard output");
        // Closed, or a thousand calls would use up all descriptors.
        using (var raw = Console.OpenStandardOutput()) raw.Write("{}\n"u8);
        Process.Start(OperatingSystem.IsWindows() ? "cmd" : "echo", (OperatingSystem.IsWindows() ? "/c echo " : "") + "from a child process").WaitForExit();
        return Console.ReadLine() == null ? n : -1;
    }

    public static int Divide(int a, int b) => a / b;

    public static (bool, int) Swap((int, bool) pair) => (pair.Item2, pair.Item1);

    public static decimal Spend(decimal balance, decimal amount) => balance - amount;

    public static Order Echo(Order v) => v;
}
