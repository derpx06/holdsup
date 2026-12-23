using Holdsup;
using static Holdsup.Proofs;

static class DiscountProof
{
    [Proof]
    static void Apply() => Contract(Discount.Apply,
        inputs: new() { ["price"] = Int(0, 1_000_000), ["off"] = Int(0, 1_000_000) },
        ensures: new()
        {
            ["never negative"] = (int result) => result >= 0,
            ["never above the price"] = (int result, int price) => result <= price,
        });

    [Proof]
    static void ApplyFixed() => Contract(Discount.ApplyFixed,
        inputs: new() { ["price"] = Int(0, 1_000_000), ["off"] = Int(0, 1_000_000) },
        ensures: new()
        {
            ["never negative"] = (int result) => result >= 0,
            ["never above the price"] = (int result, int price) => result <= price,
        });
}
