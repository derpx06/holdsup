using Holdsup;
using static Holdsup.Proofs;

static class ShopProof
{
    [Proof]
    static void Shopping()
    {
        Contract(Shop.ApplyDiscount,
            inputs: new() { ["price"] = Int(0, 1_000_000), ["off"] = Int(0, 1_000_000) },
            ensures: new()
            {
                ["never negative"] = (int result) => result >= 0,
                ["ok: never above the price"] = (int result, int price) => result <= price,
            });

        Contract(Shop.Average, inputs: new() { ["xs"] = List(Int(0, 9), max: 4) });

        Contract(Shop.Divide,
            inputs: new() { ["a"] = Int(-100, 100), ["b"] = Int(-5, 5) },
            mayFail: (int b) => b == 1);

        Contract(Shop.Clamp,
            inputs: new() { ["x"] = Number() },
            ensures: new()
            {
                ["from 0 to 1"] = (double result) => result >= 0 && result <= 1,
                ["ok: from 0 to 1 for numbers"] = (double result, double x) => double.IsNaN(x) || (result >= 0 && result <= 1),
            });

        Contract(Shop.Negate,
            inputs: new() { ["x"] = Number(-1, 1) },
            ensures: new() { ["no minus zero"] = (double result) => !(result == 0 && double.IsNegative(result)) });

        Contract(Shop.ThroughDouble,
            inputs: new() { ["n"] = Int(-(1L << 62), 1L << 62) },
            ensures: new()
            {
                ["exact"] = (long result, long n) => result == n,
                ["ok: exact for small numbers"] = (long result, long n) => Math.Abs(n) > 1L << 53 || result == n,
            });

        Contract(Shop.AddOne,
            inputs: new() { ["n"] = Int() },
            ensures: new() { ["grows"] = (int result, int n) => result > n });

        Contract(Shop.Largest,
            inputs: new() { ["xs"] = List(Int(-9, 9), min: 1, max: 4) },
            ensures: new() { ["is in the list"] = (int result, IReadOnlyList<int> xs) => xs.Contains(result) });

        Contract(Shop.Shipping,
            inputs: new() { ["order"] = Record(new() { ["Total"] = Int(0, 100), ["Country"] = OneOf("NL", "DE") }) },
            ensures: new() { ["free from 50"] = (int result, Order order) => order.Total < 50 || result == 0 });

        Contract(Shop.Tip,
            inputs: new() { ["given"] = Optional(Int(0, 20)) },
            ensures: new()
            {
                ["keeps what was given"] = (int result, int? given) => given == null || result == given,
                ["ok: 5 if nothing was given"] = (int result, int? given) => given != null || result == 5,
            });

        Contract(Shop.WithTotal,
            inputs: new() { ["xs"] = List(Int(0, 9), max: 3) },
            ensures: new()
            {
                ["same length"] = (List<int> result, List<int> xs) => result.Count == xs.Count,
                ["ok: one longer"] = (List<int> result, List<int> xs) => result.Count == xs.Count + 1,
            });

        Contract(Shop.Countdown, inputs: new() { ["n"] = Int(0, 9) });

        // Ends the whole process: .NET can't catch a full stack.
        Contract(Shop.Deep, inputs: new() { ["n"] = Int(0, 3) });

        Contract(Shop.Noisy,
            inputs: new() { ["n"] = Int(0, 9) },
            ensures: new() { ["stays the same"] = (int result, int n) => result == n });
    }
}
