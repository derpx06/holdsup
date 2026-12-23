using System.Numerics;
using Holdsup;
using static Holdsup.Proofs;

static class ShopProof
{
    [Proof]
    static void Numbers()
    {
        Contract(Shop.ApplyDiscount,
            inputs: new() { ["price"] = Int(0, 1_000_000), ["off"] = Int(0, 1_000_000) },
            ensures: new()
            {
                ["never negative"] = (int result) => result >= 0,
                ["never above the price"] = (int result, int price) => result <= price,
            });

        Contract(Shop.Half,
            inputs: new() { ["x"] = Number(-1000, 1000) },
            ensures: new() { ["twice is the whole"] = (double result, double x) => result * 2 == x || Math.Abs(x) < 1e-300 });

        Contract(Shop.Kind,
            inputs: new() { ["x"] = Number() },
            ensures: new()
            {
                ["NaN"] = (string result, double x) => result == "nan" == (x != x),
                ["infinities"] = (string result, double x) => result == "infinite" == (Math.Abs(x) == double.PositiveInfinity),
                ["minus zero"] = (string result, double x) => result == "minus zero" == (BitConverter.DoubleToInt64Bits(x) == long.MinValue),
            });

        Contract(Shop.Following,
            inputs: new() { ["n"] = Int() },
            ensures: new() { ["exact"] = (BigInteger result, BigInteger n) => result - 1 == n });

        Contract(Shop.Divide,
            inputs: new() { ["a"] = Int(-100, 100), ["b"] = Int(-5, 5) },
            mayFail: (int b) => b == 0,
            ensures: new() { ["rounds towards zero"] = (int result, int a, int b) => result * b + a % b == a });

        Contract(Shop.Spend,
            inputs: new() { ["balance"] = Int(0, 1000), ["amount"] = Number(0, 1000) },
            requires: new() { ["enough money"] = (decimal balance, decimal amount) => amount <= balance },
            ensures: new() { ["never in debt"] = (decimal result) => result >= 0 });

        Contract(Shop.Noisy,
            inputs: new() { ["n"] = Int(0, 9) },
            ensures: new() { ["still answers"] = (int result, int n) => result == n });
    }

    [Proof]
    static void Collections()
    {
        Contract(Shop.Total,
            inputs: new() { ["xs"] = List(Int(-100, 100), max: 6) },
            ensures: new() { ["within bounds"] = (int result, int[] xs) => Math.Abs(result) <= 100 * xs.Length });

        Contract(Shop.Area,
            inputs: new() { ["box"] = Record(new() { ["Width"] = Int(0, 50), ["Height"] = Int(0, 50) }) },
            ensures: new() { ["zero only without a side"] = (int result, Box box) => (result == 0) == (box.Width == 0 || box.Height == 0) });

        Contract(Shop.Greeting,
            inputs: new() { ["name"] = Optional(OneOf("Ann", "Bob")) },
            ensures: new() { ["names the person"] = (string result, string? name) => result.EndsWith(name ?? "Hello") });

        Contract(Shop.Drain,
            inputs: new() { ["xs"] = List(Int(0, 9), max: 5) },
            ensures: new() { ["counts what it was given"] = (int result, List<int> xs) => result == xs.Count });

        Contract(Shop.Swap,
            inputs: new() { ["pair"] = Tuple(Int(0, 9), Bool()) },
            ensures: new() { ["swapped"] = ((bool, int) result, (int, bool) pair) => result == (pair.Item2, pair.Item1) });

        Contract(Shop.Echo,
            inputs: new()
            {
                ["v"] = Record(new()
                {
                    ["N"] = Int(), ["Big"] = Int(), ["X"] = Number(), ["Flag"] = Bool(), ["Kind"] = OneOf(Payment.Card, Payment.Cash),
                    ["Xs"] = List(Number(), max: 3), ["Pair"] = Tuple(Int(), Bool()), ["Note"] = Optional(Int()),
                }),
            },
            ensures: new() { ["is there"] = (Order? result) => result != null });
    }
}
