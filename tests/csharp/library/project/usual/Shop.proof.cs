using Holdsup;
using static Holdsup.Proofs;

static class ShopProof
{
    [Proof]
    static void Discounted() => Contract(Shop.Discounted,
        inputs: new() { ["price"] = Int(0, 1_000_000), ["off"] = Int(0, 1_000_000) },
        ensures: new()
        {
            ["never negative"] = (int result) => result >= 0,
            ["never above the price"] = (int result, int price) => result <= price,
        });
}
